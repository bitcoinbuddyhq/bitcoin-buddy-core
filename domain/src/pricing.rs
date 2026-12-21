//! The premium, the price of a named fiat amount, and when BB fetches spot.

use alloc::vec::Vec;

use crate::currency::Currency;
use crate::fiat_account::{FiatAccountId, FiatAccounts};
use crate::lot::{Lot, LotId, LotState, Time};
use crate::minimum_buy::DefaultMinimumBuy;
use crate::money::{Fiat, FiatPerBitcoin, Percent, Sats, SignedPercent};
use crate::p1::outside_buy_bounds;
use crate::sale::completed_purchases_of;
use crate::{BasePremium, P1Id};

const MINIMUM_PREMIUM: Percent = Percent::whole(1);
/// A kept spot this old is fetched again.
const FETCH_AT_MILLIS: i64 = 5 * 60 * 1000;
/// When a fetch gives no spot, a kept spot up to this old stands in.
const KEEP_FOR_MILLIS: i64 = 65 * 60 * 1000;
const THIRTY_DAYS_MILLIS: i64 = 720 * 60 * 60 * 1000;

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSale {
    NoSpot,
    BelowDefaultMinimumBuy(Fiat),
    /// The named amount fits on no open lot, and it is above the maximum available.
    OversizedRequest {
        maximum_available: Fiat,
    },
    NoFreePaymentSlot {
        /// The fiat of each free payment slot that fits, once for each fiat, oldest lot first and
        /// then in the order P2 entered them.
        free: Vec<Fiat>,
    },
    BelowBasePrice,
    /// No lot is open, and at most one is offered.
    LotNotOpen,
    /// No lot is open, and at least two are offered.
    OnlyOfferedLots,
    /// A lot is open at this price, and the greatest amount that fits on any open lot is below the
    /// default minimum buy.
    NoMaximumAvailable,
}

/// A sale a named fiat amount opens: its price, and the lot and the fiat account it opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub priced: Priced,
    pub lot: LotId,
    pub fiat_account: FiatAccountId,
}

#[derive(Clone, Copy, Debug)]
pub struct P1Premium {
    base_premium: BasePremium,
    purchased_in_the_30_days: Fiat,
    currency: Currency,
}

impl P1Premium {
    /// The premium at `now` of `p1`, whose base premium is `base_premium` and whose sales are on
    /// `lots`, on a desk whose currency is `currency`.
    #[must_use]
    pub fn new(
        base_premium: BasePremium,
        p1: P1Id,
        lots: &[(LotId, Lot)],
        now: Time,
        currency: Currency,
    ) -> Self {
        let purchases = completed_purchases_of(p1, lots).into_iter();
        let in_the_30_days = purchases
            .filter(|purchase| now.0.saturating_sub(purchase.confirmed.0) < THIRTY_DAYS_MILLIS);
        Self {
            base_premium,
            purchased_in_the_30_days: in_the_30_days.map(|purchase| purchase.opened.fiat).sum(),
            currency,
        }
    }

    /// The premium on `fiat`: the base premium plus the volume adjustment for the trailing buy
    /// volume, and at least 1%.
    #[must_use]
    pub fn on(self, fiat: Fiat) -> Percent {
        let trailing_buy_volume = self.purchased_in_the_30_days.saturating_add(fiat);
        let adjusted = self
            .base_premium
            .get()
            .saturating_add_signed(volume_adjustment(trailing_buy_volume, self.currency));
        adjusted.max(MINIMUM_PREMIUM)
    }
}

#[derive(Clone, Copy, Debug)]
struct P1Price {
    premium: P1Premium,
    rate: FiatPerBitcoin,
}

impl P1Price {
    fn of(self, fiat: Fiat) -> Priced {
        let premium = self.premium.on(fiat);
        Priced {
            fiat,
            premium,
            price: self.rate.marked_up(premium),
        }
    }

    fn maximum_available_on(self, lot: &Lot, minimum: DefaultMinimumBuy) -> Option<Fiat> {
        match lot.recorded().fiat_accounts {
            FiatAccounts::PaymentSlots(_) => self.fitting_payment_slots(lot, minimum).max(),
            FiatAccounts::Uncapped(_) | FiatAccounts::Capped(_) => {
                self.greatest_fitting_on_a_split_lot(lot, minimum)
            }
        }
    }

    fn fitting_payment_slots(
        self,
        lot: &Lot,
        minimum: DefaultMinimumBuy,
    ) -> impl Iterator<Item = Fiat> {
        let free = lot.free_payment_slots().map(|(_, fiat)| fiat);
        free.filter(move |fiat| fitting_account(self.of(*fiat), lot, minimum).is_some())
    }

