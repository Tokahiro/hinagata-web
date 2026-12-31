use std::time::{SystemTime, UNIX_EPOCH};

use application::Clock;
use domain::Timestamp;

pub(crate) struct SystemClock;

impl Clock for SystemClock {
    /// A system clock before 1970 counts as 1970.
    fn now(&self) -> Timestamp {
        let since_1970 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Timestamp(i64::try_from(since_1970.as_millis()).unwrap_or(i64::MAX))
    }
}
