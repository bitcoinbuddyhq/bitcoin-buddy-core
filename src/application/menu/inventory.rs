mod external_sale;
mod fiat_accounts;

use serde_json::{Map, Value, json};

use super::{
    CONFIRM_ROWS, ENTER_OR_SKIP_ROWS, GO_BACK, NOT_ACCEPTED, ScreenText, TO_BE_IMPLEMENTED, number,
};
use crate::adapters::sqlite::{Error, Write, decode_file, encode_file};
use crate::application::currency::examples;
use crate::application::payout::{self, PayNow};
use crate::application::{enter_acquisition_fee, record_external_sale, record_lot};
use crate::domain::currency::Currency;
use crate::domain::fiat_account::FiatAccounts;
use crate::domain::lot::{
    self, LOWEST_SEND_NOW, Lot, LotId, LotSale, LotState, Offering, Recorded, Sending, Time,
};
use crate::domain::minimum_buy::DefaultMinimumBuy;
use crate::domain::money::{Fiat, FiatPerBitcoin, Sats};
use crate::domain::{File, MainnetAddress, P1, P1Id};
use crate::ports::ElectrumRpc;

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
";

/// How a stored lot's screen says it showed row `6`, and row `7`.
const FEE_ROW: &str = " with fee row";
const PAY_NOW_ROW: &str = " with Pay now row";

const YES_OR_NO_ROWS: &str = "\
1. Yes
2. No
0. Go back";

const NO_DEPOSIT_ADDRESS_ROWS: &str = "\
1. Retry
0. Go back";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    List,
    Archive,
    LotNumber,
    Lot(LotId, RowsShown),
    LotSales(LotId),
    RecordALot(Box<Step>),
    ExternalSale(LotId, Box<external_sale::Step>),
    AcquisitionFee(LotId),
    AcquisitionFeeConfirm(LotId, Sats),
}

/// The rows that only some lots' screens have. A digit means the row its sender was shown.
#[derive(Clone, Copy, Debug, Default)]
struct RowsShown {
    acquisition_fee: bool,
    pay_now: bool,
}

impl RowsShown {
    /// `fee` for row `6` and `pay_now` for row `7`, each only when that row was shown.
    fn text(self, fee: &str, pay_now: &str) -> String {
        let fee = if self.acquisition_fee { fee } else { "" };
        let pay_now = if self.pay_now { pay_now } else { "" };
        format!("{fee}{pay_now}")
    }
}

enum Above {
    ToBeImplemented,
    NoLotToOpen,
    NoLockedLot,
    NoSale,
    Recorded(LotId),
    Rejected(Rejection),
    ExternalSaleRecorded,
    BelowLowestSendNow,
    AcquisitionFeeRecorded(Sats),
    PayoutBatchReturned(Sats),
    PayoutBatchSent(Sats),
    PayoutBatchNotSigned,
    NothingToPay,
    DoesNotFit(String),
}

impl Above {
    fn line(self, currency: Currency) -> String {
        match self {
            Self::ToBeImplemented => TO_BE_IMPLEMENTED.to_owned(),
            Self::NoLotToOpen => "There is no lot to open.".to_owned(),
            Self::NoLockedLot => "There is no locked lot.".to_owned(),
            Self::NoSale => "There is no sale on this lot.".to_owned(),
            Self::Recorded(lot) => format!("Lot {} recorded.", lot.0),
            Self::Rejected(Rejection::NotAccepted) => NOT_ACCEPTED.to_owned(),
            Self::Rejected(Rejection::OutsidePriceRange) => price_range(currency),
            Self::ExternalSaleRecorded => "External sale recorded.".to_owned(),
            Self::BelowLowestSendNow => format!("Send now takes {LOWEST_SEND_NOW} sats or more."),
            Self::AcquisitionFeeRecorded(sats) => {
                format!("Acquisition fee of {sats} sats recorded.")
            }
            Self::PayoutBatchReturned(sats) => {
                format!("Payout batch of {sats} sats returned. It is in Payouts.")
            }
            Self::PayoutBatchSent(sats) => {
                format!("Payout batch of {sats} sats sent. It is in Payouts.")
            }
            Self::PayoutBatchNotSigned => {
                "Electrum signed no payout batch. Use Pay now to try again.".to_owned()
            }
            Self::NothingToPay => "There is nothing to pay on this lot.".to_owned(),
            Self::DoesNotFit(current) => format!("The fiat or the sats do not fit.\n{current}"),
        }
    }
}

