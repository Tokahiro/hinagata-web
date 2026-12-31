use std::fmt;

use crate::{Expense, Name, PersonId};

/// Why a value is not valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    Id,
    Currency,
    NameLength,
    NameCharacter,
    WhatLength,
    WhatCharacter,
    Amount,
    NobodyShares,
    SharesTwice(PersonId),
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id => {
                f.write_str("an id must be a UUID, such as 0190b6a0-0000-7000-8000-000000000001")
            }
            Self::Currency => f.write_str("a currency must be three capital letters, such as EUR"),
            Self::NameLength => write!(
                f,
                "a name must have 1 to {} characters",
                Name::MAX_CHARACTERS
            ),
            Self::NameCharacter => f.write_str("a name must not contain control characters"),
            Self::WhatLength => write!(
                f,
                "the text of an expense must have 1 to {} characters",
                Expense::MAX_CHARACTERS
            ),
            Self::WhatCharacter => {
                f.write_str("the text of an expense must not contain control characters")
            }
            Self::Amount => write!(
                f,
                "an amount must be 0.01 to {}.{:02}",
                Expense::MAX_CENTS / 100,
                Expense::MAX_CENTS % 100
            ),
            Self::NobodyShares => f.write_str("at least one person must share an expense"),
            Self::SharesTwice(person) => write!(f, "person {} shares the expense twice", person.0),
        }
    }
}

impl std::error::Error for Invalid {}
