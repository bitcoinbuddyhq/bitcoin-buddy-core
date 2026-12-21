use std::time::Duration;

use tokio::sync::watch;

use crate::domain::lot::Time;
use crate::ports::{Clock, OffsetFromUtc};

/// India Standard Time, the offset of each other spec's times.
const FIVE_HOURS_30_MINUTES_AHEAD: OffsetFromUtc = OffsetFromUtc::from_seconds((5 * 60 + 30) * 60);

/// A clock that moves only when a test moves it. A clone shares the one time. The phone's offset
/// from UTC is 5 hours 30 minutes ahead unless a test sets another.
#[derive(Clone, Debug)]
pub struct FakeClock {
    time: watch::Sender<Time>,
    offset_from_utc: OffsetFromUtc,
}

impl FakeClock {
    #[must_use]
    pub fn new(time: Time) -> Self {
        Self {
            time: watch::Sender::new(time),
            offset_from_utc: FIVE_HOURS_30_MINUTES_AHEAD,
        }
    }

    /// This clock with the phone at `offset_from_utc`, at every time.
    #[must_use]
    pub fn with_offset_from_utc(self, offset_from_utc: OffsetFromUtc) -> Self {
        Self {
            offset_from_utc,
            ..self
        }
    }

    /// Move the clock forward by `by`.
    ///
    /// # Panics
    ///
    /// Panics when `by` is more milliseconds than an `i64` holds.
    pub fn advance(&self, by: Duration) {
        let millis = i64::try_from(by.as_millis()).expect("a test moves the clock by an i64");
        self.time.send_modify(|time| time.0 += millis);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Time {
        *self.time.borrow()
    }

    fn at(&self, time: Time) -> impl Future<Output = ()> + Send {
        let mut now = self.time.subscribe();
        async move {
            let _ = now.wait_for(|now| *now >= time).await;
        }
    }

    fn offset_from_utc(&self, _: Time) -> OffsetFromUtc {
        self.offset_from_utc
    }
}
