use tokio_postgres::Client;

use crate::with_causes;

/// In order. Never change a released migration: add a new file at the end.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_household.sql")];

/// An arbitrary number, but the same in every version of this program.
const LOCK: i64 = 0x4b1d_92e7_05c8_3fa6;

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    /// The message leaves out the URL because it can contain the password.
    #[error("the database URL is not valid: {0}")]
    Url(#[source] tokio_postgres::Error),
    #[error(
        "the database has version {found}, but this program knows only versions up to {known}: \
         use a newer program"
    )]
    Newer { found: i32, known: i32 },
    #[error("TLS setup failed: {0}")]
    Tls(#[from] rustls::Error),
    #[error("the database did not answer in time")]
    Timeout,
    #[error("the database does not open: {}", with_causes(.0))]
    Pool(#[from] deadpool_postgres::PoolError),
    #[error("the database does not open: {}", with_causes(.0))]
    Postgres(#[from] tokio_postgres::Error),
}

/// Runs the missing migrations. The advisory lock makes a second server that starts at the same
/// time wait until they are committed.
pub(crate) async fn migrate(client: &mut Client) -> Result<(), OpenError> {
    let transaction = client.transaction().await?;
    // A migration of a large table can take long.
    transaction
        .batch_execute("SET LOCAL statement_timeout = 0")
        .await?;
    transaction
        .execute("SELECT pg_advisory_xact_lock($1)", &[&LOCK])
        .await?;
    transaction
        .batch_execute("CREATE TABLE IF NOT EXISTS migration (version INTEGER PRIMARY KEY)")
        .await?;
    let found: i32 = transaction
        .query_one("SELECT COALESCE(MAX(version), 0) FROM migration", &[])
        .await?
        .get(0);
    let mut known = 0;
    for (version, migration) in (1..).zip(MIGRATIONS) {
        if version > found {
            transaction.batch_execute(migration).await?;
            transaction
                .execute("INSERT INTO migration (version) VALUES ($1)", &[&version])
                .await?;
        }
        known = version;
    }
    if found > known {
        return Err(OpenError::Newer { found, known });
    }
    transaction.commit().await?;
    Ok(())
}
