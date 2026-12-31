use axum::Json;
use axum::extract::{FromRequest, FromRequestParts, Path};

use crate::problem::Problem;

// axum's own extractors reject with plain text.

#[derive(FromRequest)]
#[from_request(via(Json), rejection(Problem))]
pub(crate) struct JsonBody<T>(pub(crate) T);

#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(Problem))]
pub(crate) struct PathParam<T>(pub(crate) T);
