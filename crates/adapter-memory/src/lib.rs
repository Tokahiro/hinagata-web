//! In-memory implementations of the ports, for tests only.

mod clock;
pub mod contract;
mod store;

pub use clock::SteppingClock;
pub use store::MemoryStore;
