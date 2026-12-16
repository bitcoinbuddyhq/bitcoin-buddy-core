//! The premium, the price of a named fiat amount, and when BB fetches spot.

use crate::lot::{Lot, LotId, LotState, Time};
use crate::minimum_buy::DefaultMinimumBuy;
use crate::money::{Fiat, FiatPerBitcoin, Percent, Sats, SignedPercent};
use crate::p1::{MAXIMUM_BUY, OutsideBuyBounds, outside_buy_bounds};
use crate::{BasePremium, P1};

pub const LOWEST_PRICE: FiatPerBitcoin = FiatPerBitcoin::whole(100_000);
pub const HIGHEST_PRICE: FiatPerBitcoin = FiatPerBitcoin::whole(100_000_000);
const MINIMUM_PREMIUM: Percent = Percent::whole(1);
/// A kept spot this old is fetched again.
const FETCH_AT_MILLIS: i64 = 5 * 60 * 1000;
/// When a fetch gives no spot, a kept spot up to this old stands in.
const KEEP_FOR_MILLIS: i64 = 65 * 60 * 1000;

/// Whether BB takes `price` at Record a lot and from an exchange.
#[must_use]
pub fn is_in_price_range(price: FiatPerBitcoin) -> bool {
    !price.is_below(LOWEST_PRICE) && !HIGHEST_PRICE.is_below(price)
}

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
    /// The named amount fits on no open lot, and it is above the maximum available.
    OversizedRequest {
        maximum_available: Fiat,
    },
    BelowBasePrice,
    /// No lot is open, and at most one is offered.
    LotNotOpen,
    /// No lot is open, and at least two are offered.
    OnlyOfferedLots,
    /// A lot is open at this price, the amount fits on none, and there is no maximum available.
    DoesNotFit,
}

/// A sale a named fiat amount opens: its price, and the lot it opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub priced: Priced,
    pub lot: LotId,
}

#[derive(Clone, Copy, Debug)]
struct P1Price {
    base_premium: BasePremium,
    rate: FiatPerBitcoin,
}

impl P1Price {
    fn of(self, fiat: Fiat) -> Priced {
        let trailing_buy_volume = fiat;
        let premium = premium(self.base_premium, trailing_buy_volume);
        Priced {
            fiat,
            premium,
            price: self.rate.marked_up(premium),
        }
    }

    // The premium never rises with the amount, so the amounts that fit run from the default
    // minimum buy up to one greatest amount, and a binary search finds it.
    fn maximum_available_on(self, lot: &Lot, minimum: DefaultMinimumBuy) -> Option<Fiat> {
        let fits_at = |fiat: u64| fits(self.of(fiat.into()), lot, minimum);
        let (mut fitting, mut over) = (minimum.get().get(), MAXIMUM_BUY + 1);
        if !fits_at(fitting) {
            return None;
        }
        while over - fitting > 1 {
            let middle = fitting + (over - fitting) / 2;
            if fits_at(middle) {
                fitting = middle;
            } else {
                over = middle;
            }
        }
        Some(fitting.into())
    }
}

/// The sale `fiat` opens for a P1 with `base_premium` at `spot`, on the oldest of `lots` it fits.
///
/// # Errors
///
/// [`NoSale::NoSpot`] without a spot, else [`NoSale::LotNotOpen`] or [`NoSale::OnlyOfferedLots`]
/// when no lot is open, else [`NoSale::BelowDefaultMinimumBuy`], else, when `fiat` fits on no open
/// lot, [`NoSale::OversizedRequest`] when it is above the maximum available, else
/// [`NoSale::BelowBasePrice`] when its price is below the base price of every open lot, else
/// [`NoSale::DoesNotFit`].
pub fn opening(
    base_premium: BasePremium,
    fiat: Fiat,
    minimum: DefaultMinimumBuy,
    spot: Option<FiatPerBitcoin>,
    lots: &[(LotId, Lot)],
) -> Result<Opening, NoSale> {
    let spot = spot.ok_or(NoSale::NoSpot)?;
    let is = |state| move |(_, lot): &&(LotId, Lot)| lot.state() == state;
    let open = || lots.iter().filter(is(LotState::Open));
    if open().next().is_none() {
        let offered = lots.iter().filter(is(LotState::Offered)).count();
        return Err(match offered {
            0 | 1 => NoSale::LotNotOpen,
            _ => NoSale::OnlyOfferedLots,
        });
    }
    if let Some(OutsideBuyBounds::BelowDefaultMinimumBuy(least)) = outside_buy_bounds(fiat, minimum)
    {
        return Err(NoSale::BelowDefaultMinimumBuy(least));
    }
    let p1_price = P1Price {
        base_premium,
        rate: spot,
    };
    let priced = p1_price.of(fiat);
    if let Some((lot, _)) = open().find(|(_, lot)| fits(priced, lot, minimum)) {
        return Ok(Opening { priced, lot: *lot });
    }
    let maximum_available = open()
        .filter_map(|(_, lot)| p1_price.maximum_available_on(lot, minimum))
        .max();
    Err(match maximum_available {
        Some(maximum_available) if maximum_available < fiat => {
            NoSale::OversizedRequest { maximum_available }
        }
        _ if is_below_every_base_price(priced.price, open().map(|(_, lot)| lot)) => {
            NoSale::BelowBasePrice
        }
        _ => NoSale::DoesNotFit,
    })
}

fn fits(priced: Priced, lot: &Lot, minimum: DefaultMinimumBuy) -> bool {
    outside_buy_bounds(priced.fiat, minimum).is_none()
        && !priced.price.is_below(lot.recorded().base_price)
        && priced.fiat.buys_at_most(priced.price, lot.saleable_sats())
        && lot.takes_p1_sale(priced.fiat, priced.sats())
}

fn is_below_every_base_price<'l>(
    price: FiatPerBitcoin,
    open: impl IntoIterator<Item = &'l Lot>,
) -> bool {
    let mut open = open.into_iter().peekable();
    open.peek().is_some() && open.all(|lot| price.is_below(lot.recorded().base_price))
}

/// `p1`'s offer on a lot with `base_price`: that P1's default trade amount, priced from the base
/// price, never from spot.
#[must_use]
pub fn price_offer(p1: &P1, base_price: FiatPerBitcoin) -> Priced {
    P1Price {
        base_premium: p1.base_premium,
        rate: base_price,
    }
    .of(p1.default_trade_amount.get())
}

/// Prices the default minimum buy, which has the highest price a P1 can get, for a P1 with
/// `base_premium` at `spot`, against `lots`.
///
/// # Errors
///
/// [`NoSale::NoSpot`] without a spot, else [`NoSale::BelowBasePrice`] when at least one lot is open
/// and the price is below the base price of every open lot.
pub fn price_default_minimum_buy<'l>(
    base_premium: BasePremium,
    minimum: DefaultMinimumBuy,
    spot: Option<FiatPerBitcoin>,
    lots: impl IntoIterator<Item = &'l Lot>,
) -> Result<Priced, NoSale> {
    let spot = spot.ok_or(NoSale::NoSpot)?;
    let priced = P1Price {
        base_premium,
        rate: spot,
    }
    .of(minimum.get());
    let open = lots.into_iter().filter(|lot| lot.state() == LotState::Open);
    if is_below_every_base_price(priced.price, open) {
        return Err(NoSale::BelowBasePrice);
    }
    Ok(priced)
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
