use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use domain::PersonId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::Api;
use crate::extract::JsonBody;
use crate::id::Id;
use crate::problem::Problem;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewPerson {
    /// Chosen by the client, so that it can safely retry the request.
    id: Id,
    /// Trimmed, and unique without regard to case.
    #[schema(min_length = 1, max_length = 40)]
    name: String,
}

#[derive(Serialize, ToSchema)]
pub(crate) struct Person {
    id: Id,
    name: String,
}

impl From<&domain::Person> for Person {
    fn from(person: &domain::Person) -> Self {
        Self {
            id: person.id.0.into(),
            name: person.name.as_str().to_string(),
        }
    }
}

/// Add a person
///
/// The client can safely retry: the same id and name return the stored person.
#[utoipa::path(
    post,
    path = "/api/people",
    request_body = NewPerson,
    responses(
        (status = 201, description = "Stored, now or by an earlier request", body = Person),
        (status = 409, description = "The name is taken, or the id belongs to another person", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "The name or the id is not valid", body = Problem, content_type = "application/problem+json"),
        (status = "default", description = "Any other error", body = Problem, content_type = "application/problem+json"),
    )
)]
pub(crate) async fn add_person(
    State(api): State<Api>,
    JsonBody(new): JsonBody<NewPerson>,
) -> Result<(StatusCode, Json<Person>), Problem> {
    let id = PersonId(new.id.parse()?);
    let person = api
        .run(move |use_cases| use_cases.add_person(id, &new.name))
        .await?;
    Ok((StatusCode::CREATED, Json(Person::from(&person))))
}
