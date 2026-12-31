use application::UseCases;
use axum::Json;
use axum::extract::State;
use serde::Serialize;
use utoipa::ToSchema;

use crate::Api;
use crate::balances::{Balance, Payment};
use crate::expenses::Expense;
use crate::people::Person;
use crate::problem::Problem;

/// The household with its balances and settlement, read as one snapshot.
#[derive(Serialize, ToSchema)]
pub(crate) struct Household {
    /// Such as EUR.
    currency: String,
    /// Sorted by name.
    people: Vec<Person>,
    /// Newest first.
    expenses: Vec<Expense>,
    /// One for each person, in the order of `people`. The sum is zero.
    balances: Vec<Balance>,
    /// Payments that settle all balances.
    settlement: Vec<Payment>,
}

impl Household {
    fn new(household: &application::Household, currency: String) -> Self {
        Self {
            currency,
            people: household.people.iter().map(Person::from).collect(),
            expenses: household.expenses.iter().map(Expense::from).collect(),
            balances: household.balances.iter().map(Balance::from).collect(),
            settlement: household.settlement.iter().map(Payment::from).collect(),
        }
    }
}

/// Get the household with its balances and settlement
#[utoipa::path(
    get,
    path = "/api/household",
    responses(
        (status = 200, description = "The household", body = Household),
        (status = "default", description = "Any other error", body = Problem, content_type = "application/problem+json"),
    )
)]
pub(crate) async fn get_household(State(api): State<Api>) -> Result<Json<Household>, Problem> {
    let household = api.run(UseCases::household).await?;
    Ok(Json(Household::new(
        &household,
        api.currency.code().to_string(),
    )))
}
