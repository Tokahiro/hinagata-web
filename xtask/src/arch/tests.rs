use serde_json::json;

use super::{Package, RUST, TYPESCRIPT, check, crate_package, web_package};

fn package(name: &str, ring: &str, internal: &[&str], external: &[&str]) -> Package {
    let owned = |names: &[&str]| names.iter().map(ToString::to_string).collect();
    Package {
        name: name.to_string(),
        ring: ring.to_string(),
        internal: owned(internal),
        external: owned(external),
    }
}

#[test]
fn dependencies_point_inward() {
    let errors = check(
        RUST,
        &[
            package("domain", "domain", &["store"], &["serde"]),
            package("application", "application", &["domain"], &["thiserror"]),
            package("store", "adapter", &["domain", "elsewhere"], &["rusqlite"]),
        ],
    );
    assert_eq!(
        errors,
        [
            "domain (domain) must not depend on store (adapter)",
            "domain (domain) must not depend on the external package serde",
            "store (adapter) must not depend on elsewhere (not in the workspace)",
        ]
    );
}

#[test]
fn every_package_names_a_known_ring() {
    let errors = check(TYPESCRIPT, &[package("new", "domain", &[], &[])]);
    assert_eq!(errors, ["new: unknown ring \"domain\" in its manifest"]);
}

#[test]
fn a_crate_is_read_from_cargo_metadata() {
    let package = crate_package(&json!({
        "name": "app",
        "metadata": { "app": { "ring": "root" } },
        "dependencies": [
            { "name": "domain", "kind": null, "path": "/crates/domain" },
            { "name": "log", "kind": null },
            { "name": "tempfile", "kind": "dev" },
        ],
    }));
    assert_eq!(package.ring, "root");
    assert_eq!(package.internal, ["domain"]);
    assert_eq!(package.external, ["log"]);
}

#[test]
fn a_web_package_is_read_from_its_manifest() {
    let package = web_package(&json!({
        "name": "@app/adapter",
        "app": { "ring": "adapter" },
        "dependencies": { "@app/presentation": "workspace:*", "solid-js": "2.0.6" },
        "peerDependencies": { "react": "19.3.1" },
        "devDependencies": { "@app/other": "workspace:*", "typescript": "7.1.2" },
    }));
    assert_eq!(package.ring, "adapter");
    assert_eq!(package.internal, ["@app/presentation", "@app/other"]);
    assert_eq!(package.external, ["solid-js", "react"]);
}
