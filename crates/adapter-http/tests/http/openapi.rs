use domain::{Expense, Name};
use serde_json::{Value, json};

use crate::support::Server;

const COMMITTED: &str = include_str!("../../../../openapi.json");

#[tokio::test]
async fn the_committed_openapi_json_is_current() {
    let answer = Server::new().call("GET", "/openapi.json").await;
    assert_eq!(answer.header("content-type"), "application/json");
    assert!(
        answer.text == COMMITTED,
        "openapi.json differs from the code: run `cargo xtask openapi` and commit the file"
    );
}

/// The schema attributes accept only literals, so they repeat the constants of the domain.
#[test]
fn the_documented_limits_are_those_of_the_domain() {
    let document: Value = serde_json::from_str(COMMITTED).unwrap();
    let limit = |schema: &str, property: &str, limit: &str| {
        document["components"]["schemas"][schema]["properties"][property][limit].clone()
    };
    assert_eq!(
        limit("NewPerson", "name", "maxLength"),
        json!(Name::MAX_CHARACTERS)
    );
    assert_eq!(
        limit("NewExpense", "what", "maxLength"),
        json!(Expense::MAX_CHARACTERS)
    );
    assert_eq!(
        limit("NewExpense", "cents", "maximum"),
        json!(Expense::MAX_CENTS)
    );
}
