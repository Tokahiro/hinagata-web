//! `cargo xtask remove <part>..`: deletes the parts that a new project does not need, and then this
//! task itself. CI removes each part and runs `cargo xtask check` on the rest.

use std::fs;
use std::ops::Range;
use std::path::Path;
use std::process::Command;

use crate::{TaskResult, WEB, files, step};

const PARTS: &str = "web, server, cli, postgres";

const CI: &str = ".github/workflows/ci.yml";
const DEPENDABOT: [&str; 2] = [".github/dependabot.yml", ".github/dependabot.yml.example"];
const MAIN: &str = "xtask/src/main.rs";

pub(crate) fn run(root: &Path, parts: &[&str]) -> TaskResult {
    let repository = Repository(root);
    // The front end is of no use without the server.
    let web = parts.contains(&"web") || parts.contains(&"server");
    for part in parts {
        match *part {
            "web" | "server" | "cli" | "postgres" => {}
            other => return Err(format!("there is no part {other}. The parts: {PARTS}")),
        }
    }
    if web {
        repository.remove_web()?;
    }
    if parts.contains(&"server") {
        repository.remove_server()?;
    }
    if parts.contains(&"cli") {
        repository.delete(&["crates/cli"])?;
    }
    if parts.contains(&"postgres") {
        repository.remove_postgres()?;
    }
    repository.remove_this_task()?;

    step(root, Command::new("cargo").args(["update", "--workspace"]))?;
    step(root, Command::new("cargo").args(["fmt", "--all"]))
}

struct Repository<'a>(&'a Path);

