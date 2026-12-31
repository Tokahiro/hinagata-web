use std::env;
use std::ffi::OsString;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

#[cfg(test)]
mod tests;

const PORT: u16 = 3000;

/// The settings of the web server, from environment variables.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Config {
    /// `HOST` and `PORT`.
    pub(crate) address: SocketAddr,
    /// `WEB_DIR`: the built front end.
    pub(crate) web_dir: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ConfigError {
    #[error("HOST must be an IP address, such as 127.0.0.1, and not {0}")]
    Host(String),
    #[error("PORT must be a number from 0 to 65535, and not {0}")]
    Port(String),
    #[error("WEB_DIR: there is no index.html in {0}. Build the front end first")]
    WebDir(String),
}

impl Config {
    pub(crate) fn from_env() -> Result<Self, ConfigError> {
        Self::read(|name| env::var_os(name))
    }

    /// `variable` looks up an environment variable. An empty value counts as not set.
    fn read(variable: impl Fn(&str) -> Option<OsString>) -> Result<Self, ConfigError> {
        let set = |name| variable(name).filter(|value| !value.is_empty());
        let text = |name| set(name).map(|value| value.to_string_lossy().into_owned());

        let host = match text("HOST") {
            Some(host) => host.parse().map_err(|_| ConfigError::Host(host))?,
            None => IpAddr::V4(Ipv4Addr::LOCALHOST),
        };
        let port = match text("PORT") {
            Some(port) => port.parse().map_err(|_| ConfigError::Port(port))?,
            None => PORT,
        };
        let web_dir = set("WEB_DIR").map(PathBuf::from);
        if let Some(folder) = &web_dir
            && !folder.join("index.html").is_file()
        {
            return Err(ConfigError::WebDir(folder.display().to_string()));
        }
        Ok(Self {
            address: SocketAddr::new(host, port),
            web_dir,
        })
    }
}
