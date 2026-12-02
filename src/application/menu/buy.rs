use serde_json::{Value, json};

use super::{
    NO_PRICE, NOT_ACCEPTED, P1Answer, P1Screen, above_maximum_buy, below_default_minimum_buy,
    is_digit, number, to_be_implemented,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::SpotSource;
use crate::domain::SignalNumber;
use crate::domain::money::{Fiat, FiatPerBitcoin, Rupees};
use crate::domain::pricing::{self, NoSale, Priced};
use crate::ports::PriceOracle;

const AMOUNTS: [u64; 4] = [2_500, 5_000, 10_000, 25_000];

const OTHER_AMOUNT: &str = "\
Enter the amount, like 10,000.
0. Go back";

const PRICE_ROWS: &str = "\
1. Confirm
2. Change amount
0. Go back";

const NO_SALE_ROWS: &str = "\
2. Change amount
0. Go back";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Screen {
    Amounts,
    OtherAmount,
    Price(Result<Priced, NoSale>),
}

pub(super) fn open(number: &SignalNumber, write: &Write<'_>) -> Result<Option<Screen>, Error> {
    Ok(write.p1(number)?.map(|_| Screen::Amounts))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        sender: &SignalNumber,
        write: &mut Write<'_>,
        oracle: SpotSource<'_, impl PriceOracle>,
    ) -> Result<P1Answer<'static>, Error> {
        let shows = |screen| P1Answer::shows(P1Screen::Buy(screen));
        let open = Some(P1Screen::Buy(self));
        Ok(match (self, text) {
            (Self::Amounts, "0") => P1Answer::shows(P1Screen::Main),
            (Self::Amounts, "5") | (Self::Price(_), "2") => shows(Self::OtherAmount),
            (Self::OtherAmount | Self::Price(_), "0") => shows(Self::Amounts),
            (Self::Amounts, _) if let Some(fiat) = row(text) => price(fiat, sender, write, oracle)?,
            (Self::OtherAmount, _) => match number(text).filter(|&fiat| fiat != 0) {
                Some(fiat) => price(fiat.into(), sender, write, oracle)?,
                None => P1Answer::replies(open, format!("{NOT_ACCEPTED}\n{OTHER_AMOUNT}")),
            },
            (Self::Price(Ok(_)), "1") => P1Answer::replies(open, to_be_implemented(&self.show())),
            _ if is_digit(text) => shows(self),
            _ => P1Answer::stays(open),
        })
    }

    pub(super) fn show(self) -> String {
        match self {
            Self::Amounts => {
                let rows = (1..).zip(AMOUNTS).map(|(row, fiat)| {
                    let fiat = Rupees(Fiat::from(fiat));
                    format!("{row}. {fiat}\n")
                });
                format!("{}5. Other amount\n0. Go back", rows.collect::<String>())
            }
            Self::OtherAmount => OTHER_AMOUNT.to_owned(),
            Self::Price(Ok(priced)) => format!(
                "{} — {} sats at {} per bitcoin\nYour premium: {}\n{PRICE_ROWS}",
                Rupees(priced.fiat),
                priced.sats(),
                Rupees(priced.price.nearest_per_bitcoin()),
                priced.premium,
            ),
            Self::Price(Err(why)) => {
                let line = match why {
                    NoSale::NoSpot => NO_PRICE.to_owned(),
                    NoSale::BelowDefaultMinimumBuy(least) => below_default_minimum_buy(least),
                    NoSale::AboveMaximumBuy(most) => above_maximum_buy(most),
                };
                format!("{line}\n{NO_SALE_ROWS}")
            }
        }
    }

    pub(super) fn stored(self) -> String {
        let mut stored = match self {
            Self::Amounts => return "Buy".to_owned(),
            Self::OtherAmount => return "Buy: Other amount".to_owned(),
            Self::Price(Ok(priced)) => {
                let (fiat, sats) = priced.price.ratio();
                let sats = u64::try_from(sats.get()).expect("a rate's sats fit a u64");
                json!({
                    "fiat": priced.fiat.get(),
                    "premium": priced.premium.to_string(),
                    "price": { "fiat": fiat.get(), "sats": sats },
                })
            }
            Self::Price(Err(NoSale::NoSpot)) => json!({ "no sale": "no spot" }),
            Self::Price(Err(NoSale::BelowDefaultMinimumBuy(least))) => {
                json!({ "no sale": "below the default minimum buy", "bound": least.get() })
            }
            Self::Price(Err(NoSale::AboveMaximumBuy(most))) => {
                json!({ "no sale": "above the maximum buy", "bound": most.get() })
            }
        };
        stored["screen"] = json!("Buy: price");
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        match stored {
            "Buy" => return Some(Self::Amounts),
            "Buy: Other amount" => return Some(Self::OtherAmount),
            _ => {}
        }
        let row: Value = serde_json::from_str(stored).ok()?;
        if row.get("screen")?.as_str()? != "Buy: price" {
            return None;
        }
        let whole = |value: &Value, key: &str| value.get(key)?.as_u64();
        let priced = match row.get("no sale").map(Value::as_str) {
            None => {
                let price = row.get("price")?;
                let (fiat, sats) = (whole(price, "fiat")?, whole(price, "sats")?);
                Ok(Priced {
                    fiat: whole(&row, "fiat")?.into(),
                    premium: row.get("premium")?.as_str()?.parse().ok()?,
                    price: FiatPerBitcoin::new(fiat.into(), sats.into()).ok()?,
                })
            }
            Some(Some("no spot")) => Err(NoSale::NoSpot),
            Some(Some("below the default minimum buy")) => {
                Err(NoSale::BelowDefaultMinimumBuy(whole(&row, "bound")?.into()))
            }
            Some(Some("above the maximum buy")) => {
                Err(NoSale::AboveMaximumBuy(whole(&row, "bound")?.into()))
            }
            Some(_) => return None,
        };
        Some(Self::Price(priced))
    }
}

fn price(
    fiat: Fiat,
    sender: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<P1Answer<'static>, Error> {
    let p1 = write.p1(sender)?.expect("only a P1 opens Buy");
    let spot = oracle.spot(write)?;
    let priced = pricing::price_sale(p1.base_premium, fiat, spot);
    Ok(P1Answer::shows(P1Screen::Buy(Screen::Price(priced))))
}

fn row(text: &str) -> Option<Fiat> {
    let mut rows = (1..).zip(AMOUNTS);
    rows.find_map(|(row, fiat)| (text == row.to_string()).then(|| Fiat::from(fiat)))
}
