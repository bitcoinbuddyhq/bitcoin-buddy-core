//! Runs the lot cases of Code item `lot-ledger`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, process};

use bitcoin_buddy::adapters::sqlite::{Database, Error};
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CancelledBy, CustodyReservePayout, ExternalSale, Lot, LotEvent, LotEventId, LotId, LotState,
    Offering, OpenedBy, PayoutTransaction, Recorded, SaleCustody, SaleOpened, SaleState,
    Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{File, MainnetAddress, P1Id};
use rusqlite::{Connection, ffi};
use toml::{Table, Value};

const LOT: LotId = LotId(1);
const SECOND: i64 = 1_000;
const HOUR: i64 = 3_600 * SECOND;
/// The roots' clock, 2026-11-01 15:00, in UTC.
const CLOCK: Time = Time(1_793_545_200_000);

#[test]
fn a_recovered_lot_replays_to_its_state_and_figures() {
    run("recovered lot");
}

#[test]
fn an_offered_lot_replays_to_its_state_and_figures() {
    run("offered lot");
}

#[test]
fn a_lot_closed_at_a_loss_replays_to_its_state_and_figures() {
    run("closed at a loss");
}

#[test]
fn a_refused_lot_event_is_not_appended() {
    run("refused");
}

#[test]
fn the_database_file_keeps_the_lot_ledger() {
    run("database file");
}

fn run(block: &str) {
    let cases = cases();
    let dir = new_dir(block);
    let heading = format!("Command: append a lot event — {block}");
    let mut blocks = list(&cases["block"]);
    let block = blocks.find(|block| text(&block["heading"]) == heading);
    for (nth, case) in list(&block.unwrap()["case"]).enumerate() {
        println!("{case:?}");
        let mut desk = Desk::new(&cases, dir.join(format!("{nth}.db")));
        let given = text(case.get("reach").unwrap_or_else(|| &case["given"]));
        desk.run_acts(given);
        if let Some(place) = case.get("unreadable") {
            desk.expect_unreadable(given, number(place));
            continue;
        }
        let before = desk.db.lot_events(LOT).unwrap();
        if let Some(act) = case.get("refuse") {
            desk.refuse(text(act));
        }
        if let Some(act) = case.get("leave") {
            desk.leave(text(act));
        }
        assert_eq!(desk.db.lot_events(LOT).unwrap(), before);
        desk.expect_reads(given);
    }
    fs::remove_dir_all(dir).unwrap();
}

fn new_dir(block: &str) -> PathBuf {
    let name = format!("lot ledger {block} {}", process::id());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir(&dir).unwrap();
    dir
}

fn cases() -> Table {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/cases");
    let read = |name| fs::read_to_string(folder.join(name)).unwrap();
    (read("worked-lot.toml") + &read("lot.toml"))
        .parse()
        .unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().unwrap().iter()
}

fn number(value: &Value) -> u64 {
    value.as_integer().unwrap().try_into().unwrap()
}

fn fiat(value: &Value) -> Fiat {
    number(value).into()
}

fn sats(value: &Value) -> Sats {
    number(value).into()
}

fn per_bitcoin(value: &Value) -> FiatPerBitcoin {
    FiatPerBitcoin::new(fiat(value), 100_000_000.into()).unwrap()
}

fn millis(value: &str) -> i64 {
    let unit = value.trim_start_matches(|c: char| c.is_ascii_digit());
    let count: i64 = value.strip_suffix(unit).unwrap().parse().unwrap();
    match unit {
        "s" => count * SECOND,
        "h" => count * HOUR,
        " days" => count * 24 * HOUR,
        _ => panic!("{value}"),
    }
}

struct Desk<'c> {
    cases: &'c Table,
    path: PathBuf,
    db: Database,
    now: Time,
    ran: BTreeMap<&'c str, (Time, LotEventId)>,
}

impl<'c> Desk<'c> {
    fn new(cases: &'c Table, path: PathBuf) -> Self {
        Self {
            cases,
            db: Database::open(&path).unwrap(),
            path,
            now: CLOCK,
            ran: BTreeMap::new(),
        }
    }

