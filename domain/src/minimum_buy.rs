//! The default minimum buy, and what stops P2 from replacing it.

use alloc::vec::Vec;

use crate::currency::Currency;
use crate::lot::{Lot, LotId, LotState};
use crate::money::Fiat;
use crate::sale::open_sales;

/// A default minimum buy in the desk currency, from that currency's lowest default minimum buy
/// through its maximum buy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultMinimumBuy {
    fiat: Fiat,
    currency: Currency,
}

/// Why a fiat amount is not a default minimum buy, with the bound it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotADefaultMinimumBuy {
    BelowLowest(Fiat),
    AboveMaximumBuy(Fiat),
}

impl DefaultMinimumBuy {
    /// The default minimum buy before P2 sets it. No recorded default trade amount is lower, but
    /// a deactivated P1's can be below the default minimum buy in force.
    #[must_use]
    pub fn lowest(currency: Currency) -> Self {
        Self {
            fiat: currency.lowest_default_minimum_buy(),
            currency,
        }
    }

    /// # Errors
    ///
    /// `fiat` is below the lowest default minimum buy of `currency` or above its maximum buy.
    pub fn new(fiat: Fiat, currency: Currency) -> Result<Self, NotADefaultMinimumBuy> {
        let (lowest, most) = (
            currency.lowest_default_minimum_buy(),
            currency.maximum_buy(),
        );
        if fiat < lowest {
            Err(NotADefaultMinimumBuy::BelowLowest(lowest))
        } else if fiat > most {
            Err(NotADefaultMinimumBuy::AboveMaximumBuy(most))
        } else {
            Ok(Self { fiat, currency })
        }
    }

    #[must_use]
    pub const fn get(self) -> Fiat {
        self.fiat
    }

    /// The desk currency it is in, whose maximum buy bounds a sale.
    #[must_use]
    pub const fn currency(self) -> Currency {
        self.currency
    }
}

/// What stops P2 from replacing the default minimum buy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker {
    OpenSale,
    /// An offer that was not accepted and has not expired.
    Offer,
    OfferedLot,
    OpenLot,
}

/// Each blocker that is present, in [`Blocker`]'s order.
#[must_use]
pub fn blockers(lots: &[(LotId, Lot)], an_offer_waits: bool) -> Vec<Blocker> {
    let a_lot_is = |state| lots.iter().any(|(_, lot)| lot.state() == state);
    let each = [
        (Blocker::OpenSale, open_sales(lots).next().is_some()),
        (Blocker::Offer, an_offer_waits),
        (Blocker::OfferedLot, a_lot_is(LotState::Offered)),
        (Blocker::OpenLot, a_lot_is(LotState::Open)),
    ];
    let present = each.into_iter().filter(|(_, present)| *present);
    present.map(|(blocker, _)| blocker).collect()
}
