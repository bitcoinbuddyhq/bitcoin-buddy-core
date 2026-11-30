use alloc::string::String;

use crate::SignalNumber;
use crate::lot::CustodyMode;
use crate::money::{Fiat, Percent};

/// The default minimum buy before P2 sets it.
const DEFAULT_MINIMUM_BUY: u64 = 1_000;
const MAXIMUM_BUY: u64 = 50_000;

/// A P1, by the order P2 added them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct P1Id(pub u32);

/// What P2 confirms to add a P1. The add-a-P1 command checks it and records a [`P1`] from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewP1 {
    pub signal_number: SignalNumber,
    pub display_name: String,
    pub nickname: String,
    pub base_premium: Percent,
    pub default_trade_amount: Fiat,
    pub custody_mode: CustodyMode,
}

/// A recorded P1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct P1 {
    pub signal_number: SignalNumber,
    pub display_name: String,
    pub nickname: String,
    pub base_premium: BasePremium,
    pub default_trade_amount: DefaultTradeAmount,
    pub custody_mode: CustodyMode,
}

/// A base premium, from 1% through 5%.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasePremium(Percent);

/// A percent outside 1% through 5%.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotABasePremium;

impl BasePremium {
    #[must_use]
    pub const fn get(self) -> Percent {
        self.0
    }
}

impl TryFrom<Percent> for BasePremium {
    type Error = NotABasePremium;

    fn try_from(percent: Percent) -> Result<Self, NotABasePremium> {
        let range = Percent::whole(1)..=Percent::whole(5);
        range
            .contains(&percent)
            .then_some(Self(percent))
            .ok_or(NotABasePremium)
    }
}

/// A default trade amount, from the default minimum buy through the maximum buy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultTradeAmount(Fiat);

/// Why a fiat amount is not a default trade amount, with the bound it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotADefaultTradeAmount {
    BelowDefaultMinimumBuy(Fiat),
    AboveMaximumBuy(Fiat),
}

impl DefaultTradeAmount {
    #[must_use]
    pub const fn get(self) -> Fiat {
        self.0
    }
}

impl TryFrom<Fiat> for DefaultTradeAmount {
    type Error = NotADefaultTradeAmount;

    fn try_from(fiat: Fiat) -> Result<Self, NotADefaultTradeAmount> {
        match fiat.get() {
            ..DEFAULT_MINIMUM_BUY => Err(NotADefaultTradeAmount::BelowDefaultMinimumBuy(
                DEFAULT_MINIMUM_BUY.into(),
            )),
            DEFAULT_MINIMUM_BUY..=MAXIMUM_BUY => Ok(Self(fiat)),
            _ => Err(NotADefaultTradeAmount::AboveMaximumBuy(MAXIMUM_BUY.into())),
        }
    }
}

impl NewP1 {
    /// The P1 P2 confirmed, when the base premium and the default trade amount are each in range.
    #[must_use]
    pub fn checked(self) -> Option<P1> {
        Some(P1 {
            base_premium: self.base_premium.try_into().ok()?,
            default_trade_amount: self.default_trade_amount.try_into().ok()?,
            signal_number: self.signal_number,
            display_name: self.display_name,
            nickname: self.nickname,
            custody_mode: self.custody_mode,
        })
    }
}
