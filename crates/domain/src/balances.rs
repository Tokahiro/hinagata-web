use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::{Cents, Expense, Person, PersonId};

#[cfg(test)]
mod tests;

/// What a person paid minus their shares. Positive when the household owes the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Balance {
    pub person: PersonId,
    pub cents: Cents,
}

/// A payment of the settlement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payment {
    pub from: PersonId,
    pub to: PersonId,
    pub cents: Cents,
}

/// One balance for each of `people`, in their order. The sum is zero when `people` contains
/// everyone in the expenses.
pub fn balances(people: &[Person], expenses: &[Expense]) -> Vec<Balance> {
    let mut sums = BTreeMap::<PersonId, Cents>::new();
    for expense in expenses {
        *sums.entry(expense.paid_by()).or_default() += expense.cents();
        for (person, share) in expense.shares() {
            *sums.entry(person).or_default() -= share;
        }
    }
    people
        .iter()
        .map(|person| Balance {
            person: person.id,
            cents: sums.get(&person.id).copied().unwrap_or_default(),
        })
        .collect()
}

/// Payments that settle all balances.
///
/// The largest debt pays the largest credit first, and ties are broken by id. Each payment settles
/// at least one person and the last one settles two, so there are fewer payments than people.
pub fn settlement(balances: &[Balance]) -> Vec<Payment> {
    let owed = |sign: fn(Cents) -> Cents| {
        let mut open: Vec<Balance> = balances
            .iter()
            .map(|balance| Balance {
                cents: sign(balance.cents),
                ..*balance
            })
            .filter(|balance| balance.cents > Cents(0))
            .collect();
        open.sort_unstable_by_key(|balance| (Reverse(balance.cents), balance.person));
        open
    };
    let mut debtors = owed(|cents| -cents).into_iter();
    let mut creditors = owed(|cents| cents).into_iter();

    let mut payments = Vec::new();
    let mut next = (debtors.next(), creditors.next());
    while let (Some(mut debtor), Some(mut creditor)) = next {
        let cents = debtor.cents.min(creditor.cents);
        payments.push(Payment {
            from: debtor.person,
            to: creditor.person,
            cents,
        });
        debtor.cents -= cents;
        creditor.cents -= cents;
        next = (
            if debtor.cents == Cents(0) {
                debtors.next()
            } else {
                Some(debtor)
            },
            if creditor.cents == Cents(0) {
                creditors.next()
            } else {
                Some(creditor)
            },
        );
    }
    payments
}
