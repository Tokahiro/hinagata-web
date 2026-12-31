//! Middleware.

use std::any::Any;
use std::time::Duration;

use axum::extract::Request;
use axum::http::header::{
    ALLOW, CACHE_CONTROL, CONTENT_SECURITY_POLICY, HeaderName, REFERRER_POLICY,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use tower_http::csrf::ProtectionError;

use crate::problem::{self, Code, Problem};

/// For a request until its response starts. Longer than SQLite's busy timeout.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);

/// The front end loads only its own files and has no inline scripts or styles.
const CONTENT_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; \
                      connect-src 'self'; manifest-src 'self'; worker-src 'self'; \
                      form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

/// The build puts files with a content hash in their name here, and nothing else.
const HASHED_ASSETS: &str = "/assets/";

const HEADERS: [(HeaderName, &str); 5] = [
    (CONTENT_SECURITY_POLICY, CONTENT_POLICY),
    (X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (REFERRER_POLICY, "same-origin"),
    (
        HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin",
    ),
    (
        HeaderName::from_static("cross-origin-resource-policy"),
        "same-origin",
    ),
];

/// For the static files. `ServeDir` alone answers all methods except GET and HEAD with a 405 without
/// problem details, also at an unknown URL.
pub(crate) async fn read_only(mut request: Request, next: Next) -> Response {
    let read = matches!(*request.method(), Method::GET | Method::HEAD);
    if !read {
        *request.method_mut() = Method::GET;
    }
    let response = next.run(request).await;
    if read || response.status() == StatusCode::NOT_FOUND {
        return response;
    }
    let allow = [(ALLOW, "GET,HEAD")];
    (allow, problem::method_not_allowed().await).into_response()
}

/// Sets the security headers and Cache-Control.
pub(crate) async fn headers(request: Request, next: Next) -> Response {
    let hashed = request.uri().path().starts_with(HASHED_ASSETS);
    let api = request.uri().path().starts_with("/api/");
    let mut response = next.run(request).await;

    let good = response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED;
    let cache = match (api, hashed && good) {
        (true, _) => "no-store",
        (false, true) => "public, max-age=31536000, immutable",
        // Cached, but revalidated each time.
        (false, false) => "no-cache",
    };
    for (name, value) in HEADERS.into_iter().chain([(CACHE_CONTROL, cache)]) {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}

pub(crate) async fn time_limit(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let Ok(response) = tokio::time::timeout(REQUEST_TIMEOUT, next.run(request)).await else {
        // TraceLayer logs only requests that get a response.
        tracing::warn!(%method, %uri, "the request took too long");
        return Problem::new(
            StatusCode::SERVICE_UNAVAILABLE,
            Code::TooSlow,
            "the request took too long",
        )
        .into_response();
    };
    response
}

/// The response to a cross-origin write.
#[expect(
    clippy::needless_pass_by_value,
    reason = "CsrfLayer passes it by value"
)]
pub(crate) fn other_origin(refused: ProtectionError) -> Response {
    Problem::new(
        StatusCode::FORBIDDEN,
        Code::OtherOrigin,
        refused.to_string(),
    )
    .into_response()
}

/// The response after a panic. The panic hook has already written the message to stderr.
pub(crate) fn panicked(_: Box<dyn Any + Send>) -> Response {
    Problem::broken().into_response()
}
