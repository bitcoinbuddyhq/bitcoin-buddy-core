use alloc::string::String;
use core::fmt;

use crate::SignalNumber;
use crate::lot::CustodyMode;
use crate::minimum_buy::DefaultMinimumBuy;
use crate::money::{Fiat, Percent};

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

/// The lowest and the highest base premium P2 gives a P1, each from 1% through 20%.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasePremiumRange {
    lowest: Percent,
    highest: Percent,
}

/// Why two percents are not a base premium range. The limits come first when both hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotABasePremiumRange {
    OutsideTheLimits,
    LowestAboveHighest,
}

impl BasePremiumRange {
    /// # Errors
    ///
    /// Either percent is below 1% or above 20%, or `lowest` is above `highest`.
    pub fn new(lowest: Percent, highest: Percent) -> Result<Self, NotABasePremiumRange> {
        let limits = Self::widest();
        if !limits.contains(lowest) || !limits.contains(highest) {
            Err(NotABasePremiumRange::OutsideTheLimits)
        } else if lowest > highest {
            Err(NotABasePremiumRange::LowestAboveHighest)
        } else {
            Ok(Self { lowest, highest })
        }
    }

    /// The limits of every range. A recorded base premium is inside them, and can be outside the
    /// range in force.
    #[must_use]
    pub const fn widest() -> Self {
        Self {
            lowest: Percent::whole(1),
            highest: Percent::whole(20),
        }
    }

    #[must_use]
    pub const fn lowest(self) -> Percent {
        self.lowest
    }

    #[must_use]
    pub const fn highest(self) -> Percent {
        self.highest
    }

    #[must_use]
    pub fn contains(self, percent: Percent) -> bool {
        (self.lowest..=self.highest).contains(&percent)
    }
}

/// The range before P2 sets it.
impl Default for BasePremiumRange {
    fn default() -> Self {
        Self {
            lowest: Percent::whole(1),
            highest: Percent::whole(5),
        }
    }
}

impl fmt::Display for BasePremiumRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} to {}", self.lowest, self.highest)
    }
}

/// The percent P2 records for one P1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasePremium(Percent);

/// A percent outside the base premium range it was checked against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotABasePremium;

impl BasePremium {
    /// `range` is the one in force when P2 records the base premium, and
    /// [`BasePremiumRange::widest`] when BB reads one it recorded.
    ///
    /// # Errors
    ///
    /// `percent` is outside `range`.
    pub fn new(percent: Percent, range: BasePremiumRange) -> Result<Self, NotABasePremium> {
        range
            .contains(percent)
            .then_some(Self(percent))
            .ok_or(NotABasePremium)
    }

    #[must_use]
    pub const fn get(self) -> Percent {
        self.0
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
    /// # Errors
    ///
    /// `fiat` is below `minimum` or above the maximum buy.
    pub fn new(fiat: Fiat, minimum: DefaultMinimumBuy) -> Result<Self, NotADefaultTradeAmount> {
        outside_buy_bounds(fiat, minimum).map_or(Ok(Self(fiat)), |why| Err(why.into()))
    }

    #[must_use]
    pub const fn get(self) -> Fiat {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutsideBuyBounds {
    BelowDefaultMinimumBuy(Fiat),
    AboveMaximumBuy(Fiat),
}

pub(crate) fn outside_buy_bounds(
    fiat: Fiat,
    minimum: DefaultMinimumBuy,
) -> Option<OutsideBuyBounds> {
    let (least, most) = (minimum.get(), minimum.currency().maximum_buy());
    if fiat < least {
        Some(OutsideBuyBounds::BelowDefaultMinimumBuy(least))
    } else if fiat > most {
        Some(OutsideBuyBounds::AboveMaximumBuy(most))
    } else {
        None
    }
}

impl From<OutsideBuyBounds> for NotADefaultTradeAmount {
    fn from(why: OutsideBuyBounds) -> Self {
        match why {
            OutsideBuyBounds::BelowDefaultMinimumBuy(least) => Self::BelowDefaultMinimumBuy(least),
            OutsideBuyBounds::AboveMaximumBuy(most) => Self::AboveMaximumBuy(most),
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
    /// amount are each in range. An omitted referral share is 50%.
    #[must_use]
    pub fn checked(self, minimum: DefaultMinimumBuy, range: BasePremiumRange) -> Option<P1> {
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
            base_premium: BasePremium::new(self.base_premium, range).ok()?,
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
