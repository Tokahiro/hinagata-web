use std::io::{self, Write};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use application::{HouseholdStore, PersonAdded, Records, StoreError};
use axum::body::{Body, Bytes};
use axum::http::StatusCode;
use domain::{Expense, ExpenseId, Person};
use futures_util::stream;
use tokio::time::{Instant, advance};

use crate::support::{DINNER, Server, request};

/// Returns an error from every method, and panics in `records`.
struct BrokenStore;

fn failure<T>() -> Result<T, StoreError> {
    Err(StoreError::new("disk 7 is on fire"))
}

impl HouseholdStore for BrokenStore {
    fn people(&self) -> Result<Vec<Person>, StoreError> {
        failure()
    }

    fn add_person(&self, _: &Person) -> Result<PersonAdded, StoreError> {
        failure()
    }

    fn records(&self) -> Result<Records, StoreError> {
        panic!("this panic belongs to the test")
    }

    fn add_expense(&self, _: &Expense) -> Result<Option<Expense>, StoreError> {
        failure()
    }

    fn remove_expense(&self, _: ExpenseId) -> Result<bool, StoreError> {
        failure()
    }
}

#[tokio::test]
async fn the_cause_of_an_internal_error_is_not_exposed() {
    let server = Server::on(BrokenStore, None);
    for (method, path, status) in [
        ("GET", "/health", 503),
        ("DELETE", DINNER, 500),
        ("GET", "/api/household", 500),
        // Again, because the server must survive the panic.
        ("GET", "/api/household", 500),
    ] {
        let failed = server.call(method, path).await;
        assert_eq!(failed.problem(), (status, "broken".to_string()), "{path}");
        for cause in ["disk 7", "belongs"] {
            assert!(!failed.text.contains(cause), "{}", failed.text);
        }
        assert_eq!(failed.header("x-content-type-options"), "nosniff");
    }
}

#[tokio::test]
async fn cross_origin_writes_are_rejected() {
    let server = Server::new();
    let write = |headers: &[(&str, &str)]| {
        let mut request = request("DELETE", DINNER).header("host", "home:3000");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        server.send(request.body(Body::empty()).unwrap())
    };
    for headers in [
        &[("sec-fetch-site", "cross-site")][..],
        &[("sec-fetch-site", "same-site")],
        &[("origin", "http://evil.example")],
        &[("origin", "http://home:4000")],
        &[("origin", "null")],
    ] {
        let refused = write(headers).await;
        assert_eq!(refused.problem(), (403, "otherOrigin".to_string()));
    }
    // The front end, and clients without these headers. 404, because the expense does not exist.
    for headers in [
        &[("sec-fetch-site", "same-origin")][..],
        &[("origin", "http://home:3000")],
        &[],
    ] {
        assert_eq!(write(headers).await.status, StatusCode::NOT_FOUND);
    }
}

#[tokio::test(start_paused = true)]
async fn a_request_without_its_body_times_out() {
    let start = Instant::now();
    let body = Body::from_stream(stream::pending::<Result<Bytes, io::Error>>());
    let request = request("POST", "/api/people")
        .header("content-type", "application/json")
        .body(body)
        .unwrap();
    let refused = Server::new().send(request).await;
    assert_eq!(refused.problem(), (503, "tooSlow".to_string()));
    let took = start.elapsed();
    assert!(took >= adapter_http::REQUEST_TIMEOUT, "{took:?}");
    assert!(
        took < adapter_http::REQUEST_TIMEOUT + Duration::from_secs(1),
        "{took:?}"
    );
}

/// Answers only when the test says so, and then with an error.
struct SlowStore(Mutex<Receiver<()>>);

impl HouseholdStore for SlowStore {
    fn people(&self) -> Result<Vec<Person>, StoreError> {
        unimplemented!()
    }

    fn add_person(&self, _: &Person) -> Result<PersonAdded, StoreError> {
        unimplemented!()
    }

    fn records(&self) -> Result<Records, StoreError> {
        self.0.lock().unwrap().recv().unwrap();
        Err(StoreError::new("disk 8 is slow"))
    }

    fn add_expense(&self, _: &Expense) -> Result<Option<Expense>, StoreError> {
        unimplemented!()
    }

    fn remove_expense(&self, _: ExpenseId) -> Result<bool, StoreError> {
        unimplemented!()
    }
}

struct Log(Sender<String>);

impl Write for Log {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        // The other tests also log, and go on after the receiver is gone.
        let _ = self.0.send(String::from_utf8_lossy(line).into_owned());
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test(start_paused = true)]
async fn a_timeout_and_its_cause_are_logged() {
    let (log, lines) = channel();
    // For all threads, because the store runs on its own.
    tracing_subscriber::fmt()
        .with_writer(move || Log(log.clone()))
        .init();
    // The log also has lines of the other tests, but only this one is slow in `/api/household`.
    let logged = |text: &str| {
        let next = || lines.recv_timeout(Duration::from_secs(5)).ok();
        std::iter::from_fn(next).any(|line| line.contains(text) && line.contains("/api/household"))
    };

    let (answer, wait) = channel();
    let server = Server::on(SlowStore(Mutex::new(wait)), None);
    let (refused, ()) = tokio::join!(
        server.call("GET", "/api/household"),
        advance(adapter_http::REQUEST_TIMEOUT + Duration::from_millis(1))
    );
    assert_eq!(refused.problem(), (503, "tooSlow".to_string()));
    assert!(logged("the request took too long method=GET"));

    answer.send(()).unwrap();
    assert!(logged("disk 8 is slow"));
}

#[tokio::test]
async fn every_response_has_the_security_headers() {
    let server = Server::new();
    for path in ["/api/household", "/health", "/openapi.json", "/nothing"] {
        let answer = server.call("GET", path).await;
        let policy = answer.header("content-security-policy");
        assert!(policy.starts_with("default-src 'none'; "), "{policy}");
        assert!(!policy.contains("unsafe"), "{policy}");
        assert_eq!(answer.header("x-content-type-options"), "nosniff");
        assert_eq!(answer.header("referrer-policy"), "same-origin");
        assert_eq!(answer.header("cross-origin-opener-policy"), "same-origin");
        assert_eq!(answer.header("cross-origin-resource-policy"), "same-origin");
        let cache = if path.starts_with("/api/") {
            "no-store"
        } else {
            "no-cache"
        };
        assert_eq!(answer.header("cache-control"), cache, "{path}");
    }
}
