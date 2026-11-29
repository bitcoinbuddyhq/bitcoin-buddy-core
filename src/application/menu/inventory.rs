use serde_json::{Map, Value, json};

use super::to_be_implemented;
use crate::adapters::sqlite::{Error, Write};
use crate::application::record_lot;
use crate::domain::lot::{Lot, LotId, LotState, Recorded};
use crate::domain::money::{Fiat, FiatPerBitcoin, Rupees, Sats};

const ROWS: &str = "\
1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const LOT_ROWS: &str = "\
1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const FIAT_ACCOUNT_PROMPT: &str =
    "4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.";

const OFFERED_MENU: &str = "\
5/7 Offer this lot to your friends?
1. Yes
2. No
0. Go back";

const COMMENT_MENU: &str = "\
6/7 Add a comment? You can skip it.
1. Enter
2. Skip
0. Go back";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    List,
    LotNumber,
    Lot(LotId),
    RecordALot(Step),
}

enum Above {
    ToBeImplemented,
    NoLotToOpen,
    Recorded(LotId),
}

/// Net sats at an acquisition price, with the purchase cost they come to, which is above 0. Only
/// [`Acquired::new`] makes one.
#[derive(Debug)]
struct Acquired {
    net_sats: Sats,
    acquisition_price: FiatPerBitcoin,
    purchase_cost: Fiat,
}

impl Acquired {
    fn new(net_sats: Sats, acquisition_price: FiatPerBitcoin) -> Option<Self> {
        let purchase_cost = net_sats.fiat_at(acquisition_price)?;
        let acquired = Self {
            net_sats,
            acquisition_price,
            purchase_cost,
        };
        (purchase_cost > Fiat::default()).then_some(acquired)
    }
}

#[derive(Debug)]
struct Terms {
    acquired: Acquired,
    base_price: FiatPerBitcoin,
    fiat_account: String,
}

#[derive(Debug)]
enum Step {
    NetSats,
    AcquisitionPrice(Sats),
    BasePrice(Acquired),
    FiatAccount(Acquired, FiatPerBitcoin),
    Offered(Terms),
    CommentMenu(Terms),
    Comment(Terms),
    Confirm(Terms, Option<String>),
}

enum Next {
    List,
    Step(Step),
    NotImplemented(Step),
    Record(Recorded),
}

pub(super) fn open(write: &Write<'_>) -> Result<(Screen, String), Error> {
    Ok((Screen(State::List), list(&write.lots()?)))
}

fn list(lots: &[(LotId, Lot)]) -> String {
    let lots = lots.iter().map(|(id, lot)| three_lines(*id, lot) + "\n\n");
    lots.chain([ROWS.to_owned()]).collect()
}

fn three_lines(id: LotId, lot: &Lot) -> String {
    let state = match lot.state() {
        LotState::Offered => "offered",
        LotState::Open => "open",
        LotState::Closing => "closing",
        LotState::SettlementPending => "settlement pending",
        LotState::Locked => "locked",
        LotState::ClosedAtLoss => "closed at a loss",
    };
    format!(
        "Lot {}: {state}\n\
         Lot Opening: {} sats, {} purchased\n\
         Current: {} sats left, {} to recover",
        id.0,
        lot.net_sats(),
        Rupees(lot.recorded().purchase_cost),
        lot.saleable_sats(),
        Rupees(lot.purchase_cost_left()),
    )
}

fn lot_screen(id: LotId, lot: &Lot) -> String {
    let recorded = lot.recorded();
    let comment = recorded.comment.as_ref();
    let comment = comment.map_or_else(String::new, |comment| format!("Comment: {comment}\n"));
    format!(
        "{}\n\
         Base price: {}\n\
         Acquisition price: {}\n\
         Fiat account:\n\
         {}\n\
         {comment}\n\
         {LOT_ROWS}",
        three_lines(id, lot),
        Rupees(whole(recorded.base_price)),
        Rupees(whole(recorded.acquisition_price)),
        recorded.fiat_account,
    )
}

