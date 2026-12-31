//! The web server.

mod config;
mod health;
mod serve;

use std::error::Error;
use std::process::ExitCode;

use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

use crate::config::Config;

const USAGE: &str = "\
expenses-server           Run the web server
expenses-server health    Exit with code 0 if the running server is healthy

ENVIRONMENT:
    HOST      The IP address to listen on [127.0.0.1]. 0.0.0.0 listens on all networks
    PORT      The port to listen on [3000]. 0 selects a free port
    DATA_DIR  The folder for the data [expenses in the user's data folder, such as ~/.local/share]
    DATABASE_URL
              The URL of a PostgreSQL database, used instead of DATA_DIR
    CURRENCY  The currency of all amounts [EUR]
    WEB_DIR   The folder of the built front end. If it is not set, only the API runs
    RUST_LOG  What to log [info], for example warn or tower_http=debug
";

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(|one| one.to_string_lossy()).collect();
    let arguments: Vec<&str> = arguments.iter().map(AsRef::as_ref).collect();
    let result = match arguments[..] {
        [] => serve(),
        ["health"] => health(),
        ["--help" | "-h"] => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn serve() -> Result<(), Box<dyn Error>> {
    let config = Config::from_env()?;
    let shared = app::Config::from_env()?;
    // Standard output is only for the URL.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .with_writer(std::io::stderr)
        .init();
    let use_cases = app::open(&shared)?;
    let router = adapter_http::router(use_cases, shared.currency, config.web_dir.as_deref());
    serve::run(router, config.address)
}

fn health() -> Result<(), Box<dyn Error>> {
    health::ask(Config::from_env()?.address)
}
