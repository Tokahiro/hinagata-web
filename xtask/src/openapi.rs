//! `cargo xtask openapi`: writes openapi.json. A test in `adapter-http` checks that it is current.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::TaskResult;

const FILE: &str = "openapi.json";

pub(crate) fn run(root: &Path) -> TaskResult {
    let output = Command::new("cargo")
        .args(["run", "--quiet", "--locked"])
        .args(["--package", "adapter-http", "--example", "openapi"])
        .current_dir(root)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("cargo: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "the program that prints {FILE} failed ({})",
            output.status
        ));
    }
    fs::write(root.join(FILE), output.stdout).map_err(|error| format!("{FILE}: {error}"))?;
    println!("{FILE} is written");
    Ok(())
}