enum Rejection {
    NotAccepted,
    OutsidePriceRange,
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
    fiat_accounts: fiat_accounts::Entered,
}

#[derive(Debug)]
struct Draft {
    terms: Terms,
    offered: Option<lot::Screenshot>,
}

#[derive(Debug)]
enum Step {
    NetSats,
    AcquisitionPrice(Sats),
    BasePrice(Acquired),
    FiatAccounts(Acquired, FiatPerBitcoin, fiat_accounts::Step),
    Offered(Terms),
    Screenshot(Terms),
    CommentMenu(Draft),
    Comment(Draft),
    NoDepositAddress(Draft, Option<String>),
    /// The deposit address is None while the Electrum plugin is off.
    Confirm(Draft, Option<String>, Option<MainnetAddress>),
}

enum Next {
    List,
    Step(Step),
    Rejected(Step, Rejection),
    /// To 7/7. [`Step::confirm`] asks the daemon.
    Confirm(Draft, Option<String>),
    Record(Recorded),
}

pub(super) fn open(write: &Write<'_>) -> Result<(Screen, ScreenText), Error> {
    let list = list(&write.lots()?, write.desk_currency()?);
    Ok((Screen(State::List), list))
}

/// How many lots Inventory lists.
pub(super) fn count(lots: &[(LotId, Lot)]) -> usize {
    lots.iter().filter(|(_, lot)| is_listed(lot)).count()
}

fn list(lots: &[(LotId, Lot)], currency: Currency) -> ScreenText {
    let listed = lots.iter().filter(|(_, lot)| is_listed(lot));
    let listed = listed.map(|(id, lot)| three_lines(*id, lot, currency));
    ScreenText::new(listed.collect::<Vec<_>>().join("\n\n"), ROWS)
}

fn archive(lots: &[(LotId, Lot)], currency: Currency) -> ScreenText {
    let locked = lots.iter().filter(|(_, lot)| !is_listed(lot));
    let locked = locked.map(|(id, lot)| three_lines(*id, lot, currency));
    ScreenText::new(locked.collect::<Vec<_>>().join("\n\n"), GO_BACK)
}

/// Whether Inventory lists the lot. A locked lot is on Archive instead.
fn is_listed(lot: &Lot) -> bool {
    lot.state() != LotState::Locked
}

fn three_lines(id: LotId, lot: &Lot, currency: Currency) -> String {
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
         {}",
        id.0,
        lot.net_sats(),
        currency.show(lot.recorded().purchase_cost),
        current(lot, currency),
    )
}

fn current(lot: &Lot, currency: Currency) -> String {
    format!(
        "Current: {} sats left, {} to recover",
        lot.saleable_sats(),
        currency.show(lot.purchase_cost_left()),
    )
}

fn current_with_payment_slots(lot: &Lot, currency: Currency) -> String {
    match lot.recorded().fiat_accounts {
        FiatAccounts::PaymentSlots(_) => {
            let slots = fiat_accounts::on_the_lots_screen(lot, currency);
            format!("{}\n{slots}", current(lot, currency))
        }
        FiatAccounts::Uncapped(_) | FiatAccounts::Capped(_) => current(lot, currency),
    }
}

fn lot_screen(id: LotId, lot: &Lot, rows: RowsShown, currency: Currency) -> ScreenText {
    let recorded = lot.recorded();
    let comment = recorded.comment.as_ref();
    let fiat_accounts = fiat_accounts::on_the_lots_screen(lot, currency);
    let comment = comment.map_or_else(String::new, |comment| format!("\nComment: {comment}"));
    let rows = rows.text("6. Acquisition fee\n", "7. Pay now\n");
    let above = format!(
        "{}\n\
         Base price: {}\n\
         Acquisition price: {}\n\
         {fiat_accounts}{comment}",
        three_lines(id, lot, currency),
        currency.show(whole(recorded.base_price)),
        currency.show(whole(recorded.acquisition_price)),
    );
    ScreenText::new(above, format!("{LOT_ROWS}{rows}{GO_BACK}"))
}