impl Repository<'_> {
    fn remove_web(&self) -> TaskResult {
        self.delete(&[WEB, "xtask/src/e2e.rs"])?;
        self.lines(MAIN, &["mod e2e;", "    e2e  ", "[\"e2e\"]"])?;
        self.block(CI, "  e2e:")?;
        self.block(CI, "      - uses: oven-sh/setup-bun")?;
        self.dependabot("bun")?;
        self.paragraph("Dockerfile", "FROM oven/bun")?;
        self.lines("Dockerfile", &["COPY --from=web"])?;
        self.replace("Dockerfile", " WEB_DIR=/web", "")?;
        self.lines(".dockerignore", &["web", "node_modules", "dist"])?;
        self.lines(".gitignore", &["/web/", "node_modules"])
    }

    fn remove_server(&self) -> TaskResult {
        self.delete(&[
            "crates/adapter-http",
            "crates/server",
            "openapi.json",
            "xtask/src/openapi.rs",
            "Dockerfile",
            ".dockerignore",
            "compose.yml",
        ])?;
        self.lines(MAIN, &["mod openapi;", "    openapi  ", "[\"openapi\"]"])?;
        self.block(CI, "  container:")?;
        self.dependabot("docker")
    }

    fn remove_postgres(&self) -> TaskResult {
        self.delete(&["crates/adapter-postgres", "docs/adr/0004-postgresql.md"])?;

        let manifest = "crates/app/Cargo.toml";
        self.paragraph(manifest, "[features]")?;
        self.lines(manifest, &["adapter-postgres"])?;
        let open = "crates/app/src/lib.rs";
        self.block(open, "    Postgres(")?;
        self.block(open, "    NoPostgres")?;
        self.block(open, "        Place::Postgres(url)")?;
        self.block(open, "        Place::Postgres(_)")?;
        let config = "crates/app/src/config.rs";
        self.block(config, "    Postgres(")?;
        self.block(config, "impl fmt::Debug for Place")?;
        self.lines(config, &["use std::fmt;"])?;
        self.replace(
            config,
            "#[derive(Clone, PartialEq, Eq)]\npub enum Place",
            "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Place",
        )?;
        self.block(config, "    DatabaseUrl,")?;
        self.block(config, "fn postgres_url(")?;
        self.replace(
            config,
            "match set(\"DATABASE_URL\") {
            Some(url) => Place::Postgres(postgres_url(url)?),
            None => Place::Folder(data_dir(set, home)?),
        };",
            "Place::Folder(data_dir(set, home)?);",
        )?;
        self.block("crates/app/tests/wiring.rs", "fn a_database_url_")?;

        if self.0.join("crates/server").is_dir() {
            self.delete(&["crates/server/tests/postgresql.rs"])?;
            let manifest = "crates/server/Cargo.toml";
            self.replace(
                manifest,
                "app = { workspace = true, features = [\"postgres\"] }",
                "app.workspace = true",
            )?;
            self.block("crates/server/src/main.rs", "    DATABASE_URL")?;
            self.lines("crates/server/tests/support/mod.rs", &["DATABASE_URL"])?;
            self.block("compose.yml", "      DATABASE_URL")?;
        }
        if self.0.join("crates/cli").is_dir() {
            self.paragraph("crates/cli/Cargo.toml", "[features]")?;
            self.replace(
                "crates/cli/src/args.rs",
                "\n  DATABASE_URL
            the URL of a PostgreSQL database, used instead of DATA_DIR. Only in a program built
            with --features postgres",
                "",
            )?;
            self.lines("crates/cli/tests/program.rs", &["DATABASE_URL"])?;
        }

        self.block(CI, "    services:")?;
        self.replace(
            CI,
            "    env:
      TEST_DATABASE_URL: postgres://postgres:postgres@127.0.0.1:5432/postgres\n",
            "",
        )?;
        let check = "xtask/src/check.rs";
        self.block(check, "const TEST_DATABASE")?;
        self.block(check, "fn postgres(")?;
        self.lines(check, &["postgres(root)"])
    }

    fn remove_this_task(&self) -> TaskResult {
        self.delete(&["xtask/src/remove.rs"])?;
        self.lines(MAIN, &["mod remove;", "    remove  ", "[\"remove\""])?;
        self.block(CI, "  remove:")
    }

    fn dependabot(&self, ecosystem: &str) -> TaskResult {
        for file in DEPENDABOT {
            if self.0.join(file).is_file() {
                self.block(file, &format!("  - package-ecosystem: {ecosystem}"))?;
            }
        }
        Ok(())
    }

    fn delete(&self, paths: &[&str]) -> TaskResult {
        for path in paths {
            let full = self.0.join(path);
            let deleted = if full.is_dir() {
                fs::remove_dir_all(&full)
            } else {
                fs::remove_file(&full)
            };
            deleted.map_err(|error| format!("{path}: {error}"))?;
        }
        Ok(())
    }

    /// Deletes each line that contains one of `parts`.
    fn lines(&self, file: &str, parts: &[&str]) -> TaskResult {
        self.edit(file, |text| {
            let found = |part: &&&str| !text.contains(**part);
            if let Some(missing) = parts.iter().find(found) {
                return Err((*missing).to_string());
            }
            Ok(text
                .split_inclusive('\n')
                .filter(|line| !parts.iter().any(|part| line.contains(part)))
                .collect())
        })
    }

    fn replace(&self, file: &str, old: &str, new: &str) -> TaskResult {
        self.edit(file, |text| {
            if text.contains(old) {
                Ok(text.replace(old, new))
            } else {
                Err(old.to_string())
            }
        })
    }

    /// Deletes the paragraph that contains a line starting with `start`.
    fn paragraph(&self, file: &str, start: &str) -> TaskResult {
        self.edit(file, |text| {
            let found = |paragraph: &&str| paragraph.lines().any(|line| line.starts_with(start));
            let paragraphs: Vec<&str> = text.split("\n\n").collect();
            if !paragraphs.iter().any(&found) {
                return Err(start.to_string());
            }
            let kept = paragraphs.into_iter().filter(|paragraph| !found(paragraph));
            Ok(kept.collect::<Vec<_>>().join("\n\n"))
        })
    }

    /// Deletes each block whose first line starts with `start`.
    fn block(&self, file: &str, start: &str) -> TaskResult {
        self.edit(file, |text| {
            let mut lines: Vec<&str> = text.lines().collect();
            let mut found = false;
            while let Some(first) = lines.iter().position(|line| line.starts_with(start)) {
                lines.drain(block_at(&lines, first));
                found = true;
            }
            if found {
                Ok(lines.join("\n") + "\n")
            } else {
                Err(start.to_string())
            }
        })
    }

    /// `change` returns the text that it did not find as an error.
    fn edit(&self, file: &str, change: impl Fn(&str) -> Result<String, String>) -> TaskResult {
        let path = self.0.join(file);
        // A checkout on Windows can have CRLF.
        let text = files::read(&path)?.replace("\r\n", "\n");
        let text = change(&text)
            .map_err(|missing| format!("{file} does not contain {missing:?}: update remove.rs"))?;
        fs::write(&path, text).map_err(|error| format!("{file}: {error}"))
    }
}

/// The lines of the block that starts at `first`: the comments and attributes above it, the lines
/// below it with a deeper indentation, and its closing bracket.
fn block_at(lines: &[&str], first: usize) -> Range<usize> {
    let depth = indentation(lines[first]);
    let start = lines[..first]
        .iter()
        .rposition(|line| {
            let above = line.trim_start();
            indentation(line) != depth || !(above.starts_with("//") || above.starts_with('#'))
        })
        .map_or(0, |last_kept| last_kept + 1);

    let mut end = first + 1;
    while let Some(line) = lines.get(end) {
        let closes = indentation(line) == depth && line.trim_start().starts_with(['}', ']', ')']);
        if !(line.is_empty() || closes || indentation(line) > depth) {
            break;
        }
        end += 1;
        if closes && !line.ends_with('{') {
            break;
        }
    }
    // Keep one empty line between the neighbors.
    if start > 0 && !lines[start - 1].is_empty() {
        while lines[end - 1].is_empty() {
            end -= 1;
        }
    }
    start..end
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
