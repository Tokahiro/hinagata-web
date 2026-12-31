use application::UseCases;
use domain::{Currency, Expense, ExpenseId, Name, NewExpense, Person, PersonId};
use serde_json::{Value, json};

use super::{Answer, name_of, new_id};
use crate::amount;
use crate::args;
use crate::failure::Failure;

pub(super) fn add(
    use_cases: &UseCases,
    currency: &Currency,
    new: &args::NewExpense,
) -> Result<Answer, Failure> {
    let people = use_cases.people()?;
    let shared_by = if new.shared_by.is_empty() {
        people.iter().map(|person| person.id).collect()
    } else {
        new.shared_by
            .iter()
            .map(|name| named(&people, name))
            .collect::<Result<_, _>>()?
    };
    let expense = use_cases.add_expense(NewExpense {
        id: new.id.unwrap_or_else(|| ExpenseId(new_id())),
        what: new.what.clone(),
        cents: new.amount,
        paid_by: named(&people, &new.paid_by)?,
        shared_by,
    })?;
    Ok(Answer {
        text: line(&people, currency, &expense),
        json: to_json(&people, &expense),
    })
}

pub(super) fn list(use_cases: &UseCases, currency: &Currency) -> Result<Answer, Failure> {
    let household = use_cases.household()?;
    let (people, expenses) = (&household.people, &household.expenses);
    Ok(Answer {
        text: expenses
            .iter()
            .map(|expense| line(people, currency, expense))
            .collect(),
        json: expenses
            .iter()
            .map(|expense| to_json(people, expense))
            .collect(),
    })
}

pub(super) fn remove(use_cases: &UseCases, id: ExpenseId) -> Result<Answer, Failure> {
    use_cases.remove_expense(id)?;
    let id = id.0.to_string();
    Ok(Answer {
        text: format!("{id}\n"),
        json: json!({ "removed": id }),
    })
}

fn named(people: &[Person], name: &str) -> Result<PersonId, Failure> {
    let key = Name::new(name).map_err(application::Error::from)?.key();
    people
        .iter()
        .find(|person| person.name.key() == key)
        .map(|person| person.id)
        .ok_or_else(|| Failure::no_person_named(name))
}

fn sharers<'a>(people: &'a [Person], expense: &Expense) -> Vec<&'a str> {
    // `people` is sorted by name.
    people
        .iter()
        .filter(|person| expense.shared_by().contains(&person.id))
        .map(|person| person.name.as_str())
        .collect()
}

fn line(people: &[Person], currency: &Currency, expense: &Expense) -> String {
    format!(
        "{}  {}  {}, paid by {} for {}\n",
        expense.id().0,
        amount::show(expense.cents(), currency),
        expense.what(),
        name_of(people, expense.paid_by()),
        sharers(people, expense).join(", "),
    )
}

fn to_json(people: &[Person], expense: &Expense) -> Value {
    json!({
        "id": expense.id().0.to_string(),
        "what": expense.what(),
        "cents": expense.cents().0,
        "paidBy": name_of(people, expense.paid_by()),
        "sharedBy": sharers(people, expense),
        "addedAt": expense.added_at().0,
    })
}
