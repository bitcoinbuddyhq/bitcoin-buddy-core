use std::time::Duration;

use tokio::sync::watch;

use crate::domain::lot::Time;
use crate::ports::Clock;

/// A clock that moves only when a test moves it. A clone shares the one time.
#[derive(Clone, Debug)]
pub struct FakeClock(watch::Sender<Time>);

impl FakeClock {
    #[must_use]
    pub fn new(time: Time) -> Self {
        Self(watch::Sender::new(time))
    }

    /// Move the clock forward by `by`.
    ///
    /// # Panics
    ///
    /// Panics when `by` is more milliseconds than an `i64` holds.
    pub fn advance(&self, by: Duration) {
        let millis = i64::try_from(by.as_millis()).expect("a test moves the clock by an i64");
        self.0.send_modify(|time| time.0 += millis);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Time {
        *self.0.borrow()
    }

    fn at(&self, time: Time) -> impl Future<Output = ()> + Send {
        let mut now = self.0.subscribe();
        async move {
            let _ = now.wait_for(|now| *now >= time).await;
        }
    }
}
