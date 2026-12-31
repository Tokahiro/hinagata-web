use domain::{ExpenseId, Invalid, Name, PersonId};

use crate::StoreError;

/// Every way a use case can fail.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Invalid(#[from] Invalid),
    #[error("there is no person {}", .0.0)]
    PersonNotFound(PersonId),
    #[error("there is no expense {}", .0.0)]
    ExpenseNotFound(ExpenseId),
    #[error("the name {} is already taken", .0.as_str())]
    NameTaken(Name),
    #[error("the id is already used for something else")]
    Conflict,
    #[error(transparent)]
    Store(#[from] StoreError),
}
