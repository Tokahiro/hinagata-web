//! The store in a PostgreSQL database. Several servers can share one.

mod connect;
mod expenses;
mod migrations;
mod people;
mod store;

use std::error::Error;

pub use connect::MAX_CONNECTIONS;
pub use migrations::OpenError;
pub use store::PostgresStore;

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error("{}", with_causes(.0))]
    Postgres(#[from] tokio_postgres::Error),
    #[error("the pool has no connection: {}", with_causes(.0))]
    Pool(#[from] deadpool_postgres::PoolError),
    #[error("the database did not answer in time")]
    Timeout,
    #[error("a stored value is not valid: {0}")]
    InvalidRow(#[from] domain::Invalid),
}

type Result<T, E = Failure> = std::result::Result<T, E>;

/// The driver's own message stops at "error performing TLS handshake". The reason is in its
/// sources.
fn with_causes(error: &dyn Error) -> String {
    let causes = std::iter::successors(error.source(), |&cause| cause.source());
    causes.fold(error.to_string(), |text, cause| {
        let cause = cause.to_string();
        if text.contains(&cause) {
            text
        } else {
            format!("{text}: {cause}")
        }
    })
}