fn lot_sales(id: LotId, lot: &Lot, p1s: &[(P1Id, P1)], currency: Currency) -> ScreenText {
    let sales = lot.lot_sales();
    let sales = sales.map(|sale| format!("\n{}", sale_row(sale, p1s, currency)));
    let above = format!("Sales on lot {}:{}", id.0, sales.collect::<String>());
    ScreenText::new(above, GO_BACK)
}

fn sale_row(sale: LotSale<'_>, p1s: &[(P1Id, P1)], currency: Currency) -> String {
    let nickname = |p1: P1Id| {
        let recorded = p1s.iter().find(|(id, _)| *id == p1);
        let (_, recorded) = recorded.expect("a sale's P1 is recorded");
        recorded.nickname.as_str()
    };
    let (by, fiat, sats, state) = match sale {
        LotSale::OpenSale {
            opened,
            marked_paid,
        } => {
            let state = if marked_paid { "I've paid" } else { "open" };
            (nickname(opened.p1), opened.fiat, opened.sats, state)
        }
        LotSale::CompletedPurchase(opened) => {
            (nickname(opened.p1), opened.fiat, opened.sats, "completed")
        }
        LotSale::ExternalSale(sale) => {
            let state = match sale.send {
                Sending::Now { .. } => "send now",
                Sending::Later => "send later",
            };
            ("External sale", sale.fiat, sale.sats, state)
        }
    };
    format!("{by} — {}, {sats} sats, {state}", currency.show(fiat))
}

/// The lot's screen. [`show`] finds which rows it has.
fn to_lot(lot: LotId) -> State {
    State::Lot(lot, RowsShown::default())
}

