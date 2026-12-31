use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::support::{DINNER, Server, request};

fn dinner(paid_by: &str, shared_by: &[&str]) -> Value {
    json!({ "what": "Dinner", "cents": 1001, "paidBy": paid_by, "sharedBy": shared_by })
}

#[tokio::test]
async fn people_expenses_and_the_settlement() {
    let server = Server::new();
    let ben = server.person(" Ben ").await;
    let anna = server.person("Anna").await;
    let added = server
        .call_with("PUT", DINNER, &dinner(&anna, &[&anna, &ben]))
        .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text);

    let mut sharers = [anna.clone(), ben.clone()];
    sharers.sort();
    let expense = json!({
        "id": DINNER.rsplit('/').next(),
        "what": "Dinner",
        "cents": 1001,
        "paidBy": anna,
        "sharedBy": sharers,
        "addedAt": 1,
    });
    assert_eq!(added.json(), expense);

    // The remaining cent goes to the sharer with the lowest id.
    let owed = if sharers[0] == ben { 501 } else { 500 };
    let household = server.call("GET", "/api/household").await;
    assert_eq!(household.status, StatusCode::OK);
    assert_eq!(
        household.json(),
        json!({
            "currency": "CHF",
            "people": [{ "id": anna, "name": "Anna" }, { "id": ben, "name": "Ben" }],
            "expenses": [expense],
            "balances": [{ "person": anna, "cents": owed }, { "person": ben, "cents": -owed }],
            "settlement": [{ "from": ben, "to": anna, "cents": owed }],
        })
    );

    let removed = server.call("DELETE", DINNER).await;
    assert_eq!(
        (removed.status, removed.text.as_str()),
        (StatusCode::NO_CONTENT, "")
    );
    let again = server.call("DELETE", DINNER).await;
    assert_eq!(again.problem(), (404, "expenseNotFound".to_string()));
}

#[tokio::test]
async fn domain_errors_have_a_status_and_a_code() {
    let server = Server::new();
    let anna = server.person("Anna").await;
    let nobody = "0190b6a0-0000-7000-8000-00000000000f";

    for (id, name, status, code) in [
        (nobody, "ANNA", 409, "nameTaken"),
        (&anna, "Ben", 409, "conflict"),
        (nobody, " ", 422, "invalid"),
        ("1", "Ben", 422, "invalid"),
    ] {
        let person = json!({ "id": id, "name": name });
        let refused = server.call_with("POST", "/api/people", &person).await;
        assert_eq!(refused.problem(), (status, code.to_string()), "{person}");
    }
    let unknown = server
        .call_with("PUT", DINNER, &dinner(nobody, &[&anna]))
        .await;
    assert_eq!(unknown.problem(), (422, "personNotFound".to_string()));

    for (method, path) in [
        ("PUT", "/api/expenses/1"),
        ("DELETE", "/api/expenses/1"),
        ("PUT", DINNER),
    ] {
        let refused = server.call_with(method, path, &dinner("1", &[&anna])).await;
        assert_eq!(refused.problem(), (422, "invalid".to_string()), "{path}");
    }
}

/// axum has its own responses for these, which are not problem details.
#[tokio::test]
async fn framework_errors_are_problem_details_too() {
    let server = Server::new();
    let anna = server.person("Anna").await;
    let mut half_a_cent = dinner(&anna, &[&anna]);
    half_a_cent["cents"] = json!(10.5);
    let mut unknown_field = dinner(&anna, &[&anna]);
    unknown_field["note"] = json!("late");
    for body in [half_a_cent, unknown_field, json!({}), json!([])] {
        let refused = server.call_with("PUT", DINNER, &body).await;
        assert_eq!(refused.problem(), (422, "invalid".to_string()), "{body}");
    }

    let too_large = format!(r#"{{"name":"{}"}}"#, "a".repeat(64 * 1024));
    for (content_type, text, status) in [
        ("application/json", r#"{"name":"#, 400),
        ("text/plain", r#"{"name":"Ben"}"#, 415),
        ("application/json", &too_large, 413),
    ] {
        let request = request("POST", "/api/people").header("content-type", content_type);
        let refused = server.send(request.body(text.to_string().into()).unwrap());
        assert_eq!(refused.await.problem(), (status, "invalid".to_string()));
    }

    for (method, path, problem) in [
        ("DELETE", "/api/expenses/%ff", (400, "invalid")),
        ("GET", "/api/expenses", (404, "notFound")),
        ("POST", "/api/household", (405, "methodNotAllowed")),
        ("POST", "/health", (405, "methodNotAllowed")),
    ] {
        let refused = server.call(method, path).await;
        let (status, code) = refused.problem();
        assert_eq!((status, &*code), problem, "{method} {path}");
        if status == 405 {
            assert_eq!(refused.header("allow"), "GET,HEAD", "{method} {path}");
        }
    }
}
