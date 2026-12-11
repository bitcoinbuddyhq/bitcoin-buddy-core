use alloc::string::String;

use crate::SignalNumber;
use crate::lot::CustodyMode;
use crate::money::{Fiat, Percent};

/// The default minimum buy before P2 sets it, and the least P2 can set it to.
const LEAST_DEFAULT_MINIMUM_BUY: u64 = 1_000;
pub(crate) const MAXIMUM_BUY: u64 = 50_000;
const OMITTED_REFERRAL_SHARE: Percent = Percent::whole(50);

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
    pub introduction: Option<NewIntroduction>,
    pub default_trade_amount: Fiat,
    pub custody_mode: CustodyMode,
}

/// The introduction P2 confirms for a new P1, whose referral share P2 may omit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewIntroduction {
    pub referring_p1: SignalNumber,
    pub referral_share: Option<Percent>,
}

/// A recorded P1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct P1 {
    pub signal_number: SignalNumber,
    pub display_name: String,
    pub nickname: String,
    pub base_premium: BasePremium,
    pub introduction: Option<Introduction>,
    pub default_trade_amount: DefaultTradeAmount,
    pub custody_mode: CustodyMode,
    pub deactivated: bool,
}

/// The P1 who introduced a P1C, and that P1C's referral share.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Introduction {
    pub referring_p1: SignalNumber,
    pub referral_share: ReferralShare,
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

/// A referral share, from 0% through 100%.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReferralShare(Percent);

/// A percent outside 0% through 100%.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAReferralShare;

impl ReferralShare {
    #[must_use]
    pub const fn get(self) -> Percent {
        self.0
    }
}

impl TryFrom<Percent> for ReferralShare {
    type Error = NotAReferralShare;

    fn try_from(percent: Percent) -> Result<Self, NotAReferralShare> {
        let range = Percent::whole(0)..=Percent::whole(100);
        range
            .contains(&percent)
            .then_some(Self(percent))
            .ok_or(NotAReferralShare)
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

    /// `fiat` as a default trade amount, from `minimum` through the maximum buy.
    ///
    /// # Errors
    ///
    /// The bound `fiat` breaks.
    pub fn new(fiat: Fiat, minimum: DefaultMinimumBuy) -> Result<Self, NotADefaultTradeAmount> {
        match minimum.outside_buy_bounds(fiat) {
            None => Ok(Self(fiat)),
            Some(OutsideBuyBounds::BelowDefaultMinimumBuy(least)) => {
                Err(NotADefaultTradeAmount::BelowDefaultMinimumBuy(least))
            }
            Some(OutsideBuyBounds::AboveMaximumBuy(most)) => {
                Err(NotADefaultTradeAmount::AboveMaximumBuy(most))
            }
        }
    }
}

/// The default minimum buy, from 1,000 through the maximum buy. Before P2 sets it, it is 1,000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultMinimumBuy(Fiat);

/// Why a fiat amount is not a default minimum buy, with the bound it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotADefaultMinimumBuy {
    BelowLeast(Fiat),
    AboveMaximumBuy(Fiat),
}

/// The bound a buy's fiat breaks: the default minimum buy, or the maximum buy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutsideBuyBounds {
    BelowDefaultMinimumBuy(Fiat),
    AboveMaximumBuy(Fiat),
}

impl DefaultMinimumBuy {
    #[must_use]
    pub const fn get(self) -> Fiat {
        self.0
    }

    /// The bound `fiat` breaks, from this minimum through the maximum buy. None inside them.
    pub(crate) fn outside_buy_bounds(self, fiat: Fiat) -> Option<OutsideBuyBounds> {
        if fiat < self.0 {
            Some(OutsideBuyBounds::BelowDefaultMinimumBuy(self.0))
        } else if fiat > MAXIMUM_BUY.into() {
            Some(OutsideBuyBounds::AboveMaximumBuy(MAXIMUM_BUY.into()))
        } else {
            None
        }
    }
}

impl Default for DefaultMinimumBuy {
    fn default() -> Self {
        Self(LEAST_DEFAULT_MINIMUM_BUY.into())
    }
}

impl TryFrom<Fiat> for DefaultMinimumBuy {
    type Error = NotADefaultMinimumBuy;

    fn try_from(fiat: Fiat) -> Result<Self, NotADefaultMinimumBuy> {
        match fiat.get() {
            ..LEAST_DEFAULT_MINIMUM_BUY => Err(NotADefaultMinimumBuy::BelowLeast(
                LEAST_DEFAULT_MINIMUM_BUY.into(),
            )),
            LEAST_DEFAULT_MINIMUM_BUY..=MAXIMUM_BUY => Ok(Self(fiat)),
            _ => Err(NotADefaultMinimumBuy::AboveMaximumBuy(MAXIMUM_BUY.into())),
        }
    }
}

/// A value P2 sets for one recorded P1, already in range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum P1Setting {
    DefaultTradeAmount(DefaultTradeAmount),
    BasePremium(BasePremium),
}

/// An onboarding step, in the order a P1 answers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnboardingStep {
    First,
    Second,
    Third,
    Fourth,
    Fifth,
}

/// A number outside 1 through 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAnOnboardingStep;

impl OnboardingStep {
    /// The number the step shows, 1 through 5.
    #[must_use]
    pub const fn number(self) -> u8 {
        match self {
            Self::First => 1,
            Self::Second => 2,
            Self::Third => 3,
            Self::Fourth => 4,
            Self::Fifth => 5,
        }
    }

    /// The step after this one. None after the fifth, whose reply finishes onboarding.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self {
            Self::First => Some(Self::Second),
            Self::Second => Some(Self::Third),
            Self::Third => Some(Self::Fourth),
            Self::Fourth => Some(Self::Fifth),
            Self::Fifth => None,
        }
    }
}

impl TryFrom<u8> for OnboardingStep {
    type Error = NotAnOnboardingStep;

    fn try_from(number: u8) -> Result<Self, NotAnOnboardingStep> {
        match number {
            1 => Ok(Self::First),
            2 => Ok(Self::Second),
            3 => Ok(Self::Third),
            4 => Ok(Self::Fourth),
            5 => Ok(Self::Fifth),
            _ => Err(NotAnOnboardingStep),
        }
    }
}

impl NewP1 {
    /// The P1 P2 confirmed, when the base premium, any referral share, and the default trade
    /// amount, at least `minimum`, are each in range. An omitted referral share is 50%.
    #[must_use]
    pub fn checked(self, minimum: DefaultMinimumBuy) -> Option<P1> {
        let introduction = match self.introduction {
            Some(NewIntroduction {
                referring_p1,
                referral_share,
            }) => Some(Introduction {
                referring_p1,
                referral_share: referral_share
                    .unwrap_or(OMITTED_REFERRAL_SHARE)
                    .try_into()
                    .ok()?,
            }),
            None => None,
        };
        Some(P1 {
            base_premium: self.base_premium.try_into().ok()?,
            introduction,
            default_trade_amount: DefaultTradeAmount::new(self.default_trade_amount, minimum)
                .ok()?,
            signal_number: self.signal_number,
            display_name: self.display_name,
            nickname: self.nickname,
            custody_mode: self.custody_mode,
            deactivated: false,
        })
    }
}
