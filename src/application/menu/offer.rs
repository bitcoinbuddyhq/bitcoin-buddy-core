use serde_json::{Value, json};

use super::buy::{self, ADDRESS_PROMPT, decode_priced, decode_rate, encode_priced, encode_rate};
use super::{NOT_ACCEPTED, P1Answer, P1Screen, is_digit, priced_line, to_be_implemented};
use crate::adapters::sqlite::{Error, Write, decode_file, encode_file};
use crate::application::sale::{self, AcceptOutcome, Offer};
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
    lot: LotId,
    base_price: FiatPerBitcoin,
    priced: Priced,
    screenshot: Screenshot,
    step: Step,
}

/// The offer itself, or its address prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Offer,
    Address,
}

impl Step {
    const fn stored(self) -> &'static str {
        match self {
            Self::Offer => "Offer",
            Self::Address => "Offer: address",
        }
    }
}

impl Screen {
    pub(super) const fn new(
        lot: LotId,
        base_price: FiatPerBitcoin,
        priced: Priced,
        screenshot: Screenshot,
    ) -> Self {
        Self {
            lot,
            base_price,
            priced,
            screenshot,
            step: Step::Offer,
        }
    }

    /// The offer this screen holds, on its offer or its address prompt.
    pub(super) const fn offer(&self) -> Offer {
        Offer {
            lot: self.lot,
            priced: self.priced,
        }
    }

    /// The screenshot, which the offer shows and its address prompt does not.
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
                priced_line(self.priced),
                Rupees(self.base_price.nearest_per_bitcoin()),
            ),
            Step::Address => ADDRESS_PROMPT.to_owned(),
        }
    }

    pub(super) fn stored(&self) -> String {
        let mut stored = encode_priced(self.priced);
        stored["screen"] = json!(self.step.stored());
        stored["lot"] = json!(self.lot.0);
        stored["base price"] = encode_rate(self.base_price);
        stored["screenshot"] = encode_file(self.screenshot.file());
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let row: Value = serde_json::from_str(stored).ok()?;
        let step = [Step::Offer, Step::Address]
            .into_iter()
            .find(|step| row.get("screen").and_then(Value::as_str) == Some(step.stored()))?;
        Some(Self {
            lot: LotId(u32::try_from(row.get("lot")?.as_u64()?).ok()?),
            base_price: decode_rate(row.get("base price")?)?,
            priced: decode_priced(&row)?,
            screenshot: Screenshot::try_from(&decode_file(row.get("screenshot")?)?).ok()?,
            step,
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
            (Step::Offer, _) if is_digit(text) => shows(self),
            (Step::Offer, _) => P1Answer::stays(Some(P1Screen::Offer(self))),
            (Step::Address, "0") => shows(self.at(Step::Offer)),
            (Step::Address, _) => {
                if let Ok(address) = text.parse() {
                    self.accept(Some(address), sender, write, now)?
                } else {
                    let reply = format!("{NOT_ACCEPTED}\n{ADDRESS_PROMPT}");
                    P1Answer::replies(Some(P1Screen::Offer(self)), reply)
                }
            }
        })
    }

    fn accept(
        self,
        destination: Option<MainnetAddress>,
        sender: &SignalNumber,
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<P1Answer<'static>, Error> {
        let outcome = sale::accept_offer(write, sender, self.offer(), destination, now)?;
        Ok(match outcome.expect("the menu answers only an active P1") {
            AcceptOutcome::Opened { .. } | AcceptOutcome::HasOpenSale(_) => {
                let pay = buy::open_sale_screen(sender, write)?;
                P1Answer::shows(P1Screen::Buy(
                    pay.expect("a P1 with an open sale has its pay screen"),
                ))
            }
            AcceptOutcome::AddressNeeded => shows(self.at(Step::Address)),
            AcceptOutcome::NoAcceptance(NoAcceptance::DoesNotFit) => {
                let offer = self.at(Step::Offer);
                let reply = format!("{DOES_NOT_FIT}\n{}", offer.show());
                P1Answer::replies(Some(P1Screen::Offer(offer)), reply)
            }
            AcceptOutcome::NoAcceptance(NoAcceptance::Expired | NoAcceptance::ClosedAtLoss) => {
                let offer = self.at(Step::Offer);
                let reply = to_be_implemented(&offer.show());
                P1Answer::replies(Some(P1Screen::Offer(offer)), reply)
            }
        })
    }

    fn at(self, step: Step) -> Self {
        Self { step, ..self }
    }
}

fn shows(screen: Screen) -> P1Answer<'static> {
    P1Answer::shows(P1Screen::Offer(screen))
}
