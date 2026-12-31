//! `cargo xtask arch-check`: the packages of this repository depend on each other inward only.
//! docs/architecture.md describes the rings.

#[cfg(test)]
mod tests;

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::{TaskResult, WEB, files};

struct Ring {
    name: &'static str,
    /// The rings it can depend on.
    may_use: &'static [&'static str],
    external: External,
}

/// Which packages from outside this repository a ring can depend on.
enum External {
    Any,
    Only(&'static [&'static str]),
}

const RUST: &[Ring] = &[
    Ring {
        name: "domain",
        may_use: &[],
        external: External::Only(&[]),
    },
    Ring {
        name: "application",
        may_use: &["domain"],
        external: External::Only(&["thiserror"]),
    },
    Ring {
        name: "adapter",
        may_use: &["domain", "application"],
        external: External::Any,
    },
    Ring {
        name: "root",
        may_use: &["domain", "application", "adapter"],
        external: External::Any,
    },
    Ring {
        name: "cli",
        may_use: &["domain", "application", "root"],
        external: External::Any,
    },
    Ring {
        name: "service",
        may_use: &["domain", "application", "adapter", "root"],
        external: External::Any,
    },
    Ring {
        name: "tool",
        may_use: &[],
        external: External::Any,
    },
];

const TYPESCRIPT: &[Ring] = &[
    Ring {
        name: "presentation",
        may_use: &[],
        external: External::Only(&[]),
    },
    Ring {
        name: "adapter",
        may_use: &["presentation"],
        external: External::Only(&[]),
    },
    Ring {
        name: "ui",
        may_use: &["presentation", "adapter"],
        external: External::Any,
    },
];

struct Package {
    name: String,
    /// From `[package.metadata.app]` in Cargo.toml, or from `"app"` in package.json.
    ring: String,
    /// Dependencies inside this repository.
    internal: Vec<String>,
    /// Runtime dependencies from outside.
    external: Vec<String>,
}

pub(crate) fn run(root: &Path) -> TaskResult {
    let crates = crates(root)?;
    let mut errors = check(RUST, &crates);
    errors.extend(inline_tests(root)?);
    let mut count = crates.len();
    if root.join(WEB).is_dir() {
        let packages = web_packages(root)?;
        errors.extend(check(TYPESCRIPT, &packages));
        count += packages.len();
    }
    if errors.is_empty() {
        println!("architecture ok: {count} packages checked");
        Ok(())
    } else {
        Err(errors.join("\n       "))
    }
}

fn check(rings: &[Ring], packages: &[Package]) -> Vec<String> {
    let mut errors = Vec::new();
    for package in packages {
        let Package { name, ring, .. } = package;
        let Some(rule) = rings.iter().find(|rule| rule.name == ring) else {
            errors.push(format!("{name}: unknown ring \"{ring}\" in its manifest"));
            continue;
        };
        for used in &package.internal {
            let target = packages.iter().find(|other| other.name == *used);
            let target = target.map_or("not in the workspace", |target| &target.ring);
            if !rule.may_use.contains(&target) {
                errors.push(format!(
                    "{name} ({ring}) must not depend on {used} ({target})"
                ));
            }
        }
        if let External::Only(allowed) = rule.external {
            for used in &package.external {
                if !allowed.contains(&used.as_str()) {
                    errors.push(format!(
                        "{name} ({ring}) must not depend on the external package {used}"
                    ));
                }
            }
        }
    }
    errors
}

fn crates(root: &Path) -> Result<Vec<Package>, String> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo metadata: {message}"));
    }
    let metadata: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cargo metadata: {error}"))?;
    let packages = metadata["packages"].as_array();
    Ok(packages.into_iter().flatten().map(crate_package).collect())
}

fn crate_package(package: &Value) -> Package {
    let dependencies = package["dependencies"].as_array().into_iter().flatten();
    // The kind of a normal dependency is null. The others are "dev" and "build".
    let (internal, external): (Vec<_>, Vec<_>) = dependencies
        .filter(|dependency| dependency["kind"].is_null())
        .partition(|dependency| dependency["path"].is_string());
    let names = |dependencies: Vec<&Value>| {
        dependencies
            .into_iter()
            .map(|dependency| text(&dependency["name"]))
            .collect()
    };
    Package {
        name: text(&package["name"]),
        ring: text(&package["metadata"]["app"]["ring"]),
        internal: names(internal),
        external: names(external),
    }
}

fn web_packages(root: &Path) -> Result<Vec<Package>, String> {
    let web = root.join(WEB);
    let mut packages = Vec::new();
    for path in files::find(&web, |path| path.ends_with("package.json"))? {
        // web/package.json is the workspace itself.
        if path.parent() != Some(&web) {
            let manifest = serde_json::from_str(&files::read(&path)?)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            packages.push(web_package(&manifest));
        }
    }
    Ok(packages)
}

fn web_package(manifest: &Value) -> Package {
    let is_internal = |version: &Value| {
        version
            .as_str()
            .is_some_and(|version| version.starts_with("workspace:"))
    };
    let names = |fields: &[&str], internal: bool| {
        fields
            .iter()
            .filter_map(|field| manifest[*field].as_object())
            .flatten()
            .filter(|(_, version)| is_internal(version) == internal)
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>()
    };
    let runtime = ["dependencies", "peerDependencies", "optionalDependencies"];
    Package {
        name: text(&manifest["name"]),
        ring: text(&manifest["app"]["ring"]),
        internal: [names(&runtime, true), names(&["devDependencies"], true)].concat(),
        external: names(&runtime, false),
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

/// Unit tests go into a `tests.rs` beside the code.
fn inline_tests(root: &Path) -> Result<Vec<String>, String> {
    let mut errors = Vec::new();
    for path in files::find(root, |path| {
        path.extension().is_some_and(|extension| extension == "rs")
    })? {
        if files::read(&path)?
            .lines()
            .any(|line| line == "mod tests {")
        {
            errors.push(format!("{}: move the tests to tests.rs", path.display()));
        }
    }
    Ok(errors)
}
