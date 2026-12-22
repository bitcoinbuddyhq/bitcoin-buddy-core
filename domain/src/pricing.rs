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

pub const MINIMUM_PREMIUM: Percent = Percent::whole(1);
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
    /// What the premium marks up: spot, or the lot's base price for an offer.
    pub rate: FiatPerBitcoin,
}

impl Priced {
    /// Exact, not rounded to a whole fiat.
    #[must_use]
    pub fn price(self) -> FiatPerBitcoin {
        self.rate.marked_up(self.premium)
    }

    /// The sats a sale of this fiat would take at this price, rounded down.
    #[must_use]
    pub fn sats(self) -> Sats {
        self.fiat.sats_at(self.price())
    }
}

/// Why a named fiat amount opens no sale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSale {
    NoSpot,
    BelowDefaultMinimumBuy(Fiat),
    /// The named amount fits on no open lot, and it is above the maximum available.
    OversizedRequest {
        maximum_available: Priced,
    },
    NoFreePaymentSlot {
        /// The fiat of each free payment slot that fits, once for each fiat, oldest lot first and
        /// then in the order P2 entered them.
        free: Vec<Fiat>,
    },
    BelowBasePrice,
    /// No lot is open.
    LotNotOpen,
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

/// The trailing buy volumes that have one volume adjustment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Volumes {
    Under(Fiat),
    /// From the first, and under the second.
    FromUnder(Fiat, Fiat),
    /// From the first through the second.
    Through(Fiat, Fiat),
    Above(Fiat),
}

impl Volumes {
    fn holds(self, volume: Fiat) -> bool {
        match self {
            Self::Under(end) => volume < end,
            Self::FromUnder(start, end) => (start..end).contains(&volume),
            Self::Through(start, last) => (start..=last).contains(&volume),
            Self::Above(last) => volume > last,
        }
    }

    fn least(self) -> Fiat {
        match self {
            Self::Under(_) => Fiat::default(),
            Self::FromUnder(start, _) | Self::Through(start, _) => start,
            Self::Above(last) => last.saturating_add(1.into()),
        }
    }
}

/// A volume adjustment, and the trailing buy volumes that have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VolumeTier {
    pub volumes: Volumes,
    pub adjustment: SignedPercent,
}

/// Every trailing buy volume is in one of these, lowest first.
fn volume_tiers(currency: Currency) -> [VolumeTier; 5] {
    let [first, second, third, last] = currency.volume_adjustment_bounds();
    let tier = |volumes, hundredths| VolumeTier {
        volumes,
        adjustment: SignedPercent::hundredths(hundredths),
    };
    [
        tier(Volumes::Under(first), 300),
        tier(Volumes::FromUnder(first, second), 100),
        tier(Volumes::FromUnder(second, third), 0),
        tier(Volumes::Through(third, last), -25),
        tier(Volumes::Above(last), -50),
    ]
}

fn volume_adjustment(trailing_buy_volume: Fiat, currency: Currency) -> SignedPercent {
    let mut tiers = volume_tiers(currency).into_iter();
    let tier = tiers.find(|tier| tier.volumes.holds(trailing_buy_volume));
    tier.expect("a tier holds every volume").adjustment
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

    #[must_use]
    pub const fn base_premium(self) -> Percent {
        self.base_premium.get()
    }

    /// The fiat of this P1's completed purchases in the 30 days.
    #[must_use]
    pub const fn purchased_in_the_30_days(self) -> Fiat {
        self.purchased_in_the_30_days
    }

    /// The premium on `fiat`: the base premium plus the volume adjustment for the trailing buy
    /// volume, and at least [`MINIMUM_PREMIUM`].
    #[must_use]
    pub fn on(self, fiat: Fiat) -> Percent {
        let trailing_buy_volume = self.purchased_in_the_30_days.saturating_add(fiat);
        self.adjusted(volume_adjustment(trailing_buy_volume, self.currency))
    }

    /// The premium before a further buy.
    #[must_use]
    pub fn current(self) -> Percent {
        self.on(Fiat::default())
    }

    /// Each volume tier, lowest volumes first, with this P1's premium in it.
    #[must_use]
    pub fn tiers(self) -> [(VolumeTier, Percent); 5] {
        volume_tiers(self.currency).map(|tier| (tier, self.adjusted(tier.adjustment)))
    }

    /// The least further fiat that brings the 30 days to a volume tier with a premium below
    /// [`P1Premium::current`], and that premium. None when no volume tier has one.
    #[must_use]
    pub fn next_lower(self) -> Option<(Fiat, Percent)> {
        let current = self.current();
        let mut tiers = self.tiers().into_iter();
        let (tier, premium) = tiers.find(|(_, premium)| *premium < current)?;
        Some((
            tier.volumes.least() - self.purchased_in_the_30_days,
            premium,
        ))
    }

    fn adjusted(self, adjustment: SignedPercent) -> Percent {
        let adjusted = self.base_premium().saturating_add_signed(adjustment);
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
        Priced {
            fiat,
            premium: self.premium.on(fiat),
            rate: self.rate,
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
/// [`NoSale::NoSpot`] without a spot, else [`NoSale::LotNotOpen`] when no lot is open. Else, when
/// `fiat` fits on no open lot: with a maximum available, [`NoSale::OversizedRequest`] above it,
/// [`NoSale::BelowDefaultMinimumBuy`] below the default minimum buy, and
/// [`NoSale::NoFreePaymentSlot`] otherwise; without one, [`NoSale::BelowBasePrice`] when its price
/// is below the base price of every open lot, else [`NoSale::NoMaximumAvailable`].
pub fn opening(
    premium: P1Premium,
    fiat: Fiat,
    minimum: DefaultMinimumBuy,
    spot: Option<FiatPerBitcoin>,
    lots: &[(LotId, Lot)],
) -> Result<Opening, NoSale> {
    let spot = spot.ok_or(NoSale::NoSpot)?;
    let open = || lots.iter().filter(|(_, lot)| lot.state() == LotState::Open);
    if open().next().is_none() {
        return Err(NoSale::LotNotOpen);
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
        Some(most) if most < fiat => NoSale::OversizedRequest {
            maximum_available: p1_price.of(most),
        },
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
        None if is_below_every_base_price(priced.price(), open().map(|(_, lot)| lot)) => {
            NoSale::BelowBasePrice
        }
        None => NoSale::NoMaximumAvailable,
    })
}

fn fitting_account(priced: Priced, lot: &Lot, minimum: DefaultMinimumBuy) -> Option<FiatAccountId> {
    let price = priced.price();
    let in_bounds = outside_buy_bounds(priced.fiat, minimum).is_none()
        && !price.is_below(lot.recorded().base_price)
        && priced.fiat.buys_at_most(price, lot.saleable_sats());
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
    if is_below_every_base_price(priced.price(), open) {
        return Err(NoSale::BelowBasePrice);
    }
    Ok(priced)
}
