use application::UseCases;
use domain::Currency;
use serde_json::json;

use super::{Answer, name_of};
use crate::amount;
use crate::failure::Failure;

pub(super) fn list(use_cases: &UseCases, currency: &Currency) -> Result<Answer, Failure> {
    let household = use_cases.household()?;
    let rows = household
        .balances
        .iter()
        .map(|balance| (name_of(&household.people, balance.person), balance.cents));
    Ok(Answer {
        text: rows
            .clone()
            .map(|(name, cents)| format!("{name}  {}\n", amount::show(cents, currency)))
            .collect(),
        json: rows
            .map(|(name, cents)| json!({ "person": name, "cents": cents.0 }))
            .collect(),
    })
}

pub(super) fn settle(use_cases: &UseCases, currency: &Currency) -> Result<Answer, Failure> {
    let household = use_cases.household()?;
    let rows = household.settlement.iter().map(|payment| {
        let name = |id| name_of(&household.people, id);
        (name(payment.from), name(payment.to), payment.cents)
    });
    Ok(Answer {
        text: rows
            .clone()
            .map(|(from, to, cents)| {
                format!("{from} pays {to} {}\n", amount::show(cents, currency))
            })
            .collect(),
        json: rows
            .map(|(from, to, cents)| json!({ "from": from, "to": to, "cents": cents.0 }))
            .collect(),
    })
}
