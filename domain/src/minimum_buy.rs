//! The default minimum buy, and what stops P2 from replacing it.

use alloc::vec::Vec;

use crate::lot::{Lot, LotId, LotState};
use crate::money::Fiat;
use crate::p1::MAXIMUM_BUY;
use crate::sale::open_sales;

const LOWEST: u64 = 1_000;

/// A default minimum buy, from 1,000 through the maximum buy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultMinimumBuy(Fiat);

/// Why a fiat amount is not a default minimum buy, with the bound it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotADefaultMinimumBuy {
    BelowLowest(Fiat),
    AboveMaximumBuy(Fiat),
}

impl DefaultMinimumBuy {
    /// 1,000. No recorded default trade amount is lower, but a deactivated P1's can be below the
    /// default minimum buy in force.
    #[must_use]
    pub fn lowest() -> Self {
        Self(LOWEST.into())
    }

    #[must_use]
    pub const fn get(self) -> Fiat {
        self.0
    }
}

/// The default minimum buy before P2 sets it.
impl Default for DefaultMinimumBuy {
    fn default() -> Self {
        Self::lowest()
    }
}

impl TryFrom<Fiat> for DefaultMinimumBuy {
    type Error = NotADefaultMinimumBuy;

    fn try_from(fiat: Fiat) -> Result<Self, NotADefaultMinimumBuy> {
        match fiat.get() {
            ..LOWEST => Err(NotADefaultMinimumBuy::BelowLowest(LOWEST.into())),
            LOWEST..=MAXIMUM_BUY => Ok(Self(fiat)),
            _ => Err(NotADefaultMinimumBuy::AboveMaximumBuy(MAXIMUM_BUY.into())),
        }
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
