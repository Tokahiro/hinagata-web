//! The use cases, one module per feature, and the ports they use.
#![deny(clippy::disallowed_methods)]

mod error;
mod expenses;
mod household;
mod people;
mod ports;

pub use error::Error;
pub use household::Household;
pub use ports::{Clock, HouseholdStore, PersonAdded, Records, StoreError};

/// All use cases, as methods.
pub struct UseCases {
    store: Box<dyn HouseholdStore>,
    clock: Box<dyn Clock>,
}

impl UseCases {
    pub fn new(store: impl HouseholdStore + 'static, clock: impl Clock + 'static) -> Self {
        Self {
            store: Box::new(store),
            clock: Box::new(clock),
        }
    }
}
