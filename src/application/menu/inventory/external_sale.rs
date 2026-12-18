use serde_json::{Map, Value, json};

use super::super::number;
use crate::domain::fiat_account::FiatAccountId;
use crate::domain::lot::{ExternalSale, Lot, LotId, Sending};
use crate::domain::money::{Fiat, Rupees, Sats};

const NOTE_MENU: &str = "\
Add a note? You can skip it.
1. Enter
2. Skip
0. Go back";

const SEND_MENU: &str = "\
Send the sats now or later?
1. Send now (To a recipient address, in the next payout batch)
2. Send later (With the custody-reserve payout)
0. Go back";

/// One external sale P2 is entering on one lot. Each step holds the values entered before it.
#[derive(Debug)]
pub(super) enum Step {
    Sats,
    Fiat(Sats),
    NoteMenu(Figures),
    Note(Figures),
    SendMenu(Noted),
    Recipient(Noted),
    /// The lot event Confirm records.
    Confirm(ExternalSale),
}

/// Sats and fiat, each above 0, so the confirm has a price.
#[derive(Debug)]
pub(super) struct Figures {
    sats: Sats,
    fiat: Fiat,
}

#[derive(Debug)]
pub(super) struct Noted {
    figures: Figures,
    note: Option<String>,
}

pub(super) enum Next {
    /// Back from the sats prompt to the lot's screen.
    Lot,
    Step(Step),
    Rejected(Step, Rejection),
    Record(ExternalSale),
}

pub(super) enum Rejection {
    NotAccepted,
    /// The lot does not take that fiat for those sats.
    DoesNotFit,
}

impl Noted {
    fn sale(self, send: Sending) -> ExternalSale {
        ExternalSale {
            fiat_account: FiatAccountId(0),
            fiat: self.figures.fiat,
            sats: self.figures.sats,
            send,
            note: self.note,
        }
    }
}

impl Step {
    pub(super) fn answer(self, text: &str, lot: &Lot) -> Next {
        Next::Step(match (self, text) {
            (Self::Sats, "0") => return Next::Lot,
            (Self::Sats, _) => match above_0(number(text)) {
                Some(sats) => Self::Fiat(sats.into()),
                None => return Next::Rejected(Self::Sats, Rejection::NotAccepted),
            },
            (Self::Fiat(_), "0") => Self::Sats,
            (Self::Fiat(sats), _) => match above_0(number(text)).map(Fiat::from) {
                Some(fiat) if lot.takes_external_sale(FiatAccountId(0), fiat, sats) => {
                    Self::NoteMenu(Figures { sats, fiat })
                }
                Some(_) => return Next::Rejected(Self::Fiat(sats), Rejection::DoesNotFit),
                None => return Next::Rejected(Self::Fiat(sats), Rejection::NotAccepted),
            },
            (Self::NoteMenu(figures), "0") => Self::Fiat(figures.sats),
            (Self::NoteMenu(figures), "1") => Self::Note(figures),
            (Self::NoteMenu(figures), "2") => Self::SendMenu(Noted {
                figures,
                note: None,
            }),
            (Self::NoteMenu(figures), _) | (Self::Note(figures), "0") => Self::NoteMenu(figures),
            (Self::Note(figures), "") => {
                return Next::Rejected(Self::Note(figures), Rejection::NotAccepted);
            }
            (Self::Note(figures), _) => Self::SendMenu(Noted {
                figures,
                note: Some(text.to_owned()),
            }),
            (Self::SendMenu(noted), "0") => Self::NoteMenu(noted.figures),
            (Self::SendMenu(noted), "1") => Self::Recipient(noted),
            (Self::SendMenu(noted), "2") => Self::Confirm(noted.sale(Sending::Later)),
            (Self::SendMenu(noted), _) | (Self::Recipient(noted), "0") => Self::SendMenu(noted),
            (Self::Recipient(noted), _) => match text.parse() {
                Ok(recipient) => Self::Confirm(noted.sale(Sending::Now { recipient })),
                Err(_) => return Next::Rejected(Self::Recipient(noted), Rejection::NotAccepted),
            },
            (Self::Confirm(sale), "1") => return Next::Record(sale),
            (Self::Confirm(sale), "0") => {
                let figures = Figures {
                    sats: sale.sats,
                    fiat: sale.fiat,
                };
                let noted = Noted {
                    figures,
                    note: sale.note,
                };
                match sale.send {
                    Sending::Now { .. } => Self::Recipient(noted),
                    Sending::Later => Self::SendMenu(noted),
                }
            }
            (Self::Confirm(sale), _) => Self::Confirm(sale),
        })
    }

