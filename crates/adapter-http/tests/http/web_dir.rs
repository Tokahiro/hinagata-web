//! The static files of the front end.

use std::fs;

use adapter_memory::MemoryStore;
use axum::http::StatusCode;
use tempfile::TempDir;

use crate::support::Server;

const YEAR: &str = "public, max-age=31536000, immutable";

fn server() -> (TempDir, Server) {
    let folder = tempfile::tempdir().unwrap();
    let build = folder.path().join("dist");
    fs::create_dir_all(build.join("assets")).unwrap();
    fs::write(build.join("index.html"), "<!doctype html>").unwrap();
    fs::write(build.join("sw.js"), "// worker").unwrap();
    fs::write(build.join("assets/index-B2x9.js"), "// app").unwrap();
    fs::write(folder.path().join("secret.txt"), "secret").unwrap();
    let server = Server::on(MemoryStore::default(), Some(&build));
    (folder, server)
}

#[tokio::test]
async fn only_hashed_assets_are_cached_forever() {
    let (_folder, server) = server();
    for (path, text, content_type, cache) in [
        ("/", "<!doctype html>", "text/html", "no-cache"),
        ("/index.html", "<!doctype html>", "text/html", "no-cache"),
        ("/sw.js", "// worker", "text/javascript", "no-cache"),
        ("/assets/index-B2x9.js", "// app", "text/javascript", YEAR),
    ] {
        let answer = server.call("GET", path).await;
        assert_eq!(answer.status, StatusCode::OK, "{path}");
        assert_eq!(answer.text, text);
        assert_eq!(answer.header("content-type"), content_type, "{path}");
        assert_eq!(answer.header("cache-control"), cache, "{path}");
        assert!(answer.headers.contains_key("content-security-policy"));
    }
}

#[tokio::test]
async fn an_unknown_path_is_a_404_and_not_the_front_end() {
    let (_folder, server) = server();
    for path in [
        "/assets/index-old.js",
        "/api/nothing",
        "/people",
        "/../secret.txt",
        "/%2e%2e/secret.txt",
        "/..%2fsecret.txt",
    ] {
        let answer = server.call("GET", path).await;
        assert_eq!(answer.problem(), (404, "notFound".to_string()));
        assert_ne!(answer.header("cache-control"), YEAR, "{path}");
    }
}

#[tokio::test]
async fn a_write_gets_a_405_at_a_file_and_a_404_at_an_unknown_path() {
    let (_folder, server) = server();
    for path in ["/", "/sw.js", "/assets"] {
        let answer = server.call("POST", path).await;
        assert_eq!(answer.problem(), (405, "methodNotAllowed".to_string()));
        assert_eq!(answer.header("allow"), "GET,HEAD");
    }
    for path in ["/api/nothing", "/../secret.txt", "/%00"] {
        let answer = server.call("POST", path).await;
        assert_eq!(answer.problem(), (404, "notFound".to_string()));
    }
}
