//! `cargo xtask check`: all checks except the browser test, as in CI.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{TaskResult, WEB, arch, files, step};

/// `bun run generate` writes these types from openapi.json.
const GENERATED: &str = "web/packages/adapter-api/src/generated";

/// The URL of a PostgreSQL database in which the tests can write.
const TEST_DATABASE: &str = "TEST_DATABASE_URL";

/// Stops at the first failure.
pub(crate) fn run(root: &Path) -> TaskResult {
    println!("==> arch-check");
    arch::run(root)?;
    cargo(root, &["fmt", "--all", "--check"])?;
    cargo(
        root,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    cargo(root, &["test", "--workspace", "--locked", "--quiet"])?;
    let mut left_out = Vec::new();
    left_out.extend(postgres(root)?);
    if has_cargo_deny() {
        cargo(root, &["deny", "--locked", "check"])?;
    } else {
        left_out.push(
            "advisories, bans, licenses and sources, because cargo-deny is missing.\n    \
             CI checks them. To check them here: cargo install cargo-deny --locked"
                .to_string(),
        );
    }
    if root.join(WEB).is_dir() {
        web(root)?;
    }

    for part in &left_out {
        println!("==> NOT CHECKED: {part}");
    }
    let other = if left_out.is_empty() { "" } else { "other " };
    println!("==> all {other}checks passed");
    Ok(())
}

/// Runs the tests that need a database. Returns what is not checked without one.
fn postgres(root: &Path) -> Result<Option<String>, String> {
    if std::env::var_os(TEST_DATABASE).is_none() {
        return Ok(Some(format!(
            "the PostgreSQL store, because {TEST_DATABASE} is not set.\n    \
             CI checks it. docs/running.md says how to check it here"
        )));
    }
    // Only these tests are marked as ignored.
    let tests = ["test", "--workspace", "--locked", "--quiet"];
    cargo(root, &[&tests[..], &["--", "--ignored"]].concat())?;
    Ok(None)
}

fn web(root: &Path) -> TaskResult {
    let web = root.join(WEB);
    let bun = |arguments: &[&str]| step(&web, Command::new("bun").args(arguments));
    bun(&["install", "--frozen-lockfile"])?;

    let generated = root.join(GENERATED);
    let committed = contents(&generated)?;
    bun(&["run", "generate"])?;
    if contents(&generated)? != committed {
        return Err(format!(
            "{GENERATED} was out of date. It is updated now: commit it"
        ));
    }

    bun(&["check"])?;
    bun(&["lint"])?;
    bun(&["fmt", "--check"])?;
    bun(&["test"])?;
    bun(&["run", "build"])
}

fn contents(folder: &Path) -> Result<BTreeMap<PathBuf, String>, String> {
    let paths = files::find(folder, |_| true)?;
    paths
        .into_iter()
        .map(|path| files::read(&path).map(|text| (path, text)))
        .collect()
}

fn cargo(root: &Path, arguments: &[&str]) -> TaskResult {
    step(root, Command::new("cargo").args(arguments))
}

fn has_cargo_deny() -> bool {
    let mut version = Command::new("cargo-deny");
    version
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    version.status().is_ok_and(|status| status.success())
}
