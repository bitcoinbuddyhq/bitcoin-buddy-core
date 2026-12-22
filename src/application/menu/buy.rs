use serde_json::{Value, json};

use super::{
    GO_BACK, NO_PRICE, NOT_ACCEPTED, P1_MAIN_MENU, P1Answer, P1Screen, ScreenText,
    above_maximum_buy, below_default_minimum_buy, is_digit, number, p1_premium, spot_line,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::SpotSource;
use crate::application::currency::examples;
use crate::application::sale::{self, Request, SaleOutcome};
use crate::domain::currency::Currency;
use crate::domain::lot::{LotEventId, LotId};
use crate::domain::money::{Fiat, FiatPerBitcoin};
use crate::domain::pricing::{self, NoSale, Priced};
use crate::domain::sale::{OpenSale, SaleRef, open_sale_of};
use crate::domain::{MainnetAddress, SignalNumber};
use crate::ports::PriceOracle;

const PRICE_ROWS: &str = "\
1. Confirm
2. Change amount
0. Go back";

const NO_SALE_ROWS: &str = "\
2. Change amount
0. Go back";

const PAY_ROWS: &str = "\
1. I've paid
2. Cancel";

const SATS_NOT_AVAILABLE: &str = "Sats are not available for sale now.";

const CANNOT_FILL: &str = "I can't fill this right now. Try a smaller amount, or check back later.";

const NO_FREE_PAYMENT_SLOT: &str = "That amount is no free payment slot. The free ones are:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Screen {
    Amounts,
    OtherAmount,
    Price(Result<PriceShown, NoSale>),
    Address(Priced),
    Pay(Paying),
    Paid(Paying),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PriceShown {
    priced: Priced,
    accepted_address: Option<MainnetAddress>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Paying {
    sale: SaleRef,
    fiat: Fiat,
    account: String,
}

pub(super) fn open(
    number: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<P1Answer<'static>, Error> {
    let now = oracle.now;
    let spot = oracle.spot(write)?;
    let lots = write.lots()?;
    let premium = p1_premium(number, write, &lots, now)?;
    let lots = lots.iter().map(|(_, lot)| lot);
    let minimum = write.default_minimum_buy()?;
    let line = match pricing::price_default_minimum_buy(premium, minimum, spot, lots) {
        Ok(_) => return Ok(shows(Screen::Amounts)),
        Err(NoSale::NoSpot) => NO_PRICE,
        Err(NoSale::BelowBasePrice) => SATS_NOT_AVAILABLE,
        Err(
            why @ (NoSale::BelowDefaultMinimumBuy(_)
            | NoSale::OversizedRequest { .. }
            | NoSale::NoFreePaymentSlot { .. }
            | NoSale::LotNotOpen
            | NoSale::NoMaximumAvailable),
        ) => panic!("the default minimum buy is priced without a lot, not {why:?}"),
    };
    let reply = ScreenText::new(line, P1_MAIN_MENU);
    Ok(P1Answer::replies(Some(P1Screen::Main), reply))
}

pub(super) fn open_sale_screen(
    number: &SignalNumber,
    write: &Write<'_>,
) -> Result<Option<Screen>, Error> {
    let Some(p1) = write.p1_id(number)? else {
        return Ok(None);
    };
    let lots = write.lots()?;
    Ok(open_sale_of(p1, &lots).map(|open| {
        if open.marked_paid {
            Screen::Paid(open.into())
        } else {
            Screen::Pay(open.into())
        }
    }))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        sender: &SignalNumber,
        write: &mut Write<'_>,
        oracle: SpotSource<'_, impl PriceOracle>,
    ) -> Result<P1Answer<'static>, Error> {
        let open = || Some(P1Screen::Buy(self.clone()));
        Ok(match (&self, text) {
            (Self::Amounts, "0") => P1Answer::shows(P1Screen::Main),
            (Self::Amounts, "5") | (Self::Price(Ok(_)), "2") => shows(Self::OtherAmount),
            (Self::Price(Err(why)), "2") if offers_change_amount(why) => shows(Self::OtherAmount),
            (Self::OtherAmount | Self::Price(_), "0") => shows(Self::Amounts),
            (Self::Address(priced), "0") => shows(Self::shown(*priced, None)),
            (Self::Amounts, _) if let Some(fiat) = row(text, write.desk_currency()?) => {
                price(fiat, sender, write, oracle)?
            }
            (Self::OtherAmount, _) if let Some(fiat) = number(text).filter(|&fiat| fiat != 0) => {
                price(fiat.into(), sender, write, oracle)?
            }
            (Self::OtherAmount, _) => {
                let prompt = other_amount(write.desk_currency()?);
                P1Answer::replies(open(), prompt.below(NOT_ACCEPTED))
            }
            (Self::Price(Ok(shown)), "1") => {
                let address = shown.accepted_address.clone();
                confirm(shown.priced, address, sender, write, oracle)?
            }
            (Self::Address(priced), _) => match text.parse() {
                Ok(address) => confirm(*priced, Some(address), sender, write, oracle)?,
                Err(_) => P1Answer::replies(open(), address_prompt().below(NOT_ACCEPTED)),
            },
            (Self::Pay(_), "1") => {
                sale::mark_paid(write, sender, oracle.now)?;
                shows_open_sale_or_main(sender, write)?
            }
            (Self::Pay(_), "2") => match sale::cancel_own_sale(write, sender, oracle.now)? {
                Some(cancelled) => {
                    let fiat = write.desk_currency()?.show(cancelled.fiat);
                    let reply =
                        format!("You cancelled your sale of {fiat}.\ntrade or buy opens the menu");
                    P1Answer::replies(None, ScreenText::new(reply, ""))
                }
                None => shows_open_sale_or_main(sender, write)?,
            },
            _ if is_digit(text) => shows(self.clone()),
            _ => P1Answer::stays(open()),
        })
    }

    const fn shown(priced: Priced, accepted_address: Option<MainnetAddress>) -> Self {
        Self::Price(Ok(PriceShown {
            priced,
            accepted_address,
        }))
    }

    pub(super) fn show(&self, currency: Currency) -> ScreenText {
        match self {
            Self::Amounts => {
                let rows = (1..).zip(currency.buy_amounts()).map(|(row, fiat)| {
                    let fiat = currency.show(fiat);
                    format!("{row}. {fiat}\n")
                });
                let rows = rows.collect::<String>();
                ScreenText::new("", format!("{rows}5. Other amount\n{GO_BACK}"))
            }
            Self::OtherAmount => other_amount(currency),
            Self::Price(Ok(PriceShown { priced, .. })) => {
                let above = format!(
                    "Amount: {}\nYou receive: {} sats\n{}\nYour price: {} per bitcoin\n\
                    Your premium: {}",
                    currency.show(priced.fiat),
                    priced.sats(),
                    spot_line(priced.rate, currency),
                    currency.show(priced.price().nearest_per_bitcoin()),
                    priced.premium,
                );
                ScreenText::new(above, PRICE_ROWS)
            }
            Self::Address(_) => address_prompt(),
            Self::Pay(Paying { fiat, account, .. }) => {
                let above = format!("Pay {} to {account}.", currency.show(*fiat));
                ScreenText::new(above, PAY_ROWS)
            }
            Self::Paid(Paying { fiat, account, .. }) => {
                let fiat = currency.show(*fiat);
                let message = format!(
                    "⏳ Waiting for me to confirm your {fiat} to {account}.\n\n\
                    This may take a few minutes to a few hours. You'll get a message when I \
                    confirm it."
                );
                ScreenText::new(message, "")
            }
            Self::Price(Err(why)) => {
                let line = match why {
                    NoSale::NoSpot => NO_PRICE.to_owned(),
                    NoSale::BelowDefaultMinimumBuy(least) => {
                        below_default_minimum_buy(*least, currency)
                    }
                    NoSale::OversizedRequest { maximum_available }
                        if is_the_maximum_buy(*maximum_available, currency) =>
                    {
                        above_maximum_buy(maximum_available.fiat, currency)
                    }
                    NoSale::OversizedRequest { maximum_available } => format!(
                        "{CANNOT_FILL}\nAvailable now: {} sats, for {}",
                        maximum_available.sats(),
                        currency.show(maximum_available.fiat),
                    ),
                    NoSale::NoFreePaymentSlot { free } => {
                        let free = free
                            .iter()
                            .map(|fiat| format!("\n{}", currency.show(*fiat)));
                        format!("{NO_FREE_PAYMENT_SLOT}{}", free.collect::<String>())
                    }
                    NoSale::BelowBasePrice => SATS_NOT_AVAILABLE.to_owned(),
                    NoSale::LotNotOpen | NoSale::NoMaximumAvailable => CANNOT_FILL.to_owned(),
                };
                let rows = if offers_change_amount(why) {
                    NO_SALE_ROWS
                } else {
                    GO_BACK
                };
                ScreenText::new(line, rows)
            }
        }
    }

    pub(super) fn stored(&self) -> String {
        let mut stored = match self {
            Self::Amounts => return "Buy".to_owned(),
            Self::OtherAmount => return "Buy: Other amount".to_owned(),
            Self::Price(Ok(PriceShown {
                priced,
                accepted_address,
            })) => {
                let mut stored = encode_priced(*priced);
                if let Some(address) = accepted_address {
                    stored["address"] = json!(address.as_str());
                }
                stored
            }
            Self::Address(priced) => {
                let mut stored = encode_priced(*priced);
                stored["screen"] = json!("Buy: address");
                return stored.to_string();
            }
            Self::Pay(paying) => return paying.stored("Buy: pay"),
            Self::Paid(paying) => return paying.stored("Buy: paid"),
            Self::Price(Err(NoSale::NoSpot)) => json!({ "no sale": "no spot" }),
            Self::Price(Err(NoSale::BelowDefaultMinimumBuy(least))) => {
                json!({ "no sale": "below the default minimum buy", "bound": least.get() })
            }
            Self::Price(Err(NoSale::OversizedRequest { maximum_available })) => json!({
                "no sale": "oversized request",
                "maximum available": encode_priced(*maximum_available),
            }),
            Self::Price(Err(NoSale::NoFreePaymentSlot { free })) => json!({
                "no sale": "no free payment slot",
                "free": free.iter().map(|fiat| fiat.get()).collect::<Vec<_>>(),
            }),
            Self::Price(Err(NoSale::BelowBasePrice)) => {
                json!({ "no sale": "below the base price" })
            }
            Self::Price(Err(NoSale::LotNotOpen)) => json!({ "no sale": "no lot is open" }),
            Self::Price(Err(NoSale::NoMaximumAvailable)) => {
                json!({ "no sale": "no maximum available" })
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
        let whole = |value: &Value, key: &str| value.get(key)?.as_u64();
        let small = |key: &str| u32::try_from(whole(&row, key)?).ok();
        let paying = || {
            Some(Paying {
                sale: SaleRef {
                    lot: LotId(small("lot")?),
                    sale: LotEventId(small("sale")?),
                },
                fiat: whole(&row, "fiat")?.into(),
                account: row.get("account")?.as_str()?.to_owned(),
            })
        };
        match row.get("screen")?.as_str()? {
            "Buy: price" => {}
            "Buy: address" => return Some(Self::Address(decode_priced(&row)?)),
            "Buy: pay" => return Some(Self::Pay(paying()?)),
            "Buy: paid" => return Some(Self::Paid(paying()?)),
            _ => return None,
        }
        let shown = match row.get("no sale").map(Value::as_str) {
            None => Ok(PriceShown {
                priced: decode_priced(&row)?,
                accepted_address: match row.get("address") {
                    Some(address) => Some(address.as_str()?.parse().ok()?),
                    None => None,
                },
            }),
            Some(Some("no spot")) => Err(NoSale::NoSpot),
            Some(Some("below the default minimum buy")) => {
                Err(NoSale::BelowDefaultMinimumBuy(whole(&row, "bound")?.into()))
            }
            Some(Some("oversized request")) => Err(NoSale::OversizedRequest {
                maximum_available: decode_priced(row.get("maximum available")?)?,
            }),
            Some(Some("no free payment slot")) => {
                let free = row.get("free")?.as_array()?.iter();
                let free = free.map(|fiat| fiat.as_u64().map(Fiat::from));
                Err(NoSale::NoFreePaymentSlot {
                    free: free.collect::<Option<_>>()?,
                })
            }
            Some(Some("below the base price")) => Err(NoSale::BelowBasePrice),
            Some(Some("no lot is open")) => Err(NoSale::LotNotOpen),
            Some(Some("no maximum available")) => Err(NoSale::NoMaximumAvailable),
            Some(_) => return None,
        };
        Some(Self::Price(shown))
    }
}

impl From<OpenSale<'_>> for Paying {
    fn from(open: OpenSale<'_>) -> Self {
        Self {
            sale: open.sale,
            fiat: open.opened.fiat,
            account: open.fiat_account.to_owned(),
        }
    }
}

impl Paying {
    fn stored(&self, screen: &str) -> String {
        let stored = json!({
            "screen": screen,
            "lot": self.sale.lot.0,
            "sale": self.sale.sale.0,
            "fiat": self.fiat.get(),
            "account": self.account,
        });
        stored.to_string()
    }
}

fn shows(screen: Screen) -> P1Answer<'static> {
    P1Answer::shows(P1Screen::Buy(screen))
}

