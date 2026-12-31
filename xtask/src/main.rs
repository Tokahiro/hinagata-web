//! The tasks of this repository.

mod arch;
mod check;
mod e2e;
mod files;
mod openapi;
mod remove;

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
cargo xtask <TASK>

TASKS:
    check       Run all checks except the browser test
    e2e         Build the server and the front end, and run the browser test
    arch-check  Check that dependencies between the packages point inward, and that unit tests are
                in files of their own
    openapi     Write openapi.json from the code of the web server
    remove      Delete the parts that a new project does not need: see docs/new-project.md
";

const WEB: &str = "web";

type TaskResult = Result<(), String>;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match arguments[..] {
        ["check"] => check::run(&root()),
        ["e2e"] => e2e::run(&root()),
        ["arch-check"] => arch::run(&root()),
        ["openapi"] => openapi::run(&root()),
        ["remove", ref parts @ ..] => remove::run(&root(), parts),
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
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The root of the repository. The variable is set by `cargo run` and is right even if the folder
/// was moved after the build.
fn root() -> PathBuf {
    let package = std::env::var_os("CARGO_MANIFEST_DIR")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    package
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Runs `command` in `folder` and shows its output.
fn step(folder: &Path, command: &mut Command) -> TaskResult {
    let program = command.get_program().to_string_lossy().into_owned();
    let arguments = command
        .get_args()
        .map(|argument| argument.to_string_lossy());
    let line = format!("{program} {}", arguments.collect::<Vec<_>>().join(" "));
    println!("==> {line}");
    match command.current_dir(folder).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("`{line}` failed ({status})")),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Err(format!("{program} is not installed, and `{line}` needs it"))
        }
        Err(error) => Err(format!("`{line}`: {error}")),
    }
}
