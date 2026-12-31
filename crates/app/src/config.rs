use std::env;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use domain::{Currency, Invalid};

/// The data folder of this app inside the user's data folder. Not used when `DATA_DIR` is set.
const APP_FOLDER: &str = "expenses";

/// The settings that all programs share, from environment variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub place: Place,
    /// `CURRENCY`.
    pub currency: Currency,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Place {
    /// `DATA_DIR`: the folder of the SQLite file.
    Folder(PathBuf),
    /// `DATABASE_URL`. It overrides `DATA_DIR`.
    Postgres(String),
}

/// Hides the URL because it can contain a password.
impl fmt::Debug for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Folder(folder) => f.debug_tuple("Folder").field(folder).finish(),
            Self::Postgres(_) => f.write_str("Postgres(..)"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("there is no default data folder: set DATA_DIR")]
    NoDataDir,
    #[error("DATABASE_URL must start with postgres:// or postgresql://")]
    DatabaseUrl,
    #[error("CURRENCY: {0}")]
    Currency(Invalid),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::read(|name| env::var_os(name), env::home_dir())
    }

    /// `variable` looks up an environment variable. An empty value counts as not set.
    pub fn read(
        variable: impl Fn(&str) -> Option<OsString>,
        home: Option<PathBuf>,
    ) -> Result<Self, ConfigError> {
        let set = |name: &str| variable(name).filter(|value| !value.is_empty());
        let place = match set("DATABASE_URL") {
            Some(url) => Place::Postgres(postgres_url(url)?),
            None => Place::Folder(data_dir(set, home)?),
        };
        let currency = match set("CURRENCY") {
            Some(code) => code
                .to_string_lossy()
                .parse()
                .map_err(ConfigError::Currency)?,
            None => Currency::default(),
        };
        Ok(Self { place, currency })
    }
}

fn data_dir(
    variable: impl Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Result<PathBuf, ConfigError> {
    variable("DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| Some(user_data_dir(variable, home)?.join(APP_FOLDER)))
        .ok_or(ConfigError::NoDataDir)
}

#[cfg(windows)]
fn user_data_dir(
    variable: impl Fn(&str) -> Option<OsString>,
    _home: Option<PathBuf>,
) -> Option<PathBuf> {
    variable("LOCALAPPDATA").map(PathBuf::from)
}

/// Follows the XDG Base Directory Specification: a relative path is ignored.
#[cfg(not(windows))]
fn user_data_dir(
    variable: impl Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    variable("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .or_else(|| Some(home.filter(|home| home.is_absolute())?.join(".local/share")))
}

fn postgres_url(url: OsString) -> Result<String, ConfigError> {
    url.into_string()
        .ok()
        .filter(|url| url.starts_with("postgres://") || url.starts_with("postgresql://"))
        .ok_or(ConfigError::DatabaseUrl)
}
