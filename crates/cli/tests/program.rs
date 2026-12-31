use std::process::{Command, Output};

use serde_json::{Value, json};
use tempfile::TempDir;

const ID: &str = "0190b6a0-0000-7000-8000-000000000001";

/// The program with its own data folder.
struct Program(TempDir);

impl Program {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn with_anna_and_ben() -> Self {
        let program = Self::new();
        program.lines(&["person", "add", "Anna"]);
        program.lines(&["person", "add", "Ben"]);
        program
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_expenses"));
        command
            .args(arguments)
            .env("DATA_DIR", self.0.path())
            .env_remove("DATABASE_URL")
            .env_remove("CURRENCY");
        command
    }

    fn run(&self, arguments: &[&str]) -> Output {
        self.command(arguments).output().unwrap()
    }

    /// Runs a command that must succeed and returns its output.
    fn lines(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);
        assert!(output.status.success(), "{arguments:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{arguments:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    fn json(&self, arguments: &[&str]) -> Value {
        serde_json::from_str(&self.lines(&[arguments, &["--json"]].concat())).unwrap()
    }

    /// Runs a command that must fail and returns its exit code and message.
    fn failure(&self, arguments: &[&str]) -> (i32, String) {
        failure(&self.run(arguments))
    }
}

fn failure(output: &Output) -> (i32, String) {
    assert!(output.stdout.is_empty(), "{output:?}");
    let message = String::from_utf8(output.stderr.clone()).unwrap();
    assert!(message.starts_with("error: "), "{message}");
    (output.status.code().unwrap(), message)
}

#[test]
fn people_expenses_and_the_settlement() {
    let program = Program::with_anna_and_ben();
    assert_eq!(program.lines(&["person", "list"]), "Anna\nBen\n");
    assert_eq!(program.lines(&["list"]), "");

    let added = program.lines(&["add", "Dinner", "12,51", "--paid-by", "anna", "--id", ID]);
    assert_eq!(
        added,
        format!("{ID}  12.51 EUR  Dinner, paid by Anna for Anna, Ben\n")
    );
    program.lines(&[
        "add",
        "Bus",
        "2.50",
        "--paid-by",
        "Ben",
        "--shared-by",
        "Anna",
    ]);

    let list = program.lines(&["list"]);
    assert!(
        list.lines()
            .next()
            .unwrap()
            .ends_with("2.50 EUR  Bus, paid by Ben for Anna"),
        "{list}"
    );
    assert!(list.ends_with(&added), "{list}");

    // The ids are random, so either sharer can get the remaining cent.
    let settle = program.lines(&["settle"]);
    assert!(
        ["Ben pays Anna 3.75 EUR\n", "Ben pays Anna 3.76 EUR\n"].contains(&&*settle),
        "{settle}"
    );
    let balances = program.lines(&["balances"]);
    assert!(
        balances.starts_with("Anna  3.7") && balances.contains("Ben  -3.7"),
        "{balances}"
    );

    assert_eq!(program.lines(&["remove", ID]), format!("{ID}\n"));
    assert_eq!(program.lines(&["settle"]), "Anna pays Ben 2.50 EUR\n");
}

#[test]
fn json_amounts_are_whole_cents() {
    let program = Program::with_anna_and_ben();
    let mut added = program.json(&["add", "Dinner", "12.50", "--paid-by", "Anna", "--id", ID]);
    assert_eq!(program.json(&["list"]), json!([added]));
    assert!(added["addedAt"].take().as_i64().unwrap() > 1_700_000_000_000);
    assert_eq!(
        added,
        json!({
            "id": ID, "what": "Dinner", "cents": 1250, "paidBy": "Anna",
            "sharedBy": ["Anna", "Ben"], "addedAt": null,
        })
    );
    assert_eq!(program.json(&["person", "list"])[1]["name"], "Ben");
    assert_eq!(
        program.json(&["balances"]),
        json!([{ "person": "Anna", "cents": 625 }, { "person": "Ben", "cents": -625 }])
    );
    assert_eq!(
        program.json(&["settle"]),
        json!([{ "from": "Ben", "to": "Anna", "cents": 625 }])
    );
    assert_eq!(program.json(&["remove", ID]), json!({ "removed": ID }));
}

#[test]
fn errors_have_the_documented_exit_codes() {
    let program = Program::with_anna_and_ben();
    for (code, arguments) in [
        (2, &["fly"][..]),
        (2, &["add", "Dinner", "a lot", "--paid-by", "Anna"]),
        (2, &["add", "Dinner", "0", "--paid-by", "Anna"]),
        (2, &["person", "add", " "]),
        (2, &["remove", "1"]),
        (3, &["add", "Dinner", "1", "--paid-by", "Clara"]),
        (3, &["remove", ID]),
        (4, &["person", "add", "ANNA"]),
    ] {
        let (found, message) = program.failure(arguments);
        assert_eq!(found, code, "{arguments:?}: {message}");
    }
}

#[test]
fn a_bad_configuration_or_a_broken_database_exits_with_1() {
    let program = Program::new();
    let output = program
        .command(&["list"])
        .env("CURRENCY", "euro")
        .output()
        .unwrap();
    let (code, message) = failure(&output);
    assert_eq!(code, 1, "{message}");
    assert!(message.contains("CURRENCY"), "{message}");

    std::fs::create_dir(program.0.path().join("household.db")).unwrap();
    let (code, message) = program.failure(&["list"]);
    assert_eq!(code, 1, "{message}");
    assert!(message.contains("household.db"), "{message}");
}

#[test]
fn a_closed_pipe_is_not_an_error() {
    let program = Program::with_anna_and_ben();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut list = program.command(&["person", "list"]);
    assert!(list.stdout(writer).status().unwrap().success());
}