    /// `lot` names the lot on the confirm.
    pub(super) fn show(&self, lot: LotId) -> String {
        let prompt = match self {
            Self::Sats => "Enter the sats sold.",
            Self::Fiat(_) => "Enter the fiat received, like 10,000.",
            Self::Note(_) => "Enter the note.",
            Self::Recipient(_) => "Enter the recipient's bitcoin address.",
            Self::NoteMenu(_) => return NOTE_MENU.to_owned(),
            Self::SendMenu(_) => return SEND_MENU.to_owned(),
            Self::Confirm(sale) => return confirm(lot, sale),
        };
        format!("{prompt}\n0. Go back")
    }

    pub(super) fn stored(&self, lot: LotId) -> String {
        let figures =
            |figures: &Figures| json!({ "sats": figures.sats.get(), "fiat": figures.fiat.get() });
        let noted = |noted: &Noted| {
            let mut entered = figures(&noted.figures);
            entered["note"] = json!(noted.note);
            entered
        };
        let (name, mut stored) = match self {
            Self::Sats => ("sats", json!({})),
            Self::Fiat(sats) => ("fiat", json!({ "sats": sats.get() })),
            Self::NoteMenu(entered) => ("note menu", figures(entered)),
            Self::Note(entered) => ("note", figures(entered)),
            Self::SendMenu(entered) => ("send menu", noted(entered)),
            Self::Recipient(entered) => ("recipient", noted(entered)),
            Self::Confirm(sale) => {
                let send = match &sale.send {
                    Sending::Now { recipient } => json!({ "now": recipient.as_str() }),
                    Sending::Later => json!("later"),
                };
                let entered = json!({
                    "sats": sale.sats.get(),
                    "fiat": sale.fiat.get(),
                    "note": sale.note,
                    "send": send,
                });
                ("confirm", entered)
            }
        };
        stored["screen"] = json!(format!("External sale: {name}"));
        stored["lot"] = json!(lot.0);
        stored.to_string()
    }

    pub(super) fn from_stored(stored: &str) -> Option<(LotId, Self)> {
        let row: Map<String, Value> = serde_json::from_str(stored).ok()?;
        let name = row
            .get("screen")?
            .as_str()?
            .strip_prefix("External sale: ")?;
        let number = |key: &str| row.get(key)?.as_u64();
        let sats = || above_0(number("sats")).map(Sats::from);
        let figures = || {
            Some(Figures {
                sats: sats()?,
                fiat: above_0(number("fiat"))?.into(),
            })
        };
        let noted = || {
            let note = row.get("note").and_then(Value::as_str).map(str::to_owned);
            Some(Noted {
                figures: figures()?,
                note,
            })
        };
        let send = || match row.get("send")? {
            Value::String(send) if send == "later" => Some(Sending::Later),
            send => Some(Sending::Now {
                recipient: send.get("now")?.as_str()?.parse().ok()?,
            }),
        };
        let step = match name {
            "sats" => Self::Sats,
            "fiat" => Self::Fiat(sats()?),
            "note menu" => Self::NoteMenu(figures()?),
            "note" => Self::Note(figures()?),
            "send menu" => Self::SendMenu(noted()?),
            "recipient" => Self::Recipient(noted()?),
            "confirm" => Self::Confirm(noted()?.sale(send()?)),
            _ => return None,
        };
        Some((LotId(u32::try_from(number("lot")?).ok()?), step))
    }
}

/// A whole number above 0.
fn above_0(number: Option<u64>) -> Option<u64> {
    number.filter(|&number| number > 0)
}

fn confirm(lot: LotId, sale: &ExternalSale) -> String {
    let price = sale.price().expect("the wizard takes only fiat above 0");
    let note = sale
        .note
        .as_ref()
        .map_or_else(|| "No note".to_owned(), |note| format!("Note: {note}"));
    let send = match &sale.send {
        Sending::Now { recipient } => format!("Send now\nRecipient: {recipient}"),
        Sending::Later => "Send later".to_owned(),
    };
    format!(
        "Confirm this external sale on lot {}.\n\
         Sats: {}\n\
         Fiat: {}\n\
         Price: {} per bitcoin\n\
         {note}\n\
         {send}\n\
         1. Confirm\n\
         0. Go back",
        lot.0,
        sale.sats,
        Rupees(sale.fiat),
        Rupees(price.nearest_per_bitcoin()),
    )
}
