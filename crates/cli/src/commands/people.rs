use application::UseCases;
use domain::{Person, PersonId};
use serde_json::{Value, json};

use super::{Answer, new_id};
use crate::failure::Failure;

pub(super) fn add(use_cases: &UseCases, name: &str) -> Result<Answer, Failure> {
    let person = use_cases.add_person(PersonId(new_id()), name)?;
    Ok(Answer {
        text: line(&person),
        json: to_json(&person),
    })
}

pub(super) fn list(use_cases: &UseCases) -> Result<Answer, Failure> {
    let people = use_cases.people()?;
    Ok(Answer {
        text: people.iter().map(line).collect(),
        json: people.iter().map(to_json).collect(),
    })
}

fn line(person: &Person) -> String {
    format!("{}\n", person.name.as_str())
}

fn to_json(person: &Person) -> Value {
    json!({ "id": person.id.0.to_string(), "name": person.name.as_str() })
}
