//! `cargo xtask e2e`: the browser test, with the real server and the built front end.

use std::path::Path;
use std::process::Command;

use crate::{TaskResult, WEB, step};

pub(crate) fn run(root: &Path) -> TaskResult {
    let web = root.join(WEB);
    if !web.is_dir() {
        return Err(format!(
            "there is no {WEB}/, so there is no front end to test"
        ));
    }
    step(
        root,
        Command::new("cargo").args(["build", "--locked", "--package", "server"]),
    )?;
    step(
        &web,
        Command::new("bun").args(["install", "--frozen-lockfile"]),
    )?;
    step(&web, Command::new("bun").args(["run", "build"]))?;

    // The server is in the same target folder as this program.
    let server = std::env::current_exe()
        .map_err(|error| format!("the folder of the programs: {error}"))?
        .with_file_name(format!("expenses-server{}", std::env::consts::EXE_SUFFIX));
    step(
        &web,
        Command::new("bun")
            .args(["run", "e2e"])
            .env("SERVER", server),
    )
}
