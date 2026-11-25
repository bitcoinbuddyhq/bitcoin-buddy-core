//! Sats, fiat, and rates. Only this module converts one into another or rounds.

use core::iter::Sum;
use core::num::{NonZeroU64, TryFromIntError};
use core::ops::Sub;

/// Held in a `u128`, so an acquisition fee of any `u64` size sums.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sats(u128);

impl Sats {
    #[must_use]
    pub const fn get(self) -> u128 {
        self.0
    }

    /// What is left after `spent`, negative when `spent` is more.
    #[must_use]
    pub const fn less(self, spent: Self) -> SignedSats {
        SignedSats(self.0.cast_signed() - spent.0.cast_signed())
    }
}

impl From<u64> for Sats {
    fn from(sats: u64) -> Self {
        Self(sats.into())
    }
}

impl Sum for Sats {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self(iter.map(|sats| sats.0).sum())
    }
}

impl Sub for Sats {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        let left = self.0.checked_sub(rhs.0);
        Self(left.expect("no more sats are taken than there are"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignedSats(i128);

impl SignedSats {
    #[must_use]
    pub const fn get(self) -> i128 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fiat(u64);

impl Fiat {
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The sats this fiat buys at `rate`, floored to a whole sat.
    #[must_use]
    pub fn sats_at(self, rate: FiatPerBitcoin) -> Sats {
        Sats(u128::from(self.0) * u128::from(rate.sats.get()) / u128::from(rate.fiat.get()))
    }
}

impl From<u64> for Fiat {
    fn from(fiat: u64) -> Self {
        Self(fiat)
    }
}

impl Sum for Fiat {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self(iter.map(|fiat| fiat.0).sum())
    }
}

impl Sub for Fiat {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        let left = self.0.checked_sub(rhs.0);
        Self(left.expect("no more fiat is taken than there is"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FiatPerBitcoin {
    fiat: NonZeroU64,
    sats: NonZeroU64,
}

impl FiatPerBitcoin {
    /// The rate of `fiat` for `sats`.
    ///
    /// # Errors
    ///
    /// Either is zero, or a `u64` does not hold the sats.
    pub fn new(fiat: Fiat, sats: Sats) -> Result<Self, TryFromIntError> {
        let sats = u64::try_from(sats.0)?.try_into()?;
        Ok(Self {
            fiat: fiat.0.try_into()?,
            sats,
        })
    }

    /// The fiat and the sats this rate was made from.
    #[must_use]
    pub fn ratio(self) -> (Fiat, Sats) {
        (self.fiat.get().into(), self.sats.get().into())
    }
}