    // The premium never rises with the amount, so the amounts that fit run from the default
    // minimum buy up to one greatest amount, and a binary search finds it.
    fn greatest_fitting_on_a_split_lot(
        self,
        lot: &Lot,
        minimum: DefaultMinimumBuy,
    ) -> Option<Fiat> {
        let fits_at = |fiat: u64| fitting_account(self.of(fiat.into()), lot, minimum).is_some();
        let most = minimum.currency().maximum_buy().get();
        let (mut fitting, mut over) = (minimum.get().get(), most + 1);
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

/// The sale `fiat` opens for a P1 with `premium` at `spot`, on the oldest of `lots` it fits.
///
/// # Errors
///
/// [`NoSale::NoSpot`] without a spot, else [`NoSale::LotNotOpen`] or [`NoSale::OnlyOfferedLots`]
/// when no lot is open. Else, when `fiat` fits on no open lot: with a maximum available,
/// [`NoSale::OversizedRequest`] above it, [`NoSale::BelowDefaultMinimumBuy`] below the default
/// minimum buy, and [`NoSale::NoFreePaymentSlot`] otherwise; without one,
/// [`NoSale::BelowBasePrice`] when its price is below the base price of every open lot, else
/// [`NoSale::NoMaximumAvailable`].
pub fn opening(
    premium: P1Premium,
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
    let p1_price = P1Price {
        premium,
        rate: spot,
    };
    let priced = p1_price.of(fiat);
    let mut fitting =
        open().filter_map(|(id, lot)| Some((*id, fitting_account(priced, lot, minimum)?)));
    if let Some((lot, fiat_account)) = fitting.next() {
        return Ok(Opening {
            priced,
            lot,
            fiat_account,
        });
    }
    let maximum_available = open()
        .filter_map(|(_, lot)| p1_price.maximum_available_on(lot, minimum))
        .max();
    Err(match maximum_available {
        Some(maximum_available) if maximum_available < fiat => {
            NoSale::OversizedRequest { maximum_available }
        }
        Some(_) if fiat < minimum.get() => NoSale::BelowDefaultMinimumBuy(minimum.get()),
        Some(_) => {
            let mut free = Vec::new();
            for fiat in open().flat_map(|(_, lot)| p1_price.fitting_payment_slots(lot, minimum)) {
                if !free.contains(&fiat) {
                    free.push(fiat);
                }
            }
            NoSale::NoFreePaymentSlot { free }
        }
        None if is_below_every_base_price(priced.price, open().map(|(_, lot)| lot)) => {
            NoSale::BelowBasePrice
        }
        None => NoSale::NoMaximumAvailable,
    })
}

fn fitting_account(priced: Priced, lot: &Lot, minimum: DefaultMinimumBuy) -> Option<FiatAccountId> {
    let in_bounds = outside_buy_bounds(priced.fiat, minimum).is_none()
        && !priced.price.is_below(lot.recorded().base_price)
        && priced.fiat.buys_at_most(priced.price, lot.saleable_sats());
    in_bounds
        .then(|| lot.takes_p1_sale(priced.fiat, priced.sats()))
        .flatten()
}

fn is_below_every_base_price<'l>(
    price: FiatPerBitcoin,
    open: impl IntoIterator<Item = &'l Lot>,
) -> bool {
    let mut open = open.into_iter().peekable();
    open.peek().is_some() && open.all(|lot| price.is_below(lot.recorded().base_price))
}

/// The offer of `fiat` on a lot with `base_price` to a P1 with `premium`, priced from the base
/// price, never from spot.
#[must_use]
pub fn price_offer(premium: P1Premium, fiat: Fiat, base_price: FiatPerBitcoin) -> Priced {
    P1Price {
        premium,
        rate: base_price,
    }
    .of(fiat)
}

/// Prices the default minimum buy, which has the highest price a P1 can get, for a P1 with
/// `premium` at `spot`, against `lots`.
///
/// # Errors
///
/// [`NoSale::NoSpot`] without a spot, else [`NoSale::BelowBasePrice`] when at least one lot is open
/// and the price is below the base price of every open lot.
pub fn price_default_minimum_buy<'l>(
    premium: P1Premium,
    minimum: DefaultMinimumBuy,
    spot: Option<FiatPerBitcoin>,
    lots: impl IntoIterator<Item = &'l Lot>,
) -> Result<Priced, NoSale> {
    let spot = spot.ok_or(NoSale::NoSpot)?;
    let priced = P1Price {
        premium,
        rate: spot,
    }
    .of(minimum.get());
    let open = lots.into_iter().filter(|lot| lot.state() == LotState::Open);
    if is_below_every_base_price(priced.price, open) {
        return Err(NoSale::BelowBasePrice);
    }
    Ok(priced)
}

fn volume_adjustment(trailing_buy_volume: Fiat, currency: Currency) -> SignedPercent {
    let [
        plus_one_from,
        zero_from,
        minus_a_quarter_from,
        minus_a_quarter_through,
    ] = currency.volume_adjustment_bounds();
    SignedPercent::hundredths(match trailing_buy_volume {
        volume if volume < plus_one_from => 300,
        volume if volume < zero_from => 100,
        volume if volume < minus_a_quarter_from => 0,
        volume if volume <= minus_a_quarter_through => -25,
        _ => -50,
    })
}
