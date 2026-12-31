//! Errors as problem details (RFC 9457).

use application::Error;
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use domain::Invalid;
use serde::Serialize;
use utoipa::ToSchema;

/// Problem details (RFC 9457). Without a `type`, `title` is the name of the HTTP status.
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct Problem {
    title: &'static str,
    #[schema(minimum = 400, maximum = 599)]
    status: u16,
    /// A message for people.
    detail: String,
    /// For programs.
    code: Code,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Code {
    Invalid,
    PersonNotFound,
    ExpenseNotFound,
    NameTaken,
    /// The id is already used for something else.
    Conflict,
    NotFound,
    MethodNotAllowed,
    /// A cross-origin request.
    OtherOrigin,
    TooSlow,
    /// An internal error. The log has the cause.
    Broken,
}

impl Problem {
    pub(crate) fn new(status: StatusCode, code: Code, detail: impl Into<String>) -> Self {
        Self {
            title: status.canonical_reason().unwrap_or_default(),
            status: status.as_u16(),
            detail: detail.into(),
            code,
        }
    }

    pub(crate) fn broken() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            Code::Broken,
            "internal error, see the log of the server",
        )
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).expect("`new` sets a valid status");
        let content_type = [(CONTENT_TYPE, "application/problem+json")];
        (status, content_type, Json(self)).into_response()
    }
}

impl From<Error> for Problem {
    fn from(error: Error) -> Self {
        let (status, code) = match &error {
            Error::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, Code::Invalid),
            // Not 404: the URL exists, but the body refers to an unknown person.
            Error::PersonNotFound(_) => (StatusCode::UNPROCESSABLE_ENTITY, Code::PersonNotFound),
            Error::ExpenseNotFound(_) => (StatusCode::NOT_FOUND, Code::ExpenseNotFound),
            Error::NameTaken(_) => (StatusCode::CONFLICT, Code::NameTaken),
            Error::Conflict => (StatusCode::CONFLICT, Code::Conflict),
            Error::Store(cause) => {
                tracing::error!("{cause}");
                return Self::broken();
            }
        };
        Self::new(status, code, error.to_string())
    }
}

impl From<Invalid> for Problem {
    fn from(invalid: Invalid) -> Self {
        Error::from(invalid).into()
    }
}

impl From<JsonRejection> for Problem {
    fn from(refused: JsonRejection) -> Self {
        Self::new(refused.status(), Code::Invalid, refused.body_text())
    }
}

impl From<PathRejection> for Problem {
    fn from(refused: PathRejection) -> Self {
        Self::new(refused.status(), Code::Invalid, refused.body_text())
    }
}

pub(crate) async fn not_found() -> Problem {
    Problem::new(
        StatusCode::NOT_FOUND,
        Code::NotFound,
        "this URL does not exist",
    )
}

pub(crate) async fn method_not_allowed() -> Problem {
    Problem::new(
        StatusCode::METHOD_NOT_ALLOWED,
        Code::MethodNotAllowed,
        "this URL does not support the method",
    )
}
