//! The premium, and when BB fetches spot.

use crate::BasePremium;
use crate::lot::Time;
use crate::money::{Fiat, FiatPerBitcoin, Percent, SignedPercent};

const MINIMUM_PREMIUM: Percent = Percent::whole(1);
/// A kept spot this old is fetched again.
const FETCH_AT_MILLIS: i64 = 5 * 60 * 1000;
/// When a fetch gives no spot, a kept spot up to this old stands in.
const KEEP_FOR_MILLIS: i64 = 65 * 60 * 1000;

/// The last spot BB fetched, and when it fetched it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptSpot {
    pub spot: FiatPerBitcoin,
    pub fetched: Time,
}

/// What BB does when a screen needs spot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpotNeed {
    /// The kept spot is under 5 minutes old. BB uses it and fetches none.
    Kept(FiatPerBitcoin),
    /// BB fetches spot, and keeps what the fetch gives. When it gives none, the screen uses
    /// `or_kept`.
    Fetch { or_kept: Option<FiatPerBitcoin> },
}

/// What BB does at `now` when a screen needs spot.
#[must_use]
pub fn spot_need(kept: Option<KeptSpot>, now: Time) -> SpotNeed {
    let age = |kept: &KeptSpot| now.0.saturating_sub(kept.fetched.0);
    match kept {
        Some(kept) if age(&kept) < FETCH_AT_MILLIS => SpotNeed::Kept(kept.spot),
        _ => SpotNeed::Fetch {
            or_kept: kept
                .filter(|kept| age(kept) <= KEEP_FOR_MILLIS)
                .map(|kept| kept.spot),
        },
    }
}

/// That P1's base premium plus the volume adjustment for `trailing_buy_volume`, and at least 1%.
#[must_use]
pub fn premium(base_premium: BasePremium, trailing_buy_volume: Fiat) -> Percent {
    let adjusted = base_premium
        .get()
        .saturating_add_signed(volume_adjustment(trailing_buy_volume));
    adjusted.max(MINIMUM_PREMIUM)
}

fn volume_adjustment(trailing_buy_volume: Fiat) -> SignedPercent {
    SignedPercent::hundredths(match trailing_buy_volume.get() {
        ..5_000 => 300,
        5_000..10_000 => 100,
        10_000..25_000 => 0,
        25_000..=50_000 => -25,
        50_001.. => -50,
    })
}