    fn act(&self, name: &str) -> &'c Value {
        &self.cases["act"][name]
    }

    fn run_acts(&mut self, given: &'c str) {
        let given = &self.cases["given"][given];
        let from = text(&given["from"]);
        match self.cases["root"].get(from) {
            Some(root) => self.keep_rows(root),
            None => self.run_acts(from),
        }
        for act in list(&given["acts"]).map(text) {
            let appended = self.append(act);
            appended.unwrap_or_else(|err| panic!("{act}: {err}"));
        }
    }

    fn append(&mut self, act: &'c str) -> Result<(), Error> {
        for event in self.lot_events(act) {
            let place = self.db.append(LOT, self.now, event)?;
            self.ran.insert(act, (self.now, place));
        }
        Ok(())
    }

    fn keep_rows(&self, root: &Value) {
        let file = Connection::open(&self.path).unwrap();
        let rows = root.get("rows").map(list).into_iter().flatten();
        for (place, row) in (0_u32..).zip(rows) {
            file.execute(
                "INSERT INTO lot_event (place, lot, at, kind, fields) VALUES (?1, ?2, ?3, ?4, ?5)",
                (
                    place,
                    LOT.0,
                    row["at"].as_integer(),
                    text(&row["kind"]),
                    text(&row["fields"]),
                ),
            )
            .unwrap();
        }
    }

    fn lot_events(&mut self, name: &str) -> Vec<LotEvent> {
        let act = self.act(name);
        if let Some(at) = act.get("at") {
            let (after, earlier) = text(at).split_once(" after ").unwrap();
            self.now = Time(self.ran[earlier].0.0 + millis(after));
        }
        match text(&act["kind"]) {
            "add a P1" | "release the next queued send" => vec![],
            "sale expiry" => {
                let sales = list(&act["sales"]).map(|sale| self.place(sale));
                sales.map(|sale| LotEvent::SaleExpiry { sale }).collect()
            }
            _ => vec![self.lot_event(act)],
        }
    }

    fn lot_event(&self, act: &Value) -> LotEvent {
        match text(&act["kind"]) {
            "record an inventory lot" => {
                let terms = &self.cases["terms"][text(&act["terms"])];
                LotEvent::Recorded(Recorded {
                    net_sats: sats(&terms["net_sats"]),
                    purchase_cost: fiat(&terms["purchase_cost"]),
                    acquisition_price: per_bitcoin(&terms["acquisition_price"]),
                    base_price: per_bitcoin(&terms["base_price"]),
                    fiat_accounts: FiatAccounts::one(text(&terms["fiat_account"])),
                    offering: if act.get("offered").and_then(Value::as_bool) == Some(true) {
                        Offering::Offered(rate_png())
                    } else {
                        Offering::NotOffered
                    },
                    comment: None,
                })
            }
            "open a sale" => self.sale_opened(OpenedBy::P1, act),
            "accept an offer" => self.sale_opened(OpenedBy::OfferAcceptance, act),
            "I've paid" => LotEvent::IvePaid {
                sale: self.place(&act["sale"]),
            },
            "cancel a sale" => LotEvent::Cancellation {
                sale: self.place(&act["sale"]),
                by: match text(&act["by"]) {
                    "P1" => CancelledBy::P1,
                    "P2" => CancelledBy::P2,
                    by => panic!("{by}"),
                },
            },
            "confirm fiat" => LotEvent::FiatConfirmation {
                sale: self.place(&act["sale"]),
            },
            "record an external sale" => LotEvent::ExternalSale(ExternalSale {
                fiat_account: FiatAccountId(0),
                fiat: fiat(&act["fiat"]),
                sats: sats(&act["sats"]),
                send: match &act["send"] {
                    Value::String(later) if later == "later" => Sending::Later,
                    send => Sending::Now {
                        recipient: self.address(&send["now"]),
                    },
                },
                note: None,
            }),
            "offer expiry" => LotEvent::OfferExpiry,
            "enter the acquisition fee" => LotEvent::AcquisitionFee {
                sats: sats(&act["sats"]),
            },
            "give the reserve address" => LotEvent::ReserveAddress {
                address: self.address(&act["address"]),
            },
            "payout batch due" => {
                let allocations = list(&act["allocations"]);
                LotEvent::PayoutBatch {
                    allocations: allocations.map(|act| self.place(act)).collect(),
                    sent: act.get("signed").map(transaction),
                }
            }
            "custody-reserve payout" => LotEvent::CustodyReservePayout {
                sent: act.get("signed").map(transaction),
            },
            "acknowledge a payout" => LotEvent::PayoutAcknowledgement {
                payout: self.place(&act["payout"]),
                onchain_fee: act.get("onchain_fee").map(sats),
            },
            kind => panic!("{kind}"),
        }
    }

    fn sale_opened(&self, opened_by: OpenedBy, act: &Value) -> LotEvent {
        let p1 = &self.cases["party"][text(&act["p1"])];
        LotEvent::SaleOpened(SaleOpened {
            opened_by,
            p1: P1Id(number(&p1["id"]).try_into().unwrap()),
            custody: match text(&p1["custody_mode"]) {
                "custody" => SaleCustody::Custody,
                "self-custody" => SaleCustody::SelfCustody {
                    destination: self.address(&p1["payout_address"]),
                },
                mode => panic!("{mode}"),
            },
            fiat_account: FiatAccountId(0),
            fiat: fiat(&act["fiat"]),
            sats: sats(&act["sats"]),
            price: per_bitcoin(&act["price"]),
        })
    }

    fn place(&self, act: &Value) -> LotEventId {
        self.ran[text(act)].1
    }

    fn address(&self, name: &Value) -> MainnetAddress {
        text(&self.cases["address"][text(name)]).parse().unwrap()
    }

    fn refuse(&mut self, name: &'c str) {
        let act = self.act(name);
        if text(&act["kind"]) == "run a statement" {
            self.refuse_statement(act);
        } else {
            let answer = self.append(name);
            assert!(matches!(answer, Err(Error::Refused)), "{answer:?}");
        }
    }

    fn refuse_statement(&self, act: &Value) {
        let place = self.place(&act["on"]).0;
        let change = text(&act["change"]);
        let statements = match change {
            "fiat" => vec![
                format!(
                    "UPDATE lot_event SET fields = json_set(fields, '$.fiat', 1) WHERE place = {place}"
                ),
                format!(
                    "REPLACE INTO lot_event (place, lot, at, kind, fields)
                     SELECT place, lot, at, kind, json_set(fields, '$.fiat', 1) FROM lot_event
                     WHERE place = {place}"
                ),
            ],
            "remove" => vec![format!("DELETE FROM lot_event WHERE place = {place}")],
            _ => panic!("{change}"),
        };
        let file = Connection::open(&self.path).unwrap();
        for statement in statements {
            let refused = file.execute_batch(&statement).unwrap_err();
            let code = refused.sqlite_extended_error_code();
            assert_eq!(code, Some(ffi::SQLITE_CONSTRAINT_TRIGGER), "{statement}");
        }
        for column in ["place", "lot", "at", "kind", "fields"] {
            let drop = format!("ALTER TABLE lot_event DROP COLUMN {column}");
            file.execute_batch(&drop).expect_err(&drop);
        }
    }

    fn leave(&mut self, name: &'c str) {
        let act = self.act(name);
        match text(&act["kind"]) {
            "reopen the file" => self.db = Database::open(&self.path).unwrap(),
            "interrupt an append" => self.interrupt(text(&act["act"])),
            kind => panic!("{kind}"),
        }
    }

    /// `FAIL` keeps the row already inserted, so only the append's transaction takes it back out.
    fn interrupt(&mut self, name: &'c str) {
        let file = Connection::open(&self.path).unwrap();
        file.execute_batch(
            "CREATE TRIGGER interrupt AFTER INSERT ON lot_event
             BEGIN SELECT RAISE(FAIL, 'interrupted'); END",
        )
        .unwrap();
        let answer = self.append(name);
        assert!(matches!(answer, Err(Error::Sqlite(_))), "{answer:?}");
        file.execute_batch("DROP TRIGGER interrupt").unwrap();
    }

    fn expect_unreadable(&self, given: &str, place: u64) {
        let error = self.db.lot(LOT).unwrap_err().to_string();
        let named = error.contains("lot 1") && error.contains(&format!("place {place}"));
        let root = &self.cases["root"][text(&self.cases["given"][given]["from"])];
        let row = &root["rows"][usize::try_from(place).unwrap()];
        let shown = error.contains(text(&row["fields"]));
        assert!(named && !shown, "{error}");
    }

    fn expect_reads(&self, given: &str) {
        let lot = self.db.lot(LOT).unwrap().expect("the lot is recorded");
        let reads = self.cases["given"][given].get("read");
        for (read, expected) in reads.and_then(Value::as_table).into_iter().flatten() {
            match (read.as_str(), expected) {
                // Not replay figures. They are of Code items after `lot-ledger`.
                ("p2_profit_sats" | "referral_commission_sats", _) => {}
                ("reserve_address", name) => {
                    assert_eq!(reserve_address(&lot), self.address(name), "at {given}");
                }
                (_, Value::Table(acts)) => {
                    for (act, expected) in acts {
                        let place = self.ran[act.as_str()].1;
                        let got = read_of_act(&lot, read, place);
                        assert_eq!(&got, expected, "{read} of {act} at {given}");
                    }
                }
                _ => assert_eq!(&read_of_lot(&lot, read), expected, "{read} at {given}"),
            }
        }
    }
}

