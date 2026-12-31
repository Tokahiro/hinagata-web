//! A server with in-memory adapters.

use std::path::Path;

use adapter_memory::{MemoryStore, SteppingClock};
use application::{HouseholdStore, UseCases};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

pub const DINNER: &str = "/api/expenses/0190b6a0-0000-7000-8000-000000000001";

pub struct Answer {
    /// The method and the path, for assertion messages.
    asked: String,
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub text: String,
}

impl Answer {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or_else(|_| panic!("no JSON: {}", self.text))
    }

    pub fn header(&self, name: &str) -> &str {
        let value = self.headers.get(name);
        let value = value.unwrap_or_else(|| panic!("{}: no {name}", self.asked));
        value.to_str().unwrap()
    }

    /// Checks that the response is a valid problem and returns its status and code.
    pub fn problem(&self) -> (u16, String) {
        let content_type = self.header("content-type");
        let asked = format!("{}: {} {}", self.asked, self.status, self.text);
        assert_eq!(content_type, "application/problem+json", "{asked}");
        let problem = self.json();
        assert_eq!(problem["status"], self.status.as_u16(), "{asked}");
        assert!(!problem["title"].as_str().unwrap().is_empty(), "{problem}");
        assert!(!problem["detail"].as_str().unwrap().is_empty(), "{problem}");
        let code = problem["code"].as_str().unwrap().to_string();
        (self.status.as_u16(), code)
    }
}

pub struct Server(Router);

impl Server {
    pub fn new() -> Self {
        Self::on(MemoryStore::default(), None)
    }

    pub fn on(store: impl HouseholdStore + 'static, web_dir: Option<&Path>) -> Self {
        let use_cases = UseCases::new(store, SteppingClock::default());
        Self(adapter_http::router(
            use_cases,
            "CHF".parse().unwrap(),
            web_dir,
        ))
    }

    pub async fn send(&self, request: Request<Body>) -> Answer {
        let asked = format!("{} {}", request.method(), request.uri());
        let response = self.0.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let body = to_bytes(body, usize::MAX).await.unwrap();
        Answer {
            asked,
            status: parts.status,
            headers: parts.headers,
            text: String::from_utf8(body.to_vec()).unwrap(),
        }
    }

    pub async fn call(&self, method: &str, path: &str) -> Answer {
        self.send(request(method, path).body(Body::empty()).unwrap())
            .await
    }

    pub async fn call_with(&self, method: &str, path: &str, body: &Value) -> Answer {
        let request = request(method, path)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    /// Adds a person and returns the id.
    pub async fn person(&self, name: &str) -> String {
        let id = Uuid::new_v4().to_string();
        let answer = self
            .call_with("POST", "/api/people", &json!({ "id": id, "name": name }))
            .await;
        assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.text);
        assert_eq!(answer.json(), json!({ "id": id, "name": name.trim() }));
        id
    }
}

pub fn request(method: &str, path: &str) -> axum::http::request::Builder {
    Request::builder().method(method).uri(path)
}