fn show(state: State, write: &Write<'_>, now: Time) -> Result<(State, ScreenText), Error> {
    let currency = write.desk_currency()?;
    let screen = match &state {
        State::List => list(&write.lots()?, currency),
        State::Archive => archive(&write.lots()?, currency),
        State::LotNumber => ScreenText::new("Enter the lot number.", ""),
        State::Lot(id, _) => match write.lot(*id)? {
            Some(lot) => {
                let rows = RowsShown {
                    acquisition_fee: lot.awaits_acquisition_fee(),
                    pay_now: lot.takes_pay_now(now),
                };
                let screen = lot_screen(*id, &lot, rows, currency);
                return Ok((State::Lot(*id, rows), screen));
            }
            None => return show(State::LotNumber, write, now),
        },
        State::LotSales(id) => match write.lot(*id)? {
            Some(lot) => lot_sales(*id, &lot, &write.p1s()?, currency),
            None => return show(State::LotNumber, write, now),
        },
        State::RecordALot(step) => step.show(currency),
        State::ExternalSale(lot, step) => match write.lot(*lot)? {
            Some(held) => step.show(*lot, &held, currency),
            None => return show(State::LotNumber, write, now),
        },
        State::AcquisitionFee(_) => ScreenText::new("Enter the acquisition fee in sats.", GO_BACK),
        State::AcquisitionFeeConfirm(lot, sats) => {
            let above = format!(
                "Confirm this acquisition fee on lot {}.\nSats: {sats}",
                lot.0
            );
            ScreenText::new(above, CONFIRM_ROWS)
        }
    };
    Ok((state, screen))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        files: &[File],
        write: &mut Write<'_>,
        now: Time,
        electrum: Option<&payout::InWrite<'_, impl ElectrumRpc>>,
    ) -> Result<Option<(Self, ScreenText)>, Error> {
        let (above, state) = match (self.0, text) {
            (State::List, "0") => return Ok(None),
            (State::List, "1") => (None, State::RecordALot(Box::new(Step::NetSats))),
            (State::List, "2") => {
                let lots = write.lots()?;
                let listed: Vec<_> = lots.iter().filter(|(_, lot)| is_listed(lot)).collect();
                match listed.as_slice() {
                    [] => (Some(Above::NoLotToOpen), State::List),
                    [(only, _)] => (None, to_lot(*only)),
                    _ => (None, State::LotNumber),
                }
            }
            (State::List, "3") => {
                if write.lots()?.iter().all(|(_, lot)| is_listed(lot)) {
                    (Some(Above::NoLockedLot), State::List)
                } else {
                    (None, State::Archive)
                }
            }
            (State::LotNumber | State::Lot(..) | State::Archive, "0") => (None, State::List),
            (State::LotNumber, _) => match text.parse().map(LotId) {
                Ok(lot) if write.lot(lot)?.is_some_and(|lot| is_listed(&lot)) => {
                    (None, to_lot(lot))
                }
                _ => (
                    Some(Above::Rejected(Rejection::NotAccepted)),
                    State::LotNumber,
                ),
            },
            (State::Lot(lot, _), "1") => (
                None,
                State::ExternalSale(lot, Box::new(external_sale::Step::Sats)),
            ),
            (State::Lot(lot, _), "2") => match write.lot(lot)? {
                Some(held) if held.lot_sales().next().is_none() => {
                    (Some(Above::NoSale), to_lot(lot))
                }
                _ => (None, State::LotSales(lot)),
            },
            (State::Lot(lot, _), "3" | "4" | "5") => (Some(Above::ToBeImplemented), to_lot(lot)),
            (State::Lot(lot, rows), "6") if rows.acquisition_fee => match write.lot(lot)? {
                Some(held) if held.awaits_acquisition_fee() => (None, State::AcquisitionFee(lot)),
                _ => (None, to_lot(lot)),
            },
            (State::Lot(lot, rows), "7") if rows.pay_now => {
                let above = match payout::pay_now(write, lot, electrum, now)? {
                    PayNow::NothingUnpaid => Above::NothingToPay,
                    PayNow::NotSigned => Above::PayoutBatchNotSigned,
                    PayNow::Returned(_, sats) => Above::PayoutBatchReturned(sats),
                    PayNow::Sent(_, sats) => Above::PayoutBatchSent(sats),
                };
                (Some(above), to_lot(lot))
            }
            (State::Lot(lot, _), _) | (State::LotSales(lot) | State::AcquisitionFee(lot), "0") => {
                (None, to_lot(lot))
            }
            (State::AcquisitionFee(lot), _) => match number(text) {
                None | Some(0) => (
                    Some(Above::Rejected(Rejection::NotAccepted)),
                    State::AcquisitionFee(lot),
                ),
                Some(sats) => (None, State::AcquisitionFeeConfirm(lot, sats.into())),
            },
            (State::AcquisitionFeeConfirm(lot, _), "0") => (None, State::AcquisitionFee(lot)),
            (State::AcquisitionFeeConfirm(lot, sats), "1") => {
                let above = match enter_acquisition_fee(write, lot, sats, now)? {
                    Some(_) => Above::AcquisitionFeeRecorded(sats),
                    None => Above::Rejected(Rejection::NotAccepted),
                };
                (Some(above), to_lot(lot))
            }
            (
                state @ (State::List
                | State::Archive
                | State::LotSales(_)
                | State::AcquisitionFeeConfirm(..)),
                _,
            ) => (None, state),
            (State::RecordALot(step), _) => {
                record_a_lot_answer(*step, text, files, write, now, electrum)?
            }
            (State::ExternalSale(lot, step), _) => {
                external_sale_answer(lot, *step, text, write, now)?
            }
        };
        let (state, screen) = show(state, write, now)?;
        let reply = match above {
            None => screen,
            Some(above) => screen.below(&above.line(write.desk_currency()?)),
        };
        Ok(Some((Self(state), reply)))
    }

    pub(super) fn stored(&self) -> String {
        match &self.0 {
            State::List => "Inventory".to_owned(),
            State::Archive => "Archive".to_owned(),
            State::LotNumber => "Open a lot".to_owned(),
            State::Lot(lot, rows) => format!("Lot {}{}", lot.0, rows.text(FEE_ROW, PAY_NOW_ROW)),
            State::LotSales(lot) => format!("Lot sales {}", lot.0),
            State::RecordALot(step) => step.stored(),
            State::ExternalSale(lot, step) => step.stored(*lot),
            State::AcquisitionFee(lot) => format!("Acquisition fee {}", lot.0),
            State::AcquisitionFeeConfirm(lot, sats) => {
                format!("Acquisition fee {}: confirm {}", lot.0, sats.get())
            }
        }
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let state = match (stored, stored.strip_prefix("Lot ")) {
            ("Inventory", _) => State::List,
            ("Archive", _) => State::Archive,
            ("Open a lot", _) => State::LotNumber,
            (_, Some(sales)) if let Some(lot) = sales.strip_prefix("sales ") => {
                State::LotSales(LotId(lot.parse().ok()?))
            }
            (_, Some(lot)) => {
                let (lot, pay_now) = showed(lot, PAY_NOW_ROW);
                let (lot, acquisition_fee) = showed(lot, FEE_ROW);
                let rows = RowsShown {
                    acquisition_fee,
                    pay_now,
                };
                State::Lot(LotId(lot.parse().ok()?), rows)
            }
            _ if let Some(fee) = stored.strip_prefix("Acquisition fee ") => {
                match fee.split_once(": confirm ") {
                    None => State::AcquisitionFee(LotId(fee.parse().ok()?)),
                    Some((lot, sats)) => State::AcquisitionFeeConfirm(
                        LotId(lot.parse().ok()?),
                        sats.parse::<u64>().ok()?.into(),
                    ),
                }
            }
            (_, None) => {
                if let Some(step) = Step::from_stored(stored) {
                    State::RecordALot(Box::new(step))
                } else {
                    let (lot, step) = external_sale::Step::from_stored(stored)?;
                    State::ExternalSale(lot, Box::new(step))
                }
            }
        };
        Some(Self(state))
    }
}

