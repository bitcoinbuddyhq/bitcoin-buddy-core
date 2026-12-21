//! The desk currency, and each figure that differs with it.

use alloc::string::ToString;
use core::fmt;

use crate::money::{Fiat, FiatPerBitcoin, with_commas};

/// The fiat every fiat amount and fiat-per-bitcoin rate on the desk is in. Rupees until P2 picks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Currency {
    #[default]
    Rupees,
    Dollars,
}

/// The figures that differ with the desk currency, in whole fiat.
#[derive(Debug)]
struct Figures {
    lowest_default_minimum_buy: u64,
    maximum_buy: u64,
    buy_amounts: [u64; 4],
    /// Where the volume adjustments +1%, 0, and −0.25% start, and the last trailing buy volume
    /// that is −0.25%.
    volume_adjustment_bounds: [u64; 4],
    lowest_price: FiatPerBitcoin,
    highest_price: FiatPerBitcoin,
}

const RUPEES: Figures = Figures {
    lowest_default_minimum_buy: 1_000,
    maximum_buy: 50_000,
    buy_amounts: [2_500, 5_000, 10_000, 25_000],
    volume_adjustment_bounds: [5_000, 10_000, 25_000, 50_000],
    lowest_price: FiatPerBitcoin::whole(100_000),
    highest_price: FiatPerBitcoin::whole(100_000_000),
};

const DOLLARS: Figures = Figures {
    lowest_default_minimum_buy: 20,
    maximum_buy: 1_000,
    buy_amounts: [50, 100, 200, 500],
    volume_adjustment_bounds: [100, 200, 500, 1_000],
    lowest_price: FiatPerBitcoin::whole(1_000),
    highest_price: FiatPerBitcoin::whole(10_000_000),
};

impl Currency {
    const fn figures(self) -> &'static Figures {
        match self {
            Self::Rupees => &RUPEES,
            Self::Dollars => &DOLLARS,
        }
    }

    /// The default minimum buy before P2 sets it, and the least P2 can set it to.
    #[must_use]
    pub fn lowest_default_minimum_buy(self) -> Fiat {
        self.figures().lowest_default_minimum_buy.into()
    }

    /// The largest fiat amount of one sale.
    #[must_use]
    pub fn maximum_buy(self) -> Fiat {
        self.figures().maximum_buy.into()
    }

    /// The fiat amounts of Buy `1` to `4`.
    #[must_use]
    pub fn buy_amounts(self) -> [Fiat; 4] {
        self.figures().buy_amounts.map(Fiat::from)
    }

    pub(crate) fn volume_adjustment_bounds(self) -> [Fiat; 4] {
        self.figures().volume_adjustment_bounds.map(Fiat::from)
    }

    /// The lowest price per bitcoin Record a lot and spot take.
    #[must_use]
    pub const fn lowest_price(self) -> FiatPerBitcoin {
        self.figures().lowest_price
    }

    /// The highest price per bitcoin Record a lot and spot take.
    #[must_use]
    pub const fn highest_price(self) -> FiatPerBitcoin {
        self.figures().highest_price
    }

    /// Whether Record a lot and spot take `price`.
    #[must_use]
    pub fn takes_price(self, price: FiatPerBitcoin) -> bool {
        !price.is_below(self.lowest_price()) && !self.highest_price().is_below(price)
    }

    /// `fiat` as a message shows it.
    #[must_use]
    pub const fn show(self, fiat: Fiat) -> Shown {
        Shown {
            currency: self,
            fiat,
        }
    }
}

/// A fiat amount as `Rs.` and Indian grouping, which groups the last three digits and then every
/// two above them, or as `$` and thousands grouping.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    currency: Currency,
    fiat: Fiat,
}

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.currency {
            Currency::Rupees => {
                let digits = self.fiat.get().to_string();
                f.write_str("Rs. ")?;
                for (nth, digit) in digits.chars().enumerate() {
                    let left = digits.len() - nth;
                    if nth > 0 && left >= 3 && left % 2 == 1 {
                        f.write_str(",")?;
                    }
                    write!(f, "{digit}")?;
                }
                Ok(())
            }
            Currency::Dollars => {
                f.write_str("$")?;
                with_commas(f, self.fiat.get().into())
            }
        }
    }
}
