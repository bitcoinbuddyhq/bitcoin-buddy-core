use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::time::sleep;

use crate::domain::lot::Time;
use crate::ports::Clock;

/// A sleep does not count the time the phone is suspended, so the clock port sleeps at most this
/// long before the bot reads the clock again.
const LONGEST_SLEEP: Duration = Duration::from_secs(60);

pub(crate) fn now() -> Time {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since_1970.expect("the clock is after 1970").as_millis();
    Time(i64::try_from(millis).expect("an i64 holds the milliseconds since 1970"))
}

/// The clock port on the phone's clock.
#[derive(Clone, Copy, Debug)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Time {
        now()
    }

    fn at(&self, time: Time) -> impl Future<Output = ()> + Send {
        let wait = u64::try_from(time.0 - now().0).unwrap_or(0);
        sleep(Duration::from_millis(wait).min(LONGEST_SLEEP))
    }
}