/// The stored lot's screen without `row` at its end, and whether it had it.
fn showed<'a>(stored: &'a str, row: &str) -> (&'a str, bool) {
    let without = stored.strip_suffix(row);
    (without.unwrap_or(stored), without.is_some())
}

fn record_a_lot_answer(
    step: Step,
    text: &str,
    files: &[File],
    write: &mut Write<'_>,
    now: Time,
    electrum: Option<&impl ElectrumRpc>,
) -> Result<(Option<Above>, State), Error> {
    let at = |step| State::RecordALot(Box::new(step));
    Ok(
        match step.answer(text, files, write.default_minimum_buy()?) {
            Next::List => (None, State::List),
            Next::Step(step) => (None, at(step)),
            Next::Rejected(step, rejection) => (Some(Above::Rejected(rejection)), at(step)),
            Next::Confirm(draft, comment) => (None, at(Step::confirm(draft, comment, electrum))),
            Next::Record(recorded) => {
                let lot = record_lot(write, recorded, now)?;
                (Some(Above::Recorded(lot)), State::List)
            }
        },
    )
}

/// What a message on a screen of External sale does: the line above, and the state after it.
fn external_sale_answer(
    lot: LotId,
    step: external_sale::Step,
    text: &str,
    write: &mut Write<'_>,
    now: Time,
) -> Result<(Option<Above>, State), Error> {
    let Some(held) = write.lot(lot)? else {
        return Ok((None, State::LotNumber));
    };
    let at = |step| State::ExternalSale(lot, Box::new(step));
    let currency = write.desk_currency()?;
    Ok(match step.answer(text, &held) {
        external_sale::Next::Lot => (None, to_lot(lot)),
        external_sale::Next::Step(step) => (None, at(step)),
        external_sale::Next::Rejected(step, rejection) => {
            let above = match rejection {
                external_sale::Rejection::NotAccepted => Above::Rejected(Rejection::NotAccepted),
                external_sale::Rejection::DoesNotFit => {
                    Above::DoesNotFit(current_with_payment_slots(&held, currency))
                }
                external_sale::Rejection::DoesNotFitOn(account) => {
                    Above::DoesNotFit(fiat_accounts::line(account, &held, currency))
                }
                external_sale::Rejection::BelowLowestSendNow => Above::BelowLowestSendNow,
            };
            (Some(above), at(step))
        }
        external_sale::Next::Record(sale) => {
            let sats = sale.sats;
            match record_external_sale(write, lot, sale, now)? {
                Some(_) => (Some(Above::ExternalSaleRecorded), to_lot(lot)),
                None => (
                    Some(Above::DoesNotFit(current_with_payment_slots(
                        &held, currency,
                    ))),
                    at(external_sale::Step::Fiat(sats)),
                ),
            }
        }
    })
}

