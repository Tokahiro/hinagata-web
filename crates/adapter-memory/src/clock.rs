use std::sync::atomic::{AtomicI64, Ordering};

use application::Clock;
use domain::Timestamp;

/// Returns 1, 2, 3 and so on.
#[derive(Debug, Default)]
pub struct SteppingClock(AtomicI64);

impl Clock for SteppingClock {
    fn now(&self) -> Timestamp {
        Timestamp(self.0.fetch_add(1, Ordering::Relaxed) + 1)
    }
}
