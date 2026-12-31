//! The HTTP API, described by `openapi.json` in the root of the repository, and the static files of
//! the front end.

mod balances;
mod expenses;
mod extract;
mod guard;
mod health;
mod household;
mod id;
mod people;
mod problem;

use std::panic::resume_unwind;
use std::path::Path;
use std::sync::Arc;

use application::UseCases;
use axum::extract::DefaultBodyLimit;
use axum::http::header::CONTENT_TYPE;
use axum::middleware::from_fn;
use axum::routing::{any_service, get};
use axum::{Router, handler::HandlerWithoutStateExt};
use domain::Currency;
use tokio::task::spawn_blocking;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::csrf::CsrfLayer;
use tower_http::services::ServeDir;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::{Level, Span};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::problem::Problem;

pub use guard::REQUEST_TIMEOUT;

/// Enough for an expense shared by a thousand people.
const MAX_BODY_BYTES: usize = 64 * 1024;

/// The state that the handlers share.
#[derive(Clone)]
struct Api {
    use_cases: Arc<UseCases>,
    currency: Currency,
}

impl Api {
    /// Runs a use case on a thread where blocking is allowed.
    async fn run<T: Send + 'static>(
        &self,
        call: impl FnOnce(&UseCases) -> Result<T, application::Error> + Send + 'static,
    ) -> Result<T, Problem> {
        let use_cases = Arc::clone(&self.use_cases);
        let span = Span::current();
        // `Problem::from` logs the cause of a store error. It runs in the closure, because nothing
        // awaits the result after the request has timed out.
        let work = move || span.in_scope(|| call(&use_cases).map_err(Problem::from));
        match spawn_blocking(work).await {
            Ok(result) => result,
            // Pass the panic on to CatchPanicLayer.
            Err(stopped) => resume_unwind(stopped.into_panic()),
        }
    }
}

/// All routes. `web_dir` is the folder of the built front end.
pub fn router(use_cases: UseCases, currency: Currency, web_dir: Option<&Path>) -> Router {
    let api = Api {
        use_cases: Arc::new(use_cases),
        currency,
    };
    let document = openapi();
    let routes = Router::from(api_routes()).route(
        "/openapi.json",
        get(move || async { ([(CONTENT_TYPE, "application/json")], document) }),
    );
    let routes = match web_dir {
        Some(folder) => {
            let files = ServeDir::new(folder).fallback(problem::not_found.into_service());
            routes.fallback_service(any_service(files).layer(from_fn(guard::read_only)))
        }
        None => routes.fallback_service(problem::not_found.into_service()),
    };
    // A layer applies to the routes added before it, so /health is not logged. The last layer runs
    // first.
    routes
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .merge(Router::from(health_routes()))
        .method_not_allowed_fallback(problem::method_not_allowed)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(from_fn(guard::time_limit))
        .layer(CsrfLayer::new().with_rejection_response(guard::other_origin))
        .layer(CatchPanicLayer::custom(guard::panicked))
        .layer(from_fn(guard::headers))
        .with_state(api)
}

/// The content of `openapi.json`.
pub fn openapi() -> String {
    let mut document = api_routes().merge(health_routes()).into_openapi();
    // utoipa adds the license from Cargo.toml, but that is the license of the code, not of the API.
    document.info.license = None;
    let text = document
        .to_pretty_json()
        .expect("the document can be serialized");
    text + "\n"
}

#[derive(OpenApi)]
#[openapi(info(
    title = "Shared household expenses",
    description = "Who paid what, and who owes whom. Amounts are whole cents, times are milliseconds since 1970-01-01T00:00:00Z."
))]
struct Document;

fn api_routes() -> OpenApiRouter<Api> {
    OpenApiRouter::with_openapi(Document::openapi())
        .routes(routes!(household::get_household))
        .routes(routes!(people::add_person))
        .routes(routes!(expenses::put_expense, expenses::remove_expense))
}

fn health_routes() -> OpenApiRouter<Api> {
    OpenApiRouter::new().routes(routes!(health::get_health))
}
