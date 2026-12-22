use serde_json::{Map, Value, json};

use super::super::{CONFIRM_ROWS, ENTER_OR_SKIP_ROWS, GO_BACK, ScreenText, number, row};
use super::fiat_accounts;
use crate::application::currency::examples;
use crate::domain::currency::Currency;
use crate::domain::fiat_account::{FiatAccountId, FiatAccounts, Takes};
use crate::domain::lot::{ExternalSale, LOWEST_SEND_NOW, Lot, LotId, Sending};
use crate::domain::money::{Fiat, Sats};

const SEND_ROWS: &str = "\
1. Send now (To a recipient address, in the next payout batch)
2. Send later (With the custody-reserve payout)
0. Go back";

/// The characters after which Unicode always breaks a line.
const LINE_BREAKS: [char; 7] = [
    '\n', '\u{b}', '\u{c}', '\r', '\u{85}', '\u{2028}', '\u{2029}',
];

/// One external sale P2 is entering on one lot. Each step holds the values entered before it.
#[derive(Debug)]
pub(super) enum Step {
    Sats,
    Fiat(Sats),
    NoteMenu(Figures),
    Note(Figures),
    SendMenu(Noted),
    Recipient(Noted),
    FiatAccount(Noted, Sending),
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
    DoesNotFitOn(FiatAccountId),
    BelowLowestSendNow,
}

impl Noted {
    fn of(sale: ExternalSale) -> (Self, Sending) {
        let figures = Figures {
            sats: sale.sats,
            fiat: sale.fiat,
        };
        let note = sale.note;
        (Self { figures, note }, sale.send)
    }

    fn sale(self, send: Sending, fiat_account: FiatAccountId) -> ExternalSale {
        ExternalSale {
            fiat_account,
            fiat: self.figures.fiat,
            sats: self.figures.sats,
            send,
            note: self.note,
        }
    }

    fn confirm_or_account_menu(self, send: Sending, lot: &Lot) -> Step {
        match lot.recorded().fiat_accounts.only() {
            Some(account) => Step::Confirm(self.sale(send, account)),
            None => Step::FiatAccount(self, send),
        }
    }

    fn screen_that_set(self, send: &Sending) -> Step {
        match send {
            Sending::Now { .. } => Step::Recipient(self),
            Sending::Later => Step::SendMenu(self),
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
                Some(fiat) if takes_on_any(lot, fiat, sats) => {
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
            (Self::SendMenu(noted), "1") if noted.figures.sats < LOWEST_SEND_NOW => {
                return Next::Rejected(Self::SendMenu(noted), Rejection::BelowLowestSendNow);
            }
            (Self::SendMenu(noted), "1") => Self::Recipient(noted),
            (Self::SendMenu(noted), "2") => noted.confirm_or_account_menu(Sending::Later, lot),
            (Self::SendMenu(noted), _) | (Self::Recipient(noted), "0") => Self::SendMenu(noted),
            (Self::Recipient(noted), _) => match text.parse() {
                Ok(recipient) => noted.confirm_or_account_menu(Sending::Now { recipient }, lot),
                Err(_) => return Next::Rejected(Self::Recipient(noted), Rejection::NotAccepted),
            },
            (Self::FiatAccount(noted, send), "0") => noted.screen_that_set(&send),
            (Self::FiatAccount(noted, send), _) => {
                let accounts: Vec<_> = lot.recorded().fiat_accounts.each().collect();
                let Some(account) = row(&accounts, text).map(|account| account.id) else {
                    return Next::Step(Self::FiatAccount(noted, send));
                };
                let Figures { sats, fiat } = noted.figures;
                if !lot.account_takes_external_sale(account, fiat, sats) {
                    let step = Self::FiatAccount(noted, send);
                    return Next::Rejected(step, Rejection::DoesNotFitOn(account));
                }
                Self::Confirm(noted.sale(send, account))
            }
            (Self::Confirm(sale), "1") => return Next::Record(sale),
            (Self::Confirm(sale), "0") => {
                let (noted, send) = Noted::of(sale);
                match lot.recorded().fiat_accounts.only() {
                    Some(_) => noted.screen_that_set(&send),
                    None => Self::FiatAccount(noted, send),
                }
            }
            (Self::Confirm(sale), _) => Self::Confirm(sale),
        })
    }

    /// `lot` names the lot on the confirm.
    pub(super) fn show(&self, lot: LotId, held: &Lot, currency: Currency) -> ScreenText {
        let prompt = match self {
            Self::Sats => "Enter the sats sold.",
            Self::Fiat(_) => {
                let like = examples(currency).fiat_amount;
                &format!("Enter the fiat received, like {like}.")
            }
            Self::Note(_) => "Enter the note.",
            Self::Recipient(_) => "Enter the recipient's bitcoin address.",
            Self::NoteMenu(_) => {
                return ScreenText::new("Add a note? You can skip it.", ENTER_OR_SKIP_ROWS);
            }
            Self::SendMenu(_) => {
                return ScreenText::new("Send the sats now or later?", SEND_ROWS);
            }
            Self::FiatAccount(..) => return fiat_account_menu(held, currency),
            Self::Confirm(sale) => return confirm(lot, held, sale, currency),
        };
        ScreenText::new(prompt, GO_BACK)
    }

