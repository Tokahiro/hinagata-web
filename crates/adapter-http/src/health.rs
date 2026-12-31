use application::UseCases;
use axum::extract::State;
use axum::http::StatusCode;

use crate::Api;
use crate::problem::{Code, Problem};

/// Health check of the server and its store
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Healthy", body = String, content_type = "text/plain"),
        (status = 503, description = "The store does not work", body = Problem, content_type = "application/problem+json"),
    )
)]
pub(crate) async fn get_health(State(api): State<Api>) -> Result<&'static str, Problem> {
    match api.run(UseCases::people).await {
        Ok(_) => Ok("ok"),
        Err(_) => Err(Problem::new(
            StatusCode::SERVICE_UNAVAILABLE,
            Code::Broken,
            "the store is not available, see the log of the server",
        )),
    }
}
