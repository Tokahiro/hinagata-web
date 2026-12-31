use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use domain::{Cents, ExpenseId, Invalid, PersonId};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::Api;
use crate::extract::{JsonBody, PathParam};
use crate::id::Id;
use crate::problem::Problem;

/// An expense without its id, which is in the path.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NewExpense {
    /// Trimmed.
    #[schema(min_length = 1, max_length = 80)]
    what: String,
    #[schema(minimum = 1, maximum = 100_000_000)]
    cents: i64,
    /// The id of a person.
    paid_by: Id,
    /// The ids of the people who share it, without duplicates.
    #[schema(min_items = 1)]
    shared_by: Vec<Id>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Expense {
    id: Id,
    what: String,
    cents: i64,
    /// The id of a person.
    paid_by: Id,
    /// The ids of the people who share it.
    shared_by: Vec<Id>,
    /// Milliseconds since 1970-01-01T00:00:00Z.
    added_at: i64,
}

impl From<&domain::Expense> for Expense {
    fn from(expense: &domain::Expense) -> Self {
        Self {
            id: expense.id().0.into(),
            what: expense.what().to_string(),
            cents: expense.cents().0,
            paid_by: expense.paid_by().0.into(),
            shared_by: expense
                .shared_by()
                .iter()
                .map(|person| person.0.into())
                .collect(),
            added_at: expense.added_at().0,
        }
    }
}

/// Add an expense
///
/// The client chooses the id, so it can safely retry: the same content returns the stored expense.
#[utoipa::path(
    put,
    path = "/api/expenses/{id}",
    params(("id" = Id, Path)),
    request_body = NewExpense,
    responses(
        (status = 200, description = "Stored, now or by an earlier request", body = Expense),
        (status = 409, description = "The id belongs to an expense with other content", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "A value is not valid, or a person does not exist", body = Problem, content_type = "application/problem+json"),
        (status = "default", description = "Any other error", body = Problem, content_type = "application/problem+json"),
    )
)]
pub(crate) async fn put_expense(
    State(api): State<Api>,
    PathParam(id): PathParam<Id>,
    JsonBody(new): JsonBody<NewExpense>,
) -> Result<Json<Expense>, Problem> {
    let new = domain::NewExpense {
        id: ExpenseId(id.parse()?),
        what: new.what,
        cents: Cents(new.cents),
        paid_by: PersonId(new.paid_by.parse()?),
        shared_by: new
            .shared_by
            .iter()
            .map(|id| id.parse().map(PersonId))
            .collect::<Result<_, Invalid>>()?,
    };
    let expense = api.run(|use_cases| use_cases.add_expense(new)).await?;
    Ok(Json(Expense::from(&expense)))
}

/// Remove an expense
#[utoipa::path(
    delete,
    path = "/api/expenses/{id}",
    params(("id" = Id, Path)),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, description = "The expense does not exist", body = Problem, content_type = "application/problem+json"),
        (status = "default", description = "Any other error", body = Problem, content_type = "application/problem+json"),
    )
)]
pub(crate) async fn remove_expense(
    State(api): State<Api>,
    PathParam(id): PathParam<Id>,
) -> Result<StatusCode, Problem> {
    let id = ExpenseId(id.parse()?);
    api.run(move |use_cases| use_cases.remove_expense(id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