    pub(super) fn stored(&self, lot: LotId) -> String {
        let figures =
            |figures: &Figures| json!({ "sats": figures.sats.get(), "fiat": figures.fiat.get() });
        let noted = |noted: &Noted| {
            let mut entered = figures(&noted.figures);
            entered["note"] = json!(noted.note);
            entered
        };
        let with_send = |entered: &Noted, send: &Sending| {
            let mut entered = noted(entered);
            entered["send"] = match send {
                Sending::Now { recipient } => json!({ "now": recipient.as_str() }),
                Sending::Later => json!("later"),
            };
            entered
        };
        let (name, mut stored) = match self {
            Self::Sats => ("sats", json!({})),
            Self::Fiat(sats) => ("fiat", json!({ "sats": sats.get() })),
            Self::NoteMenu(entered) => ("note menu", figures(entered)),
            Self::Note(entered) => ("note", figures(entered)),
            Self::SendMenu(entered) => ("send menu", noted(entered)),
            Self::Recipient(entered) => ("recipient", noted(entered)),
            Self::FiatAccount(entered, send) => ("fiat account", with_send(entered, send)),
            Self::Confirm(sale) => {
                let (noted, send) = Noted::of(sale.clone());
                let mut entered = with_send(&noted, &send);
                entered["fiat_account"] = json!(sale.fiat_account.0);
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
            "fiat account" => Self::FiatAccount(noted()?, send()?),
            "confirm" => {
                let account = u32::try_from(number("fiat_account")?).ok()?;
                Self::Confirm(noted()?.sale(send()?, FiatAccountId(account)))
            }
            _ => return None,
        };
        Some((LotId(u32::try_from(number("lot")?).ok()?), step))
    }
}

/// A whole number above 0.
fn above_0(number: Option<u64>) -> Option<u64> {
    number.filter(|&number| number > 0)
}

fn takes_on_any(lot: &Lot, fiat: Fiat, sats: Sats) -> bool {
    let mut accounts = lot.recorded().fiat_accounts.each();
    accounts.any(|account| lot.takes_external_sale(account.id, fiat, sats))
}

fn fiat_account_menu(lot: &Lot, currency: Currency) -> ScreenText {
    let accounts = &lot.recorded().fiat_accounts;
    let which = match accounts {
        FiatAccounts::PaymentSlots(_) => "Which payment slot?",
        FiatAccounts::Uncapped(_) | FiatAccounts::Capped(_) => "Which fiat account?",
    };
    let rows = accounts.each().zip(1..).map(|(account, row)| {
        let line = match account.takes {
            Takes::Exactly(_) => fiat_accounts::line(account.id, lot, currency),
            Takes::AnyFiat | Takes::UpTo(_) => account.name.to_owned(),
        };
        // So that no line of bank details looks like a row.
        let line = line.replace("\r\n", " ").replace(LINE_BREAKS, " ");
        format!("{row}. {line}\n")
    });
    ScreenText::new(which, rows.collect::<String>() + GO_BACK)
}

fn confirm(lot: LotId, held: &Lot, sale: &ExternalSale, currency: Currency) -> ScreenText {
    let price = sale.price().expect("the wizard takes only fiat above 0");
    let note = sale
        .note
        .as_ref()
        .map_or_else(|| "No note".to_owned(), |note| format!("Note: {note}"));
    let send = match &sale.send {
        Sending::Now { recipient } => format!("Send now\nRecipient: {recipient}"),
        Sending::Later => "Send later".to_owned(),
    };
    let accounts = &held.recorded().fiat_accounts;
    let fiat_account = if accounts.only().is_some() {
        String::new()
    } else {
        let account = accounts.get(sale.fiat_account);
        let account = account.expect("P2 picks a fiat account of the lot");
        match account.takes {
            Takes::Exactly(fiat) => {
                let slot = fiat_accounts::payment_slot(account.name, fiat, currency);
                format!("\nPayment slot: {slot}")
            }
            Takes::AnyFiat | Takes::UpTo(_) => format!("\nFiat account: {}", account.name),
        }
    };
    let above = format!(
        "Confirm this external sale on lot {}.\n\
         Sats: {}\n\
         Fiat: {}\n\
         Price: {} per bitcoin\n\
         {note}\n\
         {send}{fiat_account}",
        lot.0,
        sale.sats,
        currency.show(sale.fiat),
        currency.show(price.nearest_per_bitcoin()),
    );
    ScreenText::new(above, CONFIRM_ROWS)
}