impl Step {
    /// 7/7: the confirm, or no deposit address when the daemon gives none.
    fn confirm(draft: Draft, comment: Option<String>, electrum: Option<&impl ElectrumRpc>) -> Self {
        match electrum.map(ElectrumRpc::deposit_address) {
            None => Self::Confirm(draft, comment, None),
            Some(None) => Self::NoDepositAddress(draft, comment),
            Some(Some(address)) => Self::Confirm(draft, comment, Some(address)),
        }
    }

    fn answer(self, text: &str, files: &[File], minimum: DefaultMinimumBuy) -> Next {
        Next::Step(match (self, text) {
            (Self::NetSats, "0") => return Next::List,
            (Self::NetSats, _) => match number(text) {
                Some(sats) if sats > 0 => Self::AcquisitionPrice(sats.into()),
                _ => return Next::Rejected(Self::NetSats, Rejection::NotAccepted),
            },
            (Self::AcquisitionPrice(_), "0") => Self::NetSats,
            (Self::AcquisitionPrice(net_sats), _) => {
                let acquired = price(text, minimum.currency())
                    .and_then(|price| Acquired::new(net_sats, price).ok_or(Rejection::NotAccepted));
                match acquired {
                    Ok(acquired) => Self::BasePrice(acquired),
                    Err(rejection) => {
                        return Next::Rejected(Self::AcquisitionPrice(net_sats), rejection);
                    }
                }
            }
            (Self::BasePrice(acquired), "0") => Self::AcquisitionPrice(acquired.net_sats),
            (Self::BasePrice(acquired), _) => match price(text, minimum.currency()) {
                Ok(base) => Self::FiatAccounts(acquired, base, fiat_accounts::Step::HowPaid),
                Err(rejection) => return Next::Rejected(Self::BasePrice(acquired), rejection),
            },
            (Self::FiatAccounts(acquired, base_price, step), _) => {
                let answered = step.answer(text, acquired.purchase_cost, minimum);
                let at = |acquired, step| Self::FiatAccounts(acquired, base_price, step);
                match answered {
                    fiat_accounts::Next::BasePrice => Self::BasePrice(acquired),
                    fiat_accounts::Next::Step(step) => at(acquired, step),
                    fiat_accounts::Next::NotAccepted(step) => {
                        return Next::Rejected(at(acquired, step), Rejection::NotAccepted);
                    }
                    fiat_accounts::Next::Entered(fiat_accounts) => Self::Offered(Terms {
                        acquired,
                        base_price,
                        fiat_accounts,
                    }),
                }
            }
            (step @ Self::Comment(_), "") => {
                return Next::Rejected(step, Rejection::NotAccepted);
            }
            (Self::Offered(terms), "0") => {
                let back = terms.fiat_accounts.back();
                Self::FiatAccounts(terms.acquired, terms.base_price, back)
            }
            (Self::Offered(terms), "1") => Self::Screenshot(terms),
            (Self::Offered(terms), "2") => Self::CommentMenu(Draft {
                terms,
                offered: None,
            }),
            (Self::Offered(terms), _) | (Self::Screenshot(terms), "0") => Self::Offered(terms),
            (Self::Screenshot(terms), _) => {
                let image = files.iter().find_map(|file| file.try_into().ok());
                match image {
                    Some(screenshot) => Self::CommentMenu(Draft {
                        terms,
                        offered: Some(screenshot),
                    }),
                    None => return Next::Rejected(Self::Screenshot(terms), Rejection::NotAccepted),
                }
            }
            (Self::CommentMenu(draft), "0") => match draft.offered {
                None => Self::Offered(draft.terms),
                Some(_) => Self::Screenshot(draft.terms),
            },
            (Self::CommentMenu(draft), "1") => Self::Comment(draft),
            (Self::CommentMenu(draft), "2") => return Next::Confirm(draft, None),
            (Self::NoDepositAddress(draft, comment), "1") => return Next::Confirm(draft, comment),
            (Self::CommentMenu(draft), _)
            | (
                Self::Comment(draft) | Self::Confirm(draft, ..) | Self::NoDepositAddress(draft, _),
                "0",
            ) => Self::CommentMenu(draft),
            (Self::Comment(draft), _) => return Next::Confirm(draft, Some(text.to_owned())),
            (Self::Confirm(Draft { terms, offered }, comment, _), "1") => {
                return Next::Record(Recorded {
                    net_sats: terms.acquired.net_sats,
                    purchase_cost: terms.acquired.purchase_cost,
                    acquisition_price: terms.acquired.acquisition_price,
                    base_price: terms.base_price,
                    fiat_accounts: terms.fiat_accounts.to_fiat_accounts(),
                    offering: offered.map_or(Offering::NotOffered, Offering::Offered),
                    comment,
                });
            }
            (step @ (Self::Confirm(..) | Self::NoDepositAddress(..)), _) => step,
        })
    }