fn shows_open_sale_or_main(
    sender: &SignalNumber,
    write: &Write<'_>,
) -> Result<P1Answer<'static>, Error> {
    Ok(match open_sale_screen(sender, write)? {
        Some(screen) => shows(screen),
        None => P1Answer::shows(P1Screen::Main),
    })
}

pub(super) fn encode_priced(priced: Priced) -> Value {
    json!({
        "fiat": priced.fiat.get(),
        "premium": priced.premium.to_string(),
        "rate": encode_rate(priced.rate),
    })
}

pub(super) fn decode_priced(row: &Value) -> Option<Priced> {
    Some(Priced {
        fiat: row.get("fiat")?.as_u64()?.into(),
        premium: row.get("premium")?.as_str()?.parse().ok()?,
        rate: decode_rate(row.get("rate")?)?,
    })
}

pub(super) fn encode_rate(rate: FiatPerBitcoin) -> Value {
    let (fiat, sats) = rate.ratio();
    let sats = u64::try_from(sats.get()).expect("a rate's sats fit a u64");
    json!({ "fiat": fiat.get(), "sats": sats })
}

pub(super) fn decode_rate(rate: &Value) -> Option<FiatPerBitcoin> {
    let whole = |key: &str| rate.get(key)?.as_u64();
    FiatPerBitcoin::new(whole("fiat")?.into(), whole("sats")?.into()).ok()
}

