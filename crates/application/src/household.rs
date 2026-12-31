use domain::{Balance, Expense, Payment, Person};

use crate::{Error, Records, UseCases};

/// The household with its balances and settlement, read as one snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Household {
    /// Sorted by name.
    pub people: Vec<Person>,
    /// Newest first.
    pub expenses: Vec<Expense>,
    /// One for each person, in the order of `people`.
    pub balances: Vec<Balance>,
    pub settlement: Vec<Payment>,
}

impl UseCases {
    pub fn household(&self) -> Result<Household, Error> {
        let Records { people, expenses } = self.store.records()?;
        let balances = domain::balances(&people, &expenses);
        let settlement = domain::settlement(&balances);
        Ok(Household {
            people,
            expenses,
            balances,
            settlement,
        })
    }
}
