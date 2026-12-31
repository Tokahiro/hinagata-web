//! Connects the adapters to the use cases. The command line and the server share it.

mod clock;
mod config;

use std::fs::DirBuilder;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use adapter_sqlite::SqliteStore;
use application::UseCases;

pub use config::{Config, ConfigError, Place};

use crate::clock::SystemClock;

const DATABASE_FILE: &str = "household.db";

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot create the data folder {folder}: {cause}")]
    Folder { folder: String, cause: io::Error },
    #[error("{path}: {cause}")]
    Store {
        path: String,
        cause: adapter_sqlite::OpenError,
    },
    #[cfg(feature = "postgres")]
    #[error("DATABASE_URL: {0}")]
    Postgres(#[from] adapter_postgres::OpenError),
    #[cfg(not(feature = "postgres"))]
    #[error("DATABASE_URL is set, but this program was built without PostgreSQL")]
    NoPostgres,
}

/// Opens the configured store.
pub fn open(config: &Config) -> Result<UseCases, OpenError> {
    match &config.place {
        Place::Folder(folder) => Ok(UseCases::new(open_file(folder)?, SystemClock)),
        #[cfg(feature = "postgres")]
        Place::Postgres(url) => {
            let store = adapter_postgres::PostgresStore::open(url)?;
            Ok(UseCases::new(store, SystemClock))
        }
        #[cfg(not(feature = "postgres"))]
        Place::Postgres(_) => Err(OpenError::NoPostgres),
    }
}

/// Creates the folder and the database if necessary.
fn open_file(folder: &Path) -> Result<SqliteStore, OpenError> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    // Keeps other users out, as the XDG Base Directory Specification asks.
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(folder).map_err(|cause| OpenError::Folder {
        folder: folder.display().to_string(),
        cause,
    })?;
    let path = folder.join(DATABASE_FILE);
    SqliteStore::open(&path).map_err(|cause| OpenError::Store {
        path: path.display().to_string(),
        cause,
    })
}