fn show(state: State, write: &Write<'_>) -> Result<(State, String), Error> {
    let screen = match &state {
        State::List => list(&write.lots()?),
        State::LotNumber => "Enter the lot number.".to_owned(),
        State::Lot(id) => match write.lot(*id)? {
            Some(lot) => lot_screen(*id, &lot),
            None => return show(State::LotNumber, write),
        },
        State::RecordALot(step) => step.show(),
    };
    Ok((state, screen))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        write: &mut Write<'_>,
    ) -> Result<Option<(Self, String)>, Error> {
        let (above, state) = match (self.0, text) {
            (State::List, "0") => return Ok(None),
            (State::List, "1") => (None, State::RecordALot(Step::NetSats)),
            (State::List, "2") => match write.lots()?.as_slice() {
                [] => (Some(Above::NoLotToOpen), State::List),
                [(only, _)] => (None, State::Lot(*only)),
                _ => (None, State::LotNumber),
            },
            (State::List, "3") => (Some(Above::ToBeImplemented), State::List),
            (State::LotNumber | State::Lot(_), "0") => (None, State::List),
            (State::LotNumber, _) => {
                let lot = text.parse().map(LotId);
                (None, lot.map_or(State::LotNumber, State::Lot))
            }
            (State::Lot(lot), "1" | "2" | "3" | "4" | "5") => {
                (Some(Above::ToBeImplemented), State::Lot(lot))
            }
            (state @ (State::List | State::Lot(_)), _) => (None, state),
            (State::RecordALot(step), _) => match step.answer(text) {
                Next::List => (None, State::List),
                Next::Step(step) => (None, State::RecordALot(step)),
                Next::NotImplemented(step) => {
                    (Some(Above::ToBeImplemented), State::RecordALot(step))
                }
                Next::Record(recorded) => {
                    let lot = record_lot(write, recorded)?;
                    (Some(Above::Recorded(lot)), State::List)
                }
            },
        };
        let (state, screen) = show(state, write)?;
        let reply = match above {
            None => screen,
            Some(Above::ToBeImplemented) => to_be_implemented(&screen),
            Some(Above::NoLotToOpen) => format!("There is no lot to open.\n{screen}"),
            Some(Above::Recorded(lot)) => format!("Lot {} recorded.\n{screen}", lot.0),
        };
        Ok(Some((Self(state), reply)))
    }

    pub(super) fn stored(&self) -> String {
        match &self.0 {
            State::List => "Inventory".to_owned(),
            State::LotNumber => "Open a lot".to_owned(),
            State::Lot(lot) => format!("Lot {}", lot.0),
            State::RecordALot(step) => step.stored(),
        }
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let state = match (stored, stored.strip_prefix("Lot ")) {
            ("Inventory", _) => State::List,
            ("Open a lot", _) => State::LotNumber,
            (_, Some(lot)) => State::Lot(LotId(lot.parse().ok()?)),
            (_, None) => State::RecordALot(Step::from_stored(stored)?),
        };
        Some(Self(state))
    }
}

impl Step {
    fn answer(self, text: &str) -> Next {
        Next::Step(match (self, text) {
            (Self::NetSats, "0") => return Next::List,
            (Self::NetSats, _) => match number(text) {
                Some(sats) if sats > 0 => Self::AcquisitionPrice(sats.into()),
                _ => Self::NetSats,
            },
            (Self::AcquisitionPrice(_), "0") => Self::NetSats,
            (Self::AcquisitionPrice(net_sats), _) => {
                let acquired = price(text).and_then(|price| Acquired::new(net_sats, price));
                acquired.map_or(Self::AcquisitionPrice(net_sats), Self::BasePrice)
            }
            (Self::BasePrice(acquired), "0") => Self::AcquisitionPrice(acquired.net_sats),
            (Self::BasePrice(acquired), _) => match price(text) {
                Some(base) => Self::FiatAccount(acquired, base),
                None => Self::BasePrice(acquired),
            },
            (Self::FiatAccount(acquired, _), "0") => Self::BasePrice(acquired),
            (Self::FiatAccount(acquired, base_price), _) => Self::Offered(Terms {
                acquired,
                base_price,
                fiat_account: text.to_owned(),
            }),
            (Self::Offered(terms), "0") => Self::FiatAccount(terms.acquired, terms.base_price),
            (Self::Offered(terms), "1") => return Next::NotImplemented(Self::Offered(terms)),
            (Self::Offered(terms), "2") | (Self::Comment(terms) | Self::Confirm(terms, _), "0") => {
                Self::CommentMenu(terms)
            }
            (Self::Offered(terms), _) | (Self::CommentMenu(terms), "0") => Self::Offered(terms),
            (Self::CommentMenu(terms), "1") => Self::Comment(terms),
            (Self::CommentMenu(terms), "2") => Self::Confirm(terms, None),
            (Self::CommentMenu(terms), _) => Self::CommentMenu(terms),
            (Self::Comment(terms), _) => Self::Confirm(terms, Some(text.to_owned())),
            (Self::Confirm(terms, comment), "1") => {
                return Next::Record(Recorded {
                    net_sats: terms.acquired.net_sats,
                    purchase_cost: terms.acquired.purchase_cost,
                    acquisition_price: terms.acquired.acquisition_price,
                    base_price: terms.base_price,
                    fiat_account: terms.fiat_account,
                    offered: false,
                    comment,
                });
            }
            (Self::Confirm(terms, comment), _) => Self::Confirm(terms, comment),
        })
    }

