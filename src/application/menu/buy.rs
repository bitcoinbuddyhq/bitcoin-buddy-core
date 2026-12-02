use serde_json::{Value, json};

use super::{
    NO_PRICE, NOT_ACCEPTED, P1_MAIN_MENU, P1Answer, P1Screen, above_maximum_buy,
    below_default_minimum_buy, is_digit, number, to_be_implemented,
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

const GO_BACK: &str = "0. Go back";

const SATS_NOT_AVAILABLE: &str = "Sats are not available for sale now.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Screen {
    Amounts,
    OtherAmount,
    Price(Result<Priced, NoSale>),
}

/// Buy, or why no amount opens a sale then the P1 main menu. None for a sender that is no P1.
pub(super) fn open(
    number: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<Option<P1Answer<'static>>, Error> {
    let Some(p1) = write.p1(number)? else {
        return Ok(None);
    };
    let spot = oracle.spot(write)?;
    let lots = write.lots()?;
    let lots = lots.iter().map(|(_, lot)| lot);
    let line = match pricing::price_default_minimum_buy(p1.base_premium, spot, lots) {
        Ok(_) => return Ok(Some(P1Answer::shows(P1Screen::Buy(Screen::Amounts)))),
        Err(NoSale::NoSpot) => NO_PRICE,
        Err(NoSale::BelowBasePrice) => SATS_NOT_AVAILABLE,
        Err(why @ (NoSale::BelowDefaultMinimumBuy(_) | NoSale::AboveMaximumBuy(_))) => {
            panic!("the default minimum buy breaks no buy bound, not {why:?}")
        }
    };
    let reply = format!("{line}\n{P1_MAIN_MENU}");
    Ok(Some(P1Answer::replies(Some(P1Screen::Main), reply)))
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
            (Self::Amounts, "5") | (Self::Price(Ok(_)), "2") => shows(Self::OtherAmount),
            (Self::Price(Err(why)), "2") if offers_change_amount(why) => shows(Self::OtherAmount),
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
                    NoSale::BelowBasePrice => SATS_NOT_AVAILABLE.to_owned(),
                };
                let rows = if offers_change_amount(why) {
                    NO_SALE_ROWS
                } else {
                    GO_BACK
                };
                format!("{line}\n{rows}")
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
            Self::Price(Err(NoSale::BelowBasePrice)) => {
                json!({ "no sale": "below the base price" })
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
            Some(Some("below the base price")) => Err(NoSale::BelowBasePrice),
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
    let lots = write.lots()?;
    let priced = pricing::price_sale(p1.base_premium, fiat, spot, lots.iter().map(|(_, lot)| lot));
    Ok(P1Answer::shows(P1Screen::Buy(Screen::Price(priced))))
}

const fn offers_change_amount(why: NoSale) -> bool {
    !matches!(why, NoSale::BelowBasePrice)
}

fn row(text: &str) -> Option<Fiat> {
    let mut rows = (1..).zip(AMOUNTS);
    rows.find_map(|(row, fiat)| (text == row.to_string()).then(|| Fiat::from(fiat)))
}