fn confirm(
    priced: Priced,
    address: Option<MainnetAddress>,
    sender: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<P1Answer<'static>, Error> {
    let request = Request::AtPrice(priced);
    let outcome = sale::open_sale(write, oracle, sender, request, address.clone())?;
    Ok(match outcome.expect("the menu answers only an active P1") {
        SaleOutcome::Opened { .. } | SaleOutcome::HasOpenSale(_) => {
            let pay = open_sale_screen(sender, write)?;
            shows(pay.expect("a P1 with an open sale has its pay screen"))
        }
        SaleOutcome::AddressNeeded => shows(Screen::Address(priced)),
        SaleOutcome::PriceMoved(moved) => shows(Screen::shown(moved, address)),
        SaleOutcome::NoSale(why) => no_sale_alerting_p2(why, priced.fiat, sender, write)?,
    })
}

fn price(
    fiat: Fiat,
    sender: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<P1Answer<'static>, Error> {
    let now = oracle.now;
    let spot = oracle.spot(write)?;
    let lots = write.lots()?;
    let premium = p1_premium(sender, write, &lots, now)?;
    let minimum = write.default_minimum_buy()?;
    let opening = pricing::opening(premium, fiat, minimum, spot, &lots);
    Ok(match opening {
        Ok(opening) => shows(Screen::shown(opening.priced, None)),
        Err(why) => no_sale_alerting_p2(why, fiat, sender, write)?,
    })
}

