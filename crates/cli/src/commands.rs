mod balances;
mod expenses;
mod people;

use application::UseCases;
use domain::{Currency, Person, PersonId, Uuid};
use serde_json::Value;

use crate::args::{Command, PersonCommand};
use crate::failure::Failure;

/// The result of a command, as text and as JSON.
pub(crate) struct Answer {
    /// Complete lines, or empty.
    pub(crate) text: String,
    pub(crate) json: Value,
}

pub(crate) fn run(
    command: &Command,
    use_cases: &UseCases,
    currency: &Currency,
) -> Result<Answer, Failure> {
    match command {
        Command::Person(PersonCommand::Add { name }) => people::add(use_cases, name),
        Command::Person(PersonCommand::List) => people::list(use_cases),
        Command::Add(new) => expenses::add(use_cases, currency, new),
        Command::List => expenses::list(use_cases, currency),
        Command::Remove { id } => expenses::remove(use_cases, *id),
        Command::Balances => balances::list(use_cases, currency),
        Command::Settle => balances::settle(use_cases, currency),
    }
}

fn new_id() -> Uuid {
    Uuid(uuid::Uuid::new_v4().as_u128())
}

fn name_of(people: &[Person], id: PersonId) -> &str {
    people
        .iter()
        .find(|person| person.id == id)
        .map_or("?", |person| person.name.as_str())
}
