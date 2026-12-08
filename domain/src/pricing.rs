//! The premium, the price of a named fiat amount, and when BB fetches spot.

use crate::BasePremium;
use crate::lot::{Lot, LotId, LotState, Time};
use crate::money::{Fiat, FiatPerBitcoin, Percent, Sats, SignedPercent};
use crate::p1::{DEFAULT_MINIMUM_BUY, OutsideBuyBounds, outside_buy_bounds};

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

/// A named fiat amount at the premium and the price a sale of it would open with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Priced {
    pub fiat: Fiat,
    pub premium: Percent,
    /// Exact, not rounded to a whole fiat.
    pub price: FiatPerBitcoin,
}

impl Priced {
    /// The sats a sale of this fiat would take at this price, rounded down.
    #[must_use]
    pub fn sats(self) -> Sats {
        self.fiat.sats_at(self.price)
    }
}

/// Why a named fiat amount opens no sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSale {
    NoSpot,
    BelowDefaultMinimumBuy(Fiat),
    AboveMaximumBuy(Fiat),
    BelowBasePrice,
    /// No lot is open, and at most one is offered.
    LotNotOpen,
    /// No lot is open, and at least two are offered.
    OnlyOfferedLots,
    /// A lot is open at this price, and the amount fits on none.
    DoesNotFit,
}

impl From<OutsideBuyBounds> for NoSale {
    fn from(why: OutsideBuyBounds) -> Self {
        match why {
            OutsideBuyBounds::BelowDefaultMinimumBuy(least) => Self::BelowDefaultMinimumBuy(least),
            OutsideBuyBounds::AboveMaximumBuy(most) => Self::AboveMaximumBuy(most),
        }
    }
}

/// A sale a named fiat amount opens: its price, and the lot it opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub priced: Priced,
    pub lot: LotId,
}

/// The sale `fiat` opens for a P1 with `base_premium` at `spot`, on the oldest of `lots` it fits.
///
/// # Errors
///
/// [`NoSale::NoSpot`] without a spot, else the buy bound `fiat` breaks, else
/// [`NoSale::BelowBasePrice`] when the price is below the base price of every open lot, else
/// [`NoSale::LotNotOpen`] or [`NoSale::OnlyOfferedLots`] when no lot is open, else
/// [`NoSale::DoesNotFit`].
pub fn opening(
    base_premium: BasePremium,
    fiat: Fiat,
    spot: Option<FiatPerBitcoin>,
    lots: &[(LotId, Lot)],
) -> Result<Opening, NoSale> {
    let priced = price_sale(base_premium, fiat, spot, lots.iter().map(|(_, lot)| lot))?;
    let is = |state| move |(_, lot): &&(LotId, Lot)| lot.state() == state;
    let mut open = lots.iter().filter(is(LotState::Open)).peekable();
    if open.peek().is_none() {
        let offered = lots.iter().filter(is(LotState::Offered)).count();
        return Err(match offered {
            0 | 1 => NoSale::LotNotOpen,
            _ => NoSale::OnlyOfferedLots,
        });
    }
    let oldest = open.find(|(_, lot)| fits(priced, lot));
    let opening = oldest.map(|(lot, _)| Opening { priced, lot: *lot });
    opening.ok_or(NoSale::DoesNotFit)
}

fn fits(priced: Priced, lot: &Lot) -> bool {
    !priced.price.is_below(lot.recorded().base_price)
        && priced.fiat.buys_at_most(priced.price, lot.saleable_sats())
        && lot.takes_p1_sale(priced.fiat, priced.sats())
}

/// Prices `fiat` for a P1 with `base_premium` at `spot`, against `lots`.
///
/// # Errors
///
/// [`NoSale::NoSpot`] without a spot, else the buy bound `fiat` breaks, else
/// [`NoSale::BelowBasePrice`] when at least one lot is open and the price is below the base price
/// of every open lot.
fn price_sale<'l>(
    base_premium: BasePremium,
    fiat: Fiat,
    spot: Option<FiatPerBitcoin>,
    lots: impl IntoIterator<Item = &'l Lot>,
) -> Result<Priced, NoSale> {
    let spot = spot.ok_or(NoSale::NoSpot)?;
    if let Some(why) = outside_buy_bounds(fiat) {
        return Err(why.into());
    }
    let trailing_buy_volume = fiat;
    let premium = premium(base_premium, trailing_buy_volume);
    let price = spot.marked_up(premium);
    let mut base_prices = lots
        .into_iter()
        .filter(|lot| lot.state() == LotState::Open)
        .map(|lot| lot.recorded().base_price)
        .peekable();
    if base_prices.peek().is_some() && base_prices.all(|base_price| price.is_below(base_price)) {
        return Err(NoSale::BelowBasePrice);
    }
    Ok(Priced {
        fiat,
        premium,
        price,
    })
}

/// Prices the default minimum buy, which has the highest price a P1 can get, for a P1 with
/// `base_premium` at `spot`, against `lots`.
///
/// # Errors
///
/// [`NoSale::NoSpot`] or [`NoSale::BelowBasePrice`], as [`price_sale`] gives them. The default
/// minimum buy breaks no buy bound.
pub fn price_default_minimum_buy<'l>(
    base_premium: BasePremium,
    spot: Option<FiatPerBitcoin>,
    lots: impl IntoIterator<Item = &'l Lot>,
) -> Result<Priced, NoSale> {
    price_sale(base_premium, DEFAULT_MINIMUM_BUY.into(), spot, lots)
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
