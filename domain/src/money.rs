//! Sats, fiat, and rates. Only this module converts one into another or rounds.

use alloc::format;
use alloc::string::{String, ToString as _};
use core::fmt;
use core::iter::Sum;
use core::num::{NonZeroU64, TryFromIntError};
use core::ops::Sub;
use core::str::FromStr;

const SATS_PER_BITCOIN: u64 = 100_000_000;
/// 100%, in a [`Percent`]'s hundredths.
const ONE_HUNDRED_PERCENT: NonZeroU64 = NonZeroU64::new(10_000).unwrap();

pub(crate) fn with_commas(f: &mut fmt::Formatter<'_>, whole: u128) -> fmt::Result {
    let mut unit = 1;
    while whole / unit >= 1000 {
        unit *= 1000;
    }
    write!(f, "{}", whole / unit)?;
    while unit > 1 {
        unit /= 1000;
        write!(f, ",{:03}", whole / unit % 1000)?;
    }
    Ok(())
}

/// Held in a `u128`, so an acquisition fee of any `u64` size sums.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sats(u128);

impl Sats {
    pub(crate) const fn whole(sats: u128) -> Self {
        Self(sats)
    }

    #[must_use]
    pub const fn get(self) -> u128 {
        self.0
    }

    /// These sats in bitcoin, such as `0.0005`, with no 0 at the end of a fraction.
    #[must_use]
    pub fn in_bitcoin(self) -> String {
        let sats_per_bitcoin = u128::from(SATS_PER_BITCOIN);
        let (whole, fraction) = (self.0 / sats_per_bitcoin, self.0 % sats_per_bitcoin);
        if fraction == 0 {
            return whole.to_string();
        }
        let bitcoin = format!("{whole}.{fraction:08}");
        bitcoin.trim_end_matches('0').into()
    }

    /// What is left after `spent`, negative when `spent` is more.
    #[must_use]
    pub const fn less(self, spent: Self) -> SignedSats {
        SignedSats(self.0.cast_signed() - spent.0.cast_signed())
    }

    /// That share of these sats, rounded down to a whole sat.
    #[must_use]
    pub fn share(self, share: Percent) -> Self {
        Self(self.0 * u128::from(share.0) / u128::from(ONE_HUNDRED_PERCENT.get()))
    }

    /// These sats times `to` over `of`, rounded down to a whole sat.
    ///
    /// # Panics
    ///
    /// Panics when `of` is 0.
    #[must_use]
    pub const fn cut(self, to: Self, of: Self) -> Self {
        Self(self.0 * to.0 / of.0)
    }

    /// The fiat these sats cost at `rate`, rounded to the nearest whole fiat, with a half rounded
    /// up. `None` when a [`Fiat`] does not hold it.
    #[must_use]
    pub fn fiat_at(self, rate: FiatPerBitcoin) -> Option<Fiat> {
        let sats = u128::from(rate.sats.get());
        let cost = self.0.checked_mul(rate.fiat.get().into())?;
        let half_or_more = cost % sats * 2 >= sats;
        let rounded = cost / sats + u128::from(half_or_more);
        u64::try_from(rounded).ok().map(Fiat)
    }
}

impl From<u64> for Sats {
    fn from(sats: u64) -> Self {
        Self(sats.into())
    }
}

