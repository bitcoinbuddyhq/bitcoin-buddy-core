use serde_json::{Value, json};

use super::buy::{self, address_prompt, decode_priced, decode_rate, encode_priced, encode_rate};
use super::{NOT_ACCEPTED, P1Answer, P1Screen, ScreenText, is_digit, priced_line, row};
use crate::adapters::sqlite::{Error, Write, decode_file, encode_file};
use crate::application::sale::{self, AcceptanceOutcome};
use crate::domain::currency::Currency;
use crate::domain::fiat_account::FiatAccountId;
use crate::domain::lot::{LotId, NoAcceptance, Screenshot, Time};
use crate::domain::money::FiatPerBitcoin;
use crate::domain::pricing::Priced;
use crate::domain::{File, MainnetAddress, SignalNumber};

const ROWS: &str = "\
1. Accept
0. Back";

const BACK: &str = "trade or buy opens the menu";

const DOES_NOT_FIT: &str = "The fiat or the sats do not fit.";

const PAYMENT_SLOT_TAKEN: &str = "That payment slot is taken.";

const CLOSED_AT_LOSS: &str = "The lot is closed at a loss.";

const OFFER_EXPIRED: &str = "The offer has expired.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Screen {
    step: Step,
    lot: LotId,
    base_price: FiatPerBitcoin,
    offered: Offered,
    screenshot: Screenshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::application) enum Offered {
    DefaultTradeAmount(Priced),
    PaymentSlots(Vec<(FiatAccountId, Priced)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Offer,
    Address(Option<FiatAccountId>),
}

impl Offered {
    fn rows(&self) -> Vec<(Option<FiatAccountId>, Priced)> {
        match self {
            Self::DefaultTradeAmount(priced) => vec![(None, *priced)],
            Self::PaymentSlots(slots) => {
                let slots = slots.iter();
                slots.map(|(slot, priced)| (Some(*slot), *priced)).collect()
            }
        }
    }
}

impl Screen {
    pub(super) const fn new(
        lot: LotId,
        base_price: FiatPerBitcoin,
        offered: Offered,
        screenshot: Screenshot,
    ) -> Self {
        Self {
            step: Step::Offer,
            lot,
            base_price,
            offered,
            screenshot,
        }
    }

    pub(super) const fn lot(&self) -> LotId {
        self.lot
    }

    pub(super) fn priced(&self, payment_slot: Option<FiatAccountId>) -> Option<Priced> {
        let mut rows = self.offered.rows().into_iter();
        rows.find_map(|(slot, priced)| (slot == payment_slot).then_some(priced))
    }

    pub(super) const fn is_at_the_address_prompt(&self) -> bool {
        matches!(self.step, Step::Address(_))
    }

    pub(super) const fn file(&self) -> Option<&File> {
        match self.step {
            Step::Offer => Some(self.screenshot.file()),
            Step::Address(_) => None,
        }
    }

    pub(super) fn show(&self, currency: Currency) -> ScreenText {
        if self.is_at_the_address_prompt() {
            return address_prompt();
        }
        let line =
            |priced: &Priced| priced_line(priced.fiat, priced.sats(), priced.price(), currency);
        let base_price = currency.show(self.base_price.nearest_per_bitcoin());
        let base_price = format!("Base price: {base_price} per bitcoin");
        match &self.offered {
            Offered::DefaultTradeAmount(priced) => {
                ScreenText::new(format!("{}\n{base_price}", line(priced)), ROWS)
            }
            Offered::PaymentSlots(slots) => {
                let rows = (1..).zip(slots);
                let rows = rows.map(|(row, (_, priced))| format!("{row}. {}\n", line(priced)));
                ScreenText::new(base_price, rows.collect::<String>() + "0. Back")
            }
        }
    }

    pub(super) fn stored(&self) -> String {
        let mut stored = match &self.offered {
            Offered::DefaultTradeAmount(priced) => encode_priced(*priced),
            Offered::PaymentSlots(slots) => {
                let slots = slots.iter().map(|(slot, priced)| {
                    let mut stored = encode_priced(*priced);
                    stored["fiat account"] = json!(slot.0);
                    stored
                });
                json!({ "payment slots": slots.collect::<Vec<_>>() })
            }
        };
        stored["screen"] = json!(match self.step {
            Step::Offer => "Offer",
            Step::Address(_) => "Offer: address",
        });
        if let Step::Address(Some(slot)) = self.step {
            stored["payment slot"] = json!(slot.0);
        }
        stored["lot"] = json!(self.lot.0);
        stored["base price"] = encode_rate(self.base_price);
        stored["screenshot"] = encode_file(self.screenshot.file());
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Value = serde_json::from_str(stored).ok()?;
        let slot = |id: &Value| Some(FiatAccountId(u32::try_from(id.as_u64()?).ok()?));
        let step = match row.get("screen")?.as_str()? {
            "Offer" => Step::Offer,
            "Offer: address" => Step::Address(match row.get("payment slot") {
                Some(id) => Some(slot(id)?),
                None => None,
            }),
            _ => return None,
        };
        let offered = match row.get("payment slots") {
            None => Offered::DefaultTradeAmount(decode_priced(&row)?),
            Some(slots) => {
                let slots = slots.as_array()?.iter();
                let slots =
                    slots.map(|row| Some((slot(row.get("fiat account")?)?, decode_priced(row)?)));
                Offered::PaymentSlots(slots.collect::<Option<_>>()?)
            }
        };
        Some(Self {
            step,
            lot: LotId(u32::try_from(row.get("lot")?.as_u64()?).ok()?),
            base_price: decode_rate(row.get("base price")?)?,
            offered,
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
            (Step::Offer, "0") => P1Answer::replies(None, ScreenText::new(BACK, "")),
            (Step::Offer, _) if let Some((slot, _)) = row(&self.offered.rows(), text) => {
                self.accept(*slot, None, sender, write, now)?
            }
            (Step::Address(_), "0") => P1Answer::shows(P1Screen::Offer(self.at(Step::Offer))),
            (Step::Address(slot), _) => match text.parse() {
                Ok(address) => self.accept(slot, Some(address), sender, write, now)?,
                Err(_) => self.repeats_below(NOT_ACCEPTED, write)?,
            },
            (Step::Offer, _) if is_digit(text) => P1Answer::shows(P1Screen::Offer(self)),
            (Step::Offer, _) => P1Answer::stays(Some(P1Screen::Offer(self))),
        })
    }

    fn accept(
        self,
        payment_slot: Option<FiatAccountId>,
        address: Option<MainnetAddress>,
        sender: &SignalNumber,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<P1Answer<'static>, Error> {
        let outcome = sale::accept_offer(write, sender, payment_slot, address, now)?;
        Ok(match outcome.expect("the menu answers only an active P1") {
            AcceptanceOutcome::Opened(_) | AcceptanceOutcome::HasOpenSale(_) => {
                let pay = buy::open_sale_screen(sender, write)?;
                let pay = pay.expect("a P1 with an open sale has its pay screen");
                P1Answer::shows(P1Screen::Buy(pay))
            }
            AcceptanceOutcome::AddressNeeded => {
                P1Answer::shows(P1Screen::Offer(self.at(Step::Address(payment_slot))))
            }
            AcceptanceOutcome::NoOffer => panic!("this screen is the offer"),
            AcceptanceOutcome::NoSale(why) => {
                let line = match why {
                    NoAcceptance::DoesNotFit => DOES_NOT_FIT,
                    NoAcceptance::PaymentSlotTaken => PAYMENT_SLOT_TAKEN,
                    NoAcceptance::ClosedAtLoss => CLOSED_AT_LOSS,
                    NoAcceptance::OfferExpired => OFFER_EXPIRED,
                };
                self.at(Step::Offer).repeats_below(line, write)?
            }
        })
    }

    fn at(self, step: Step) -> Self {
        Self { step, ..self }
    }

    fn repeats_below(self, line: &str, write: &Write<'_>) -> Result<P1Answer<'static>, Error> {
        let reply = self.show(write.desk_currency()?).below(line);
        Ok(P1Answer::replies(Some(P1Screen::Offer(self)), reply))
    }
}
