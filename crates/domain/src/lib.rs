//! The rules of shared household expenses, without I/O, clock or randomness.
#![deny(clippy::disallowed_methods)]

mod balances;
mod expenses;
mod invalid;
mod money;
mod people;
mod text;
mod uuid;

pub use balances::{Balance, Payment, balances, settlement};
pub use expenses::{Expense, ExpenseId, NewExpense, Timestamp};
pub use invalid::Invalid;
pub use money::{Cents, Currency};
pub use people::{Name, Person, PersonId};
pub use uuid::Uuid;
