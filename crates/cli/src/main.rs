//! The command line. Each command runs one use case and prints its result.

mod amount;
mod args;
mod commands;
mod failure;

use std::io::{self, ErrorKind, Write};
use std::process::ExitCode;

use app::Config;
use clap::Parser;

use crate::args::Cli;
use crate::failure::Failure;

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("error: {}", failure.message);
            ExitCode::from(failure.code)
        }
    }
}

fn run(cli: &Cli) -> Result<(), Failure> {
    let config = Config::from_env()?;
    let use_cases = app::open(&config)?;
    let answer = commands::run(&cli.command, &use_cases, &config.currency)?;
    let text = if cli.json {
        format!("{:#}\n", answer.json)
    } else {
        answer.text
    };
    match io::stdout().write_all(text.as_bytes()) {
        // The reader has closed the pipe, as `head` does.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result.map_err(Failure::from),
    }
}
