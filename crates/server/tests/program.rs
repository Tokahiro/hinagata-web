//! Runs the real program.
#![cfg(unix)]

mod support;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread::sleep;
use std::time::Duration;

use support::{Server, answer, program};

#[test]
fn it_reports_its_health_and_exits_with_0() {
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(program().env("DATA_DIR", folder.path()));
    assert_eq!(server.call("GET", "/health", ""), (200, "ok".to_string()));

    let port = server.address.rsplit(':').next().unwrap().to_string();
    let health = |host: &str| {
        let mut command = program();
        command.arg("health").env("HOST", host).env("PORT", &port);
        command.output().unwrap()
    };
    // As in the container.
    for host in ["127.0.0.1", "0.0.0.0"] {
        let output = health(host);
        assert!(output.status.success(), "{output:?}");
    }

    // An idle keep-alive connection must not delay the shutdown.
    let idle = server.connect();
    server.terminate();
    assert_eq!(server.wait().code(), Some(0));
    drop(idle);

    let output = health("127.0.0.1");
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("does not answer"), "{message}");
}

#[test]
fn the_shutdown_waits_for_open_requests() {
    let body = r#"{"id":"0190b6a0-0000-7000-8000-00000000000a","name":"Anna"}"#;
    let folder = tempfile::tempdir().unwrap();
    let mut server = Server::start(program().env("DATA_DIR", folder.path()));
    let mut open = server.connect();
    write!(
        open,
        "POST /api/people HTTP/1.1\r\nHost: {}\r\nExpect: 100-continue\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        server.address,
        body.len()
    )
    .unwrap();
    // 100 Continue: the handler is waiting for the body.
    let go_on = "HTTP/1.1 100 Continue\r\n\r\n";
    let mut said = vec![0; go_on.len()];
    open.read_exact(&mut said).unwrap();
    assert_eq!(said, go_on.as_bytes());

    server.terminate();
    // The shutdown has started when the server refuses new connections.
    while TcpStream::connect(&server.address).is_ok() {
        sleep(Duration::from_millis(10));
    }
    open.write_all(body.as_bytes()).unwrap();
    let (status, person) = answer(open);
    assert_eq!(status, 201, "{person}");
    assert_eq!(server.wait().code(), Some(0));

    let server = Server::start(program().env("DATA_DIR", folder.path()));
    let (_, household) = server.call("GET", "/api/household", "");
    assert!(household.contains("Anna"), "{household}");
}

/// One client sends nothing, the other one incomplete headers.
#[test]
fn a_connection_without_complete_headers_is_closed() {
    let folder = tempfile::tempdir().unwrap();
    let server = Server::start(program().env("DATA_DIR", folder.path()));
    let mut silent = server.connect();
    let mut half = server.connect();
    half.write_all(b"GET /health HTTP/1.1\r\n").unwrap();
    for connection in [&mut silent, &mut half] {
        // A read timeout here means that the server did not close the connection.
        connection.read_to_end(&mut Vec::new()).unwrap();
    }
    assert_eq!(server.call("GET", "/health", "").0, 200);
}

#[test]
fn startup_errors_are_reported() {
    let failure = |arguments: &[&str], variables: &[(&str, &str)]| {
        let mut command = program();
        command.args(arguments).envs(variables.iter().copied());
        let output = command.output().unwrap();
        assert!(output.stdout.is_empty(), "{output:?}");
        let message = String::from_utf8(output.stderr).unwrap();
        (output.status.code().unwrap(), message)
    };
    let (code, message) = failure(&["helth"], &[]);
    assert_eq!(code, 2);
    assert!(message.contains("expenses-server health"), "{message}");

    let (code, message) = failure(&[], &[("PORT", "http")]);
    assert_eq!(code, 1);
    assert!(message.starts_with("error: PORT"), "{message}");

    let folder = tempfile::tempdir().unwrap();
    let server = Server::start(program().env("DATA_DIR", folder.path()));
    let port = server.address.rsplit(':').next().unwrap();
    let data = folder.path().to_str().unwrap();
    let (code, message) = failure(&[], &[("PORT", port), ("DATA_DIR", data)]);
    assert_eq!(code, 1);
    assert!(message.contains("cannot listen on"), "{message}");
}
