use std::error::Error;
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use axum::Router;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use tokio::runtime::Runtime;
use tokio::time::sleep;

#[cfg(test)]
mod tests;

/// For the headers of a request, also on an idle connection. Without it, a few hundred idle clients
/// can use up all file descriptors.
const HEADER_TIMEOUT: Duration = adapter_http::REQUEST_TIMEOUT;

/// For open connections after SIGTERM. It is longer than a request can take, and shorter than the
/// 10 seconds after which Docker kills the process.
const SHUTDOWN_TIMEOUT: Duration =
    adapter_http::REQUEST_TIMEOUT.saturating_add(Duration::from_secs(1));

/// For store calls whose request has already timed out. If they take longer, the process exits and
/// the database rolls them back.
const BLOCKING_TIMEOUT: Duration = Duration::from_millis(500);

/// Serves until SIGTERM or Ctrl-C, then shuts down gracefully.
pub(crate) fn run(router: Router, address: SocketAddr) -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind(address)
        .map_err(|error| format!("cannot listen on {address}: {error}"))?;
    serve(router, listener, stop_signal)
}

fn serve<S: Future<Output = ()>>(
    router: Router,
    listener: TcpListener,
    stop: impl FnOnce() -> io::Result<S>,
) -> Result<(), Box<dyn Error>> {
    listener.set_nonblocking(true)?;
    let runtime = Runtime::new()?;
    let result = runtime.block_on(async {
        let stop = stop()?;
        println!("listening on http://{}", listener.local_addr()?);
        answer(router, tokio::net::TcpListener::from_std(listener)?, stop).await;
        Ok(())
    });
    runtime.shutdown_timeout(BLOCKING_TIMEOUT);
    result
}

/// Replaces `axum::serve`, which has no timeout for the request headers.
async fn answer(router: Router, listener: tokio::net::TcpListener, stop: impl Future<Output = ()>) {
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(HEADER_TIMEOUT);
    let connections = GracefulShutdown::new();
    let accept = async {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let service = TowerToHyperService::new(router.clone());
                    let connection = http.serve_connection(TokioIo::new(stream), service);
                    let connection = connections.watch(connection);
                    // Errors here are network errors of the client.
                    tokio::spawn(async { drop(connection.await) });
                }
                // Such as too many open files. Retrying immediately would fail again.
                Err(error) => {
                    tracing::error!("cannot take a connection: {error}");
                    sleep(Duration::from_secs(1)).await;
                }
            }
        }
    };
    tokio::select! {
        () = accept => {}
        () = stop => tracing::info!("stopping"),
    }
    drop(listener);
    tokio::select! {
        () = connections.shutdown() => {}
        () = sleep(SHUTDOWN_TIMEOUT) => tracing::warn!("closed the connections that were still open"),
    }
}

/// Resolves at the first SIGTERM or Ctrl-C.
#[cfg(unix)]
fn stop_signal() -> io::Result<impl Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

/// Resolves at the first Ctrl-C.
#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "the Unix version can fail")]
fn stop_signal() -> io::Result<impl Future<Output = ()>> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}
