//! Two servers on one PostgreSQL database. Delete this file with `crates/adapter-postgres`.
#![cfg(unix)]

mod support;

use std::time::{SystemTime, UNIX_EPOCH};

use support::{Server, program};

/// `TEST_DATABASE_URL` is the URL of a database in which the test can write.
#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn two_servers_share_one_postgresql_database() {
    let url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL: the URL of a test database");
    let start = || Server::start(program().env("DATABASE_URL", &url));
    let mut servers = [start(), start()];

    // The database still has the people of earlier runs, so the name must be unique.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let id = format!(
        "0190b6a0-0000-7000-8000-{:012x}",
        now.as_nanos() & 0xffff_ffff_ffff
    );
    let person = format!(r#"{{"id":"{id}","name":"{id}"}}"#);
    let (status, answer) = servers[0].call("POST", "/api/people", &person);
    assert_eq!(status, 201, "{answer}");
    let (status, answer) = servers[1].call("POST", "/api/people", &person);
    assert_eq!(status, 201, "{answer}");
    let (_, household) = servers[1].call("GET", "/api/household", "");
    assert!(household.contains(&id), "{household}");

    for server in &mut servers {
        assert_eq!(server.call("GET", "/health", "").0, 200);
        server.terminate();
        assert_eq!(server.wait().code(), Some(0));
    }
}