impl fmt::Display for Sats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        with_commas(f, self.0)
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

    /// These sats when they are above 0.
    #[must_use]
    pub fn positive(self) -> Option<Sats> {
        let sats = u128::try_from(self.0).ok();
        sats.filter(|sats| *sats > 0).map(Sats)
    }

    /// What is left after `spent`.
    #[must_use]
    pub const fn less(self, spent: Sats) -> Self {
        Self(self.0 - spent.0.cast_signed())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fiat(u64);

impl Fiat {
    /// The fiat nearest to a decimal text such as `4596084.8`, with a half rounded up. `None` when
    /// the text is not digits with at most one point between digits, or a [`Fiat`] does not hold it.
    #[must_use]
    pub fn nearest_to(decimal: &str) -> Option<Self> {
        let (whole, fraction) = decimal.split_once('.').unwrap_or((decimal, "0"));
        let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
        if !digits(whole) || !digits(fraction) {
            return None;
        }
        let half_or_more = *fraction.as_bytes().first()? >= b'5';
        let whole = whole.parse::<u64>().ok()?;
        whole.checked_add(half_or_more.into()).map(Self)
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The sats this fiat buys at `rate`, rounded down to a whole sat.
    #[must_use]
    pub fn sats_at(self, rate: FiatPerBitcoin) -> Sats {
        let scaled = u128::from(self.0) * u128::from(rate.sats.get());
        Sats(scaled / u128::from(rate.fiat.get()))
    }

    #[must_use]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    /// Whether the sats this fiat buys at `rate`, before they are rounded down to a whole sat, are
    /// at most `sats`.
    #[must_use]
    pub fn buys_at_most(self, rate: FiatPerBitcoin, sats: Sats) -> bool {
        let bought = u128::from(self.0) * u128::from(rate.sats.get());
        let room = sats.0.checked_mul(u128::from(rate.fiat.get()));
        room.is_none_or(|room| bought <= room)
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

    pub(crate) const fn whole(fiat: u64) -> Self {
        let not_zero = "a price and a bitcoin's sats are not zero";
        Self {
            fiat: NonZeroU64::new(fiat).expect(not_zero),
            sats: NonZeroU64::new(SATS_PER_BITCOIN).expect(not_zero),
        }
    }

    /// # Errors
    ///
    /// The fiat is zero.
    pub fn per_bitcoin(fiat: Fiat) -> Result<Self, TryFromIntError> {
        Self::new(fiat, SATS_PER_BITCOIN.into())
    }

    /// The fiat of one bitcoin, when that is a whole amount. It never rounds.
    #[must_use]
    pub fn whole_per_bitcoin(self) -> Option<Fiat> {
        let fiat = u128::from(self.fiat.get()) * u128::from(SATS_PER_BITCOIN);
        let sats = u128::from(self.sats.get());
        let whole = fiat.is_multiple_of(sats).then_some(fiat / sats)?;
        u64::try_from(whole).ok().map(Fiat)
    }

    /// The fiat and the sats this rate was made from.
    #[must_use]
    pub fn ratio(self) -> (Fiat, Sats) {
        (self.fiat.get().into(), self.sats.get().into())
    }

    /// Whether this rate is less fiat per bitcoin than `other`, exactly. Unlike `==`, it compares
    /// values, not the fiat and sats each rate was made from.
    #[must_use]
    pub fn is_below(self, other: Self) -> bool {
        let fiat = |rate: Self| u128::from(rate.fiat.get());
        let sats = |rate: Self| u128::from(rate.sats.get());
        fiat(self) * sats(other) < fiat(other) * sats(self)
    }

    /// Whether this rate is the same fiat per bitcoin as `other`, exactly.
    #[must_use]
    pub fn is_same_rate(self, other: Self) -> bool {
        !self.is_below(other) && !other.is_below(self)
    }

    /// This rate marked up by `premium`, kept exact.
    ///
    /// # Panics
    ///
    /// Panics when a `u64` does not hold the marked-up rate.
    #[must_use]
    pub fn marked_up(self, premium: Percent) -> Self {
        let fits = "a u64 holds a marked-up rate";
        let by = ONE_HUNDRED_PERCENT
            .checked_add(premium.0.into())
            .expect(fits);
        Self {
            fiat: self.fiat.checked_mul(by).expect(fits),
            sats: self.sats.checked_mul(ONE_HUNDRED_PERCENT).expect(fits),
        }
    }

    /// The fiat of one bitcoin, to the nearest whole fiat, with a half rounded up.
    ///
    /// # Panics
    ///
    /// Panics when a [`Fiat`] does not hold it.
    #[must_use]
    pub fn nearest_per_bitcoin(self) -> Fiat {
        let fiat = self.checked_nearest_per_bitcoin();
        fiat.expect("a Fiat holds the fiat of one bitcoin")
    }

    /// The fiat of one bitcoin, to the nearest whole fiat, with a half rounded up. None when a
    /// [`Fiat`] does not hold it.
    #[must_use]
    pub fn checked_nearest_per_bitcoin(self) -> Option<Fiat> {
        Sats::from(SATS_PER_BITCOIN).fiat_at(self)
    }
}

/// A percent, held in hundredths so that 2.5% is exact.
///
/// Its text is a number with at most two decimal places and an optional `%`, as in `3`, `2.5%`,
/// or `2.50%`. It shows as the shortest of those with the `%`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Percent(u32);

impl Percent {
    pub(crate) const fn whole(percent: u32) -> Self {
        Self(percent * 100)
    }

    #[must_use]
    pub const fn hundredths(hundredths: u32) -> Self {
        Self(hundredths)
    }

    #[must_use]
    pub const fn to_hundredths(self) -> u32 {
        self.0
    }

    /// This percent moved by `by`, and 0% when `by` would take it below 0%.
    #[must_use]
    pub const fn saturating_add_signed(self, by: SignedPercent) -> Self {
        Self(self.0.saturating_add_signed(by.0))
    }
}

/// A percent that may be negative, held in hundredths. Only a volume adjustment is one.
///
/// It shows as a [`Percent`] does, after its sign, as in `+3%` or `−0.25%`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SignedPercent(i32);

impl SignedPercent {
    pub(crate) const fn hundredths(hundredths: i32) -> Self {
        Self(hundredths)
    }
}

impl fmt::Display for SignedPercent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            ..0 => "−",
            0 => "",
            1.. => "+",
        })?;
        Percent(self.0.unsigned_abs()).fmt(f)
    }
}

/// A text that is not a [`Percent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAPercent;

impl FromStr for Percent {
    type Err = NotAPercent;

    fn from_str(text: &str) -> Result<Self, NotAPercent> {
        let digits = |part: &str| {
            let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            digits.then(|| part.parse::<u32>().ok()).flatten()
        };
        let number = text.strip_suffix('%').unwrap_or(text);
        let (whole, fraction) = number.split_once('.').unwrap_or((number, "00"));
        let hundredths = match fraction.len() {
            1 => digits(fraction).map(|tenths| tenths * 10),
            2 => digits(fraction),
            _ => None,
        };
        let percent =
            digits(whole).and_then(|whole| whole.checked_mul(100)?.checked_add(hundredths?));
        percent.map(Self).ok_or(NotAPercent)
    }
}

impl fmt::Display for Percent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, hundredths) = (self.0 / 100, self.0 % 100);
        match hundredths {
            0 => write!(f, "{whole}%"),
            _ if hundredths % 10 == 0 => write!(f, "{whole}.{}%", hundredths / 10),
            _ => write!(f, "{whole}.{hundredths:02}%"),
        }
    }
}