    fn show(&self, currency: Currency) -> ScreenText {
        let prompt = match self {
            Self::NetSats => "1/7 Enter the sats to sell.",
            Self::AcquisitionPrice(_) => {
                let like = examples(currency).acquisition_price;
                &format!("2/7 Enter the acquisition price per bitcoin, like {like}.")
            }
            Self::BasePrice(_) => {
                let like = examples(currency).base_price;
                &format!("3/7 Enter the base price per bitcoin, like {like}.")
            }
            Self::Screenshot(_) => "5/7 Send a screenshot of the base price.",
            Self::Comment(_) => "6/7 Enter the comment.",
            Self::FiatAccounts(acquired, _, step) => {
                return step.show(acquired.purchase_cost, currency);
            }
            Self::Offered(_) => {
                return ScreenText::new("5/7 Offer this lot to your friends?", YES_OR_NO_ROWS);
            }
            Self::CommentMenu(_) => {
                let ask = "6/7 Add a comment? You can skip it.";
                return ScreenText::new(ask, ENTER_OR_SKIP_ROWS);
            }
            Self::NoDepositAddress(..) => {
                let none = "7/7 Electrum gave no deposit address.";
                return ScreenText::new(none, NO_DEPOSIT_ADDRESS_ROWS);
            }
            Self::Confirm(draft, comment, address) => {
                return confirm(draft, comment.as_deref(), address.as_ref(), currency);
            }
        };
        ScreenText::new(prompt, GO_BACK)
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
            entered["fiat_accounts"] = terms.fiat_accounts.stored();
            entered
        };
        let draft = |draft: &Draft| {
            let mut entered = terms(&draft.terms);
            if let Some(screenshot) = &draft.offered {
                entered["screenshot"] = encode_file(screenshot.file());
            }
            entered
        };
        let commented = |entered: &Draft, comment: Option<&str>| {
            let mut entered = draft(entered);
            entered["comment"] = json!(comment);
            entered
        };
        let (name, mut stored) = match self {
            Self::NetSats => ("net sats", json!({})),
            Self::AcquisitionPrice(net_sats) => {
                let entered = json!({ "net_sats": net_sats.get() });
                ("acquisition price", entered)
            }
            Self::BasePrice(entered) => ("base price", acquired(entered)),
            Self::FiatAccounts(entered, base, step) => {
                let (name, accounts) = step.stored();
                let mut entered = priced(entered, *base);
                entered["fiat_accounts"] = accounts;
                (name, entered)
            }
            Self::Offered(entered) => ("offered", terms(entered)),
            Self::Screenshot(entered) => ("screenshot", terms(entered)),
            Self::CommentMenu(entered) => ("comment menu", draft(entered)),
            Self::Comment(entered) => ("comment", draft(entered)),
            Self::NoDepositAddress(entered, comment) => {
                ("no deposit address", commented(entered, comment.as_deref()))
            }
            Self::Confirm(entered, comment, address) => {
                let mut entered = commented(entered, comment.as_deref());
                if let Some(address) = address {
                    entered["deposit_address"] = json!(address.as_str());
                }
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
                fiat_accounts: fiat_accounts::Entered::from_stored(row.get("fiat_accounts")?)?,
            })
        };
        let screenshot = || match row.get("screenshot") {
            None => Some(None),
            Some(screenshot) => lot::Screenshot::try_from(&decode_file(screenshot)?)
                .ok()
                .map(Some),
        };
        let draft = || {
            Some(Draft {
                terms: terms()?,
                offered: screenshot()?,
            })
        };
        let deposit_address = || match row.get("deposit_address") {
            None => Some(None),
            Some(address) => address.as_str()?.parse().ok().map(Some),
        };
        Some(match text("screen")?.strip_prefix("Record a lot: ")? {
            "net sats" => Self::NetSats,
            "acquisition price" => Self::AcquisitionPrice(net_sats()?),
            "base price" => Self::BasePrice(acquired()?),
            "offered" => Self::Offered(terms()?),
            "screenshot" => Self::Screenshot(terms()?),
            "comment menu" => Self::CommentMenu(draft()?),
            "comment" => Self::Comment(draft()?),
            "no deposit address" => Self::NoDepositAddress(draft()?, text("comment")),
            "confirm" => Self::Confirm(draft()?, text("comment"), deposit_address()?),
            name => {
                let step = fiat_accounts::Step::from_stored(name, row.get("fiat_accounts")?)?;
                Self::FiatAccounts(acquired()?, price("base_price")?, step)
            }
        })
    }
}