fn transaction(signed: &Value) -> PayoutTransaction {
    PayoutTransaction {
        signed: "02000000".to_owned(),
        txid: text(&signed["txid"]).to_owned(),
        onchain_fee: sats(&signed["onchain_fee"]),
    }
}

fn rate_png() -> Screenshot {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Screenshot::try_from(&file).unwrap()
}

fn read_of_lot(lot: &Lot, read: &str) -> Value {
    match read {
        "lot" => {
            let state = match lot.state() {
                LotState::Offered => "offered",
                LotState::Open => "open",
                LotState::Closing => "closing",
                LotState::SettlementPending => "settlement pending",
                LotState::Locked => "locked",
                LotState::ClosedAtLoss => "closed at a loss",
            };
            state.into()
        }
        "net_sats" => figure(lot.net_sats().get()),
        "saleable_sats" => figure(lot.saleable_sats().get()),
        "purchase_cost_left" => figure(lot.purchase_cost_left().get()),
        "recovered_fiat" => figure(lot.recovered_fiat().get()),
        "reserved_fiat" => figure(lot.reserved_fiat().get()),
        "custodial_sats" => figure(lot.custodial_sats().get()),
        "acquisition_fee" => fee(lot.acquisition_fee()),
        "custody_reserve_payout" => figure(lot.custody_reserve_payout_sats().get()),
        "gross_profit_sats" => figure(lot.gross_profit_sats().get()),
        _ => panic!("{read}"),
    }
}

fn reserve_address(lot: &Lot) -> MainnetAddress {
    use CustodyReservePayout::{Made, NotMade};
    match lot.custody_reserve_payout() {
        Some(NotMade { address } | Made { address, .. }) => address.clone(),
        payout => panic!("{payout:?}"),
    }
}

fn read_of_act(lot: &Lot, read: &str, place: LotEventId) -> Value {
    match read {
        "sales" => {
            let state = match lot.sale_state(place).unwrap() {
                SaleState::Open { .. } => "open",
                SaleState::CompletedPurchase { .. } => "completed purchase",
                SaleState::Cancelled => "cancelled",
                SaleState::Expired => "expired",
            };
            state.into()
        }
        "onchain_fees" => fee(lot.payout(place).unwrap().onchain_fee()),
        "transactions" => {
            let transaction = lot.payout(place).unwrap().transaction();
            transaction.unwrap().txid.as_str().into()
        }
        _ => panic!("{read}"),
    }
}

fn fee(fee: Option<Sats>) -> Value {
    fee.map_or_else(|| "none".into(), |sats| figure(sats.get()))
}

fn figure<T: TryInto<i64>>(figure: T) -> Value {
    let figure = figure.try_into().ok();
    figure.expect("a figure fits the case data").into()
}
