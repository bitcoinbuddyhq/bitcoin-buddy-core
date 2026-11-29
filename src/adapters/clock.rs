use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::lot::Time;

pub(crate) fn now() -> Time {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since_1970.expect("the clock is after 1970").as_millis();
    Time(i64::try_from(millis).expect("an i64 holds the milliseconds since 1970"))
}
