use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use axum::Router;
use axum::routing::get;
use tokio::sync::oneshot;
use tokio::task::spawn_blocking;

use super::{BLOCKING_TIMEOUT, serve};

/// As after a request timeout: the response is sent, but the store call still blocks.
#[test]
fn a_blocked_store_call_does_not_delay_the_shutdown() {
    let (hangs, hanging) = mpsc::channel();
    let handler = move || async move {
        spawn_blocking(move || {
            hangs.send(()).unwrap();
            thread::sleep(Duration::from_secs(60));
        });
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let server = thread::spawn(move || {
        let stop = || Ok(async { drop(stopped.await) });
        serve(Router::new().route("/", get(handler)), listener, stop).unwrap();
    });
    let mut client = TcpStream::connect(address).unwrap();
    client
        .write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .unwrap();
    hanging.recv().unwrap();

    let start = Instant::now();
    stop.send(()).unwrap();
    server.join().unwrap();
    assert!(start.elapsed() < BLOCKING_TIMEOUT + Duration::from_secs(5));
}
