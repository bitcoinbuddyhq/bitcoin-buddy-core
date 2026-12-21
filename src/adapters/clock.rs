use std::env;
use std::ffi::OsStr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use tokio::time::sleep;

use crate::domain::lot::Time;
use crate::ports::{Clock, OffsetFromUtc};

/// A sleep does not count the time the phone is suspended, so the clock port sleeps at most this
/// long before the bot reads the clock again.
const LONGEST_SLEEP: Duration = Duration::from_secs(60);

pub(crate) fn now() -> Time {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since_1970.expect("the clock is after 1970").as_millis();
    Time(i64::try_from(millis).expect("an i64 holds the milliseconds since 1970"))
}

/// The clock port on the phone's clock, in the phone's time zone.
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

    /// The time zone the phone names now, or UTC when jiff finds none. jiff caches the zone it
    /// reads for 5 minutes unless it is given `TZ`.
    fn offset_from_utc(&self, at: Time) -> OffsetFromUtc {
        let at = Timestamp::from_millisecond(at.0).expect("a time BB records is in jiff's range");
        let tz = env::var_os("TZ");
        let zone = TimeZone::try_system_with_tz_env(tz.as_deref().map(OsStr::as_encoded_bytes));
        let zone = zone.unwrap_or(TimeZone::UTC);
        OffsetFromUtc::from_seconds(zone.to_offset(at).seconds())
    }
}