/// The screen that says why `fiat` opens no sale, after a notice to P2 when BB can't fill it.
fn no_sale_alerting_p2(
    why: NoSale,
    fiat: Fiat,
    sender: &SignalNumber,
    write: &mut Write<'_>,
) -> Result<P1Answer<'static>, Error> {
    let currency = write.desk_currency()?;
    if let Some(shortage) = shortage(&why, currency)
        && let Some(p2) = write.p2()?
    {
        let p1 = write.p1(sender)?;
        let nickname = p1.expect("the menu answers only an active P1").nickname;
        let fiat = currency.show(fiat);
        let notice = format!(
            "{nickname} wants to buy {fiat}, and {shortage}. Record an open lot in Inventory."
        );
        write.queue(&p2, &notice, None)?;
    }
    Ok(shows(Screen::Price(Err(why))))
}

/// What P2 lacks when BB can't fill an amount, or none when another open lot would not help.
fn shortage(why: &NoSale, currency: Currency) -> Option<&'static str> {
    match why {
        NoSale::LotNotOpen => Some("no lot is open"),
        NoSale::OversizedRequest { maximum_available }
            if is_the_maximum_buy(*maximum_available, currency) =>
        {
            None
        }
        NoSale::OversizedRequest { .. } | NoSale::NoMaximumAvailable => {
            Some("no open lot has room for it")
        }
        NoSale::NoSpot
        | NoSale::BelowDefaultMinimumBuy(_)
        | NoSale::NoFreePaymentSlot { .. }
        | NoSale::BelowBasePrice => None,
    }
}

/// Whether the maximum buy, and not what the open lots have left, bounds the maximum available.
fn is_the_maximum_buy(maximum_available: Priced, currency: Currency) -> bool {
    maximum_available.fiat == currency.maximum_buy()
}

fn other_amount(currency: Currency) -> ScreenText {
    let like = examples(currency).fiat_amount;
    ScreenText::new(format!("Enter the amount, like {like}."), GO_BACK)
}

pub(super) fn address_prompt() -> ScreenText {
    ScreenText::new("Enter your bitcoin address.", GO_BACK)
}

const fn offers_change_amount(why: &NoSale) -> bool {
    !matches!(why, NoSale::BelowBasePrice)
}

fn row(text: &str, currency: Currency) -> Option<Fiat> {
    let mut rows = (1..).zip(currency.buy_amounts());
    rows.find_map(|(row, fiat)| (text == row.to_string()).then_some(fiat))
}
