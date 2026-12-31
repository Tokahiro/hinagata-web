use serde::Serialize;
use utoipa::ToSchema;

use crate::id::Id;

/// What a person paid minus their shares.
#[derive(Serialize, ToSchema)]
pub(crate) struct Balance {
    /// The id of the person.
    person: Id,
    /// Positive when the household owes the person.
    cents: i64,
}

#[derive(Serialize, ToSchema)]
pub(crate) struct Payment {
    /// The id of the person who pays.
    from: Id,
    /// The id of the person who receives it.
    to: Id,
    cents: i64,
}

impl From<&domain::Balance> for Balance {
    fn from(balance: &domain::Balance) -> Self {
        Self {
            person: balance.person.0.into(),
            cents: balance.cents.0,
        }
    }
}

impl From<&domain::Payment> for Payment {
    fn from(payment: &domain::Payment) -> Self {
        Self {
            from: payment.from.0.into(),
            to: payment.to.0.into(),
            cents: payment.cents.0,
        }
    }
}