    fn show(&self) -> String {
        let fixed = match self {
            Self::NetSats => "1/7 Enter the sats to sell.",
            Self::AcquisitionPrice(_) => {
                "2/7 Enter the acquisition price per bitcoin, like 92,00,000."
            }
            Self::BasePrice(_) => "3/7 Enter the base price per bitcoin, like 95,00,000.",
            Self::FiatAccount(..) => FIAT_ACCOUNT_PROMPT,
            Self::Offered(_) => OFFERED_MENU,
            Self::CommentMenu(_) => COMMENT_MENU,
            Self::Comment(_) => "6/7 Enter the comment.",
            Self::Confirm(terms, comment) => return confirm(terms, comment.as_deref()),
        };
        fixed.to_owned()
    }

    fn stored(&self) -> String {
        let price = |price: FiatPerBitcoin| whole(price).get();
        let acquired = |acquired: &Acquired| {
            json!({
                "net_sats": acquired.net_sats.get(),
                "acquisition_price": price(acquired.acquisition_price),
            })
        };
        let priced = |entered: &Acquired, base: FiatPerBitcoin| {
            let mut entered = acquired(entered);
            entered["base_price"] = json!(price(base));
            entered
        };
        let terms = |terms: &Terms| {
            let mut entered = priced(&terms.acquired, terms.base_price);
            entered["fiat_account"] = json!(terms.fiat_account);
            entered
        };
        let (name, mut stored) = match self {
            Self::NetSats => ("net sats", json!({})),
            Self::AcquisitionPrice(net_sats) => {
                let entered = json!({ "net_sats": net_sats.get() });
                ("acquisition price", entered)
            }
            Self::BasePrice(entered) => ("base price", acquired(entered)),
            Self::FiatAccount(entered, base) => ("fiat account", priced(entered, *base)),
            Self::Offered(entered) => ("offered", terms(entered)),
            Self::CommentMenu(entered) => ("comment menu", terms(entered)),
            Self::Comment(entered) => ("comment", terms(entered)),
            Self::Confirm(entered, comment) => {
                let mut entered = terms(entered);
                entered["comment"] = json!(comment);
                ("confirm", entered)
            }
        };
        stored["screen"] = json!(format!("Record a lot: {name}"));
        stored.to_string()
    }

    fn from_stored(stored: &str) -> Option<Self> {
        let row: Map<String, Value> = serde_json::from_str(stored).ok()?;
        let text = |key: &str| Some(row.get(key)?.as_str()?.to_owned());
        let number = |key: &str| row.get(key)?.as_u64();
        let price = |key: &str| FiatPerBitcoin::per_bitcoin(number(key)?.into()).ok();
        let net_sats = || number("net_sats").map(Sats::from);
        let acquired = || Acquired::new(net_sats()?, price("acquisition_price")?);
        let terms = || {
            Some(Terms {
                acquired: acquired()?,
                base_price: price("base_price")?,
                fiat_account: text("fiat_account")?,
            })
        };
        Some(match text("screen")?.strip_prefix("Record a lot: ")? {
            "net sats" => Self::NetSats,
            "acquisition price" => Self::AcquisitionPrice(net_sats()?),
            "base price" => Self::BasePrice(acquired()?),
            "fiat account" => Self::FiatAccount(acquired()?, price("base_price")?),
            "offered" => Self::Offered(terms()?),
            "comment menu" => Self::CommentMenu(terms()?),
            "comment" => Self::Comment(terms()?),
            "confirm" => Self::Confirm(terms()?, text("comment")),
            _ => return None,
        })
    }
}

/// The number P2 typed, in digits with or without commas.
fn number(text: &str) -> Option<u64> {
    let digits = text.replace(',', "");
    // `u64` also takes a leading `+`, which this number does not.
    let unsigned = digits.bytes().all(|byte| byte.is_ascii_digit());
    unsigned.then(|| digits.parse().ok()).flatten()
}

fn price(text: &str) -> Option<FiatPerBitcoin> {
    FiatPerBitcoin::per_bitcoin(number(text)?.into()).ok()
}

fn whole(price: FiatPerBitcoin) -> Fiat {
    let whole = price.whole_per_bitcoin();
    whole.expect("a price P2 entered is a whole fiat amount per bitcoin")
}

fn confirm(terms: &Terms, comment: Option<&str>) -> String {
    let comment = comment.map_or_else(
        || "No comment".to_owned(),
        |text| format!("Comment: {text}"),
    );
    let acquired = &terms.acquired;
    format!(
        "7/7 Confirm this lot.\n\
         Net sats: {}\n\
         Acquisition price: {} per bitcoin\n\
         Purchase cost: {}\n\
         Base price: {} per bitcoin\n\
         Fiat account: {}\n\
         Not offered\n\
         {comment}\n\
         1. Confirm\n\
         0. Go back",
        acquired.net_sats,
        Rupees(whole(acquired.acquisition_price)),
        Rupees(acquired.purchase_cost),
        Rupees(whole(terms.base_price)),
        terms.fiat_account,
    )
}
