use serde_json::{Value, json};

use super::buy::{self, ADDRESS_PROMPT, decode_priced, decode_rate, encode_priced, encode_rate};
use super::{NOT_ACCEPTED, P1Answer, P1Screen, TO_BE_IMPLEMENTED, is_digit, priced_line};
use crate::adapters::sqlite::{Error, Write, decode_file, encode_file};
use crate::application::sale::{self, AcceptanceOutcome};
use crate::domain::lot::{LotId, NoAcceptance, Screenshot, Time};
use crate::domain::money::{FiatPerBitcoin, Rupees};
use crate::domain::pricing::Priced;
use crate::domain::{File, MainnetAddress, SignalNumber};

const ROWS: &str = "\
1. Accept
0. Back";

const BACK: &str = "trade or buy opens the menu";

const DOES_NOT_FIT: &str = "The fiat or the sats do not fit.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Screen {
    step: Step,
    lot: LotId,
    base_price: FiatPerBitcoin,
    priced: Priced,
    screenshot: Screenshot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Offer,
    Address,
}

impl Screen {
    pub(super) const fn new(
        lot: LotId,
        base_price: FiatPerBitcoin,
        priced: Priced,
        screenshot: Screenshot,
    ) -> Self {
        Self {
            step: Step::Offer,
            lot,
            base_price,
            priced,
            screenshot,
        }
    }

    pub(super) const fn lot_and_priced(&self) -> (LotId, Priced) {
        (self.lot, self.priced)
    }

    pub(super) const fn is_at_the_address_prompt(&self) -> bool {
        matches!(self.step, Step::Address)
    }

    pub(super) const fn file(&self) -> Option<&File> {
        match self.step {
            Step::Offer => Some(self.screenshot.file()),
            Step::Address => None,
        }
    }

    pub(super) fn show(&self) -> String {
        match self.step {
            Step::Offer => format!(
                "{}\nBase price: {} per bitcoin\n{ROWS}",
                priced_line(self.priced.fiat, self.priced.sats(), self.priced.price),
                Rupees(self.base_price.nearest_per_bitcoin()),
            ),
            Step::Address => ADDRESS_PROMPT.to_owned(),
        }
    }

    pub(super) fn stored(&self) -> String {
        let mut stored = encode_priced(self.priced);
        stored["screen"] = json!(match self.step {
            Step::Offer => "Offer",
            Step::Address => "Offer: address",
        });
        stored["lot"] = json!(self.lot.0);
        stored["base price"] = encode_rate(self.base_price);
        stored["screenshot"] = encode_file(self.screenshot.file());
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Value = serde_json::from_str(stored).ok()?;
        let step = match row.get("screen")?.as_str()? {
            "Offer" => Step::Offer,
            "Offer: address" => Step::Address,
            _ => return None,
        };
        Some(Self {
            step,
            lot: LotId(u32::try_from(row.get("lot")?.as_u64()?).ok()?),
            base_price: decode_rate(row.get("base price")?)?,
            priced: decode_priced(&row)?,
            screenshot: Screenshot::try_from(&decode_file(row.get("screenshot")?)?).ok()?,
        })
    }

    pub(super) fn answer(
        self,
        text: &str,
        sender: &SignalNumber,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<P1Answer<'static>, Error> {
        Ok(match (self.step, text) {
            (Step::Offer, "0") => P1Answer::replies(None, BACK),
            (Step::Offer, "1") => self.accept(None, sender, write, now)?,
            (Step::Address, "0") => P1Answer::shows(P1Screen::Offer(self.at(Step::Offer))),
            (Step::Address, _) => match text.parse() {
                Ok(address) => self.accept(Some(address), sender, write, now)?,
                Err(_) => self.repeats_below(NOT_ACCEPTED),
            },
            (Step::Offer, _) if is_digit(text) => P1Answer::shows(P1Screen::Offer(self)),
            (Step::Offer, _) => P1Answer::stays(Some(P1Screen::Offer(self))),
        })
    }

    fn accept(
        self,
        address: Option<MainnetAddress>,
        sender: &SignalNumber,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<P1Answer<'static>, Error> {
        let outcome = sale::accept_offer(write, sender, address, now)?;
        Ok(match outcome.expect("the menu answers only an active P1") {
            AcceptanceOutcome::Opened(_) | AcceptanceOutcome::HasOpenSale(_) => {
                let pay = buy::open_sale_screen(sender, write)?;
                let pay = pay.expect("a P1 with an open sale has its pay screen");
                P1Answer::shows(P1Screen::Buy(pay))
            }
            AcceptanceOutcome::AddressNeeded => {
                P1Answer::shows(P1Screen::Offer(self.at(Step::Address)))
            }
            AcceptanceOutcome::NoOffer => panic!("this screen is the offer"),
            AcceptanceOutcome::NoSale(why) => self.at(Step::Offer).repeats_below(match why {
                NoAcceptance::DoesNotFit => DOES_NOT_FIT,
                NoAcceptance::OfferExpired | NoAcceptance::ClosedAtLoss => TO_BE_IMPLEMENTED,
            }),
        })
    }

    fn at(self, step: Step) -> Self {
        Self { step, ..self }
    }

    fn repeats_below(self, line: &str) -> P1Answer<'static> {
        let reply = format!("{line}\n{}", self.show());
        P1Answer::replies(Some(P1Screen::Offer(self)), reply)
    }
}
