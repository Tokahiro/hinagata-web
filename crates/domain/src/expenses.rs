use crate::{Cents, Invalid, PersonId, Uuid, text};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExpenseId(pub Uuid);

/// Milliseconds since 1970-01-01T00:00:00Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp(pub i64);

/// An expense that is not validated yet.
#[derive(Clone, Debug)]
pub struct NewExpense {
    pub id: ExpenseId,
    pub what: String,
    pub cents: Cents,
    pub paid_by: PersonId,
    pub shared_by: Vec<PersonId>,
}

/// A valid expense.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expense {
    id: ExpenseId,
    what: String,
    cents: Cents,
    paid_by: PersonId,
    shared_by: Vec<PersonId>,
    added_at: Timestamp,
}

impl Expense {
    pub const MAX_CHARACTERS: usize = 80;
    pub const MAX_CENTS: i64 = 100_000_000;

    pub fn new(new: NewExpense, added_at: Timestamp) -> Result<Self, Invalid> {
        let what = text::checked(
            &new.what,
            Self::MAX_CHARACTERS,
            Invalid::WhatLength,
            Invalid::WhatCharacter,
        )?;
        if !(1..=Self::MAX_CENTS).contains(&new.cents.0) {
            return Err(Invalid::Amount);
        }
        let mut shared_by = new.shared_by;
        shared_by.sort_unstable();
        if shared_by.is_empty() {
            return Err(Invalid::NobodyShares);
        }
        if let Some(pair) = shared_by.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(Invalid::SharesTwice(pair[0]));
        }
        Ok(Self {
            id: new.id,
            what,
            cents: new.cents,
            paid_by: new.paid_by,
            shared_by,
            added_at,
        })
    }

    pub fn id(&self) -> ExpenseId {
        self.id
    }

    pub fn what(&self) -> &str {
        &self.what
    }

    pub fn cents(&self) -> Cents {
        self.cents
    }

    pub fn paid_by(&self) -> PersonId {
        self.paid_by
    }

    /// Sorted by id.
    pub fn shared_by(&self) -> &[PersonId] {
        &self.shared_by
    }

    pub fn added_at(&self) -> Timestamp {
        self.added_at
    }

    /// Compares everything but the time.
    pub fn same_content(&self, other: &Self) -> bool {
        Self {
            added_at: other.added_at,
            ..self.clone()
        } == *other
    }

    /// The share of each person, in the order of [`Self::shared_by`].
    pub fn shares(&self) -> impl Iterator<Item = (PersonId, Cents)> {
        self.shared_by
            .iter()
            .copied()
            .zip(split(self.cents, self.shared_by.len()))
    }
}

/// Splits `amount` into `parts` shares. The first shares get the remaining cents, one each.
///
/// The people of an expense are sorted by id, so the result does not depend on the order in which
/// they were entered.
fn split(amount: Cents, parts: usize) -> impl Iterator<Item = Cents> {
    let count = i64::try_from(parts).expect("a list is never longer than i64::MAX");
    (0..count).map(move |at| Cents(amount.0 / count + i64::from(at < amount.0 % count)))
}