fn price(text: &str, currency: Currency) -> Result<FiatPerBitcoin, Rejection> {
    let fiat = number(text).ok_or(Rejection::NotAccepted)?;
    let price = FiatPerBitcoin::per_bitcoin(fiat.into()).or(Err(Rejection::NotAccepted))?;
    if currency.takes_price(price) {
        Ok(price)
    } else {
        Err(Rejection::OutsidePriceRange)
    }
}

fn price_range(currency: Currency) -> String {
    let show = |price: FiatPerBitcoin| currency.show(price.nearest_per_bitcoin());
    let (lowest, highest) = (currency.lowest_price(), currency.highest_price());
    format!(
        "A price is from {} to {} per bitcoin.",
        show(lowest),
        show(highest)
    )
}

fn whole(price: FiatPerBitcoin) -> Fiat {
    let whole = price.whole_per_bitcoin();
    whole.expect("a price P2 entered is a whole fiat amount per bitcoin")
}

fn confirm(
    draft: &Draft,
    comment: Option<&str>,
    deposit_address: Option<&MainnetAddress>,
    currency: Currency,
) -> ScreenText {
    let offered = draft.offered.as_ref().map_or_else(
        || "Not offered".to_owned(),
        |screenshot| format!("Offered\nScreenshot: {}", screenshot.file().name),
    );
    let comment = comment.map_or_else(
        || "No comment".to_owned(),
        |text| format!("Comment: {text}"),
    );
    let deposit_address = deposit_address.map_or_else(String::new, |address| {
        format!("\nDeposit address: {address}")
    });
    let terms = &draft.terms;
    let acquired = &terms.acquired;
    let fiat_accounts = terms.fiat_accounts.to_fiat_accounts();
    let fiat_accounts = fiat_accounts::on_the_confirm(&fiat_accounts, currency);
    let above = format!(
        "7/7 Confirm this lot.\n\
         Net sats: {}\n\
         Acquisition price: {} per bitcoin\n\
         Purchase cost: {}\n\
         Base price: {} per bitcoin\n\
         {fiat_accounts}\n\
         {offered}\n\
         {comment}{deposit_address}",
        acquired.net_sats,
        currency.show(whole(acquired.acquisition_price)),
        currency.show(acquired.purchase_cost),
        currency.show(whole(terms.base_price)),
    );
    ScreenText::new(above, CONFIRM_ROWS)
}
