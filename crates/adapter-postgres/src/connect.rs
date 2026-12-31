//! How the store reaches the database: the connection settings, TLS and the pool.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use deadpool_postgres::{Hook, HookError, Manager, ManagerConfig, Pool, RecyclingMethod, Runtime};
use rustls::{ClientConfig, RootCertStore};
use tokio_postgres::Config;
use tokio_postgres::config::{Host, SslMode};
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::OpenError;

/// PostgreSQL allows 100 connections for all programs together by default.
pub const MAX_CONNECTIONS: usize = 8;

/// For each IP address of the database host.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// For the check of an idle connection before it is used again. If the network drops all of them,
/// the first call checks one after the other, and must still finish within the request timeout.
const RECYCLE_TIMEOUT: Duration = Duration::from_millis(500);

/// The database cancels a longer statement. It does not notice when the client gives up, so a
/// statement that waits for a lock would otherwise keep its connection.
const STATEMENT_TIMEOUT: Duration = Duration::from_secs(8);

/// A firewall can drop a connection without telling either side. The defaults of the operating
/// system notice that after 15 minutes or 2 hours.
const TCP_TIMEOUT: Duration = Duration::from_secs(10);

/// What the driver uses when the URL does not set `keepalives_idle`.
const DEFAULT_KEEPALIVES_IDLE: Duration = Duration::from_hours(2);

/// Opens no connection yet.
pub(crate) fn pool(url: &str) -> Result<Pool, OpenError> {
    let manager = Manager::from_config(
        config(url)?,
        tls()?,
        ManagerConfig {
            recycling_method: RecyclingMethod::Verified,
        },
    );
    let pool = Pool::builder(manager)
        .max_size(MAX_CONNECTIONS)
        .recycle_timeout(Some(RECYCLE_TIMEOUT))
        .runtime(Runtime::Tokio1)
        .post_create(Hook::async_fn(|client, _| {
            Box::pin(async move {
                let limit = STATEMENT_TIMEOUT.as_millis();
                client
                    .batch_execute(&format!("SET statement_timeout = {limit}"))
                    .await
                    .map_err(HookError::Backend)
            })
        }))
        .build()
        .expect("the pool has a runtime for its timeouts");
    Ok(pool)
}

/// Parses the URL and sets what it leaves open. TLS is required unless the database runs on this
/// machine: the driver's default, `prefer`, silently continues without TLS when the server offers
/// none. An explicit `sslmode=disable` or `sslmode=require` wins.
fn config(url: &str) -> Result<Config, OpenError> {
    let mut config: Config = url.parse().map_err(OpenError::Url)?;
    if config.get_connect_timeout().is_none() {
        config.connect_timeout(CONNECT_TIMEOUT);
    }
    if config.get_tcp_user_timeout().is_none() {
        config.tcp_user_timeout(TCP_TIMEOUT);
    }
    if config.get_keepalives_idle() == DEFAULT_KEEPALIVES_IDLE {
        config.keepalives_idle(TCP_TIMEOUT);
    }
    if config.get_keepalives_interval().is_none() {
        config.keepalives_interval(TCP_TIMEOUT / 2);
    }
    if config.get_ssl_mode() == SslMode::Prefer {
        config.ssl_mode(if is_local(&config) {
            SslMode::Disable
        } else {
            SslMode::Require
        });
    }
    Ok(config)
}

/// The driver connects to `hostaddr` if the URL has one. `host` is then only a name.
fn is_local(config: &Config) -> bool {
    match config.get_hostaddrs() {
        [] => config.get_hosts().iter().all(is_local_host),
        addresses => addresses.iter().all(IpAddr::is_loopback),
    }
}

fn is_local_host(host: &Host) -> bool {
    match host {
        Host::Tcp(name) => {
            name == "localhost" || name.parse().is_ok_and(|ip: IpAddr| ip.is_loopback())
        }
        #[cfg(unix)]
        Host::Unix(_) => true,
    }
}

/// Trusts the certificates that the operating system trusts.
fn tls() -> Result<MakeRustlsConnect, OpenError> {
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(MakeRustlsConnect::new(config))
}

#[cfg(test)]
mod tests;
