//! Steps the real `Bb` through runs of `model/Traces.tla`, read from standard input, and compares
//! the tables `screen`, `awaiting_screen`, `outbound`, and `inbox` with the model after each step.

use std::collections::BTreeMap;
use std::io::{self, BufRead as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs, process};

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::{Answer, Reason};
use bitcoin_buddy::application::{Bb, Due, Outbound, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{
    CustodyMode, LotId, Offering, Recorded, SaleState, Screenshot, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::sale::{SaleRef, open_sale_of};
use bitcoin_buddy::domain::{File, Message, NewP1, Sender};
use rusqlite::{Connection, OptionalExtension as _};

const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";
const BEAS_ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
/// Past every wait in the queue: 15 seconds for each P1, and 60 after a network failure.
const TEN_MINUTES: i64 = 10 * 60 * 1000;
const TWENTY_FOUR_HOURS: i64 = 24 * 60 * 60 * 1000;

fn main() -> ExitCode {
    let folder = env::temp_dir().join(format!("shown-screen-replay-{}", process::id()));
    fs::create_dir(&folder).expect("a new folder");
    let outcome = replay_all(&folder);
    fs::remove_dir_all(&folder).expect("the folder this run made");
    match outcome {
        Ok(steps) => {
            let runs: Vec<_> = steps
                .iter()
                .map(|(step, n)| format!("{step} {n}"))
                .collect();
            println!("steps replayed: {}", runs.join(", "));
            ExitCode::SUCCESS
        }
        Err(difference) => {
            println!("{difference}");
            ExitCode::FAILURE
        }
    }
}

fn replay_all(folder: &Path) -> Result<BTreeMap<String, u32>, String> {
    let start = folder.join("start.db");
    let sends_before = set_up(&start);
    let mut steps = BTreeMap::new();
    let mut runs = 0;
    for line in io::stdin().lock().lines() {
        let line = line.expect("TLC writes UTF-8");
        let Some(run) = line.trim_matches('"').strip_prefix("TRACE;") else {
            continue;
        };
        runs += 1;
        let path = folder.join(format!("{runs}.db"));
        fs::copy(&start, &path).expect("a copy of the database");
        let mut replay = Replay::new(path, sends_before);
        let mut done = vec![];
        let mut last = "";
        for step in run.split(';') {
            let (label, expected) = step.split_once('|').expect("a label and a state");
            done.push(label);
            last = expected;
            let found = replay.step(label);
            if found.as_ref().is_ok_and(Option::is_none) {
                continue;
            }
            let found = found.map_or_else(|why| why, Option::unwrap_or_default);
            compare(runs, &done, expected, &found)?;
            let name = match label.split_once(' ') {
                Some((
                    name @ ("release" | "sale" | "p2-cancel" | "confirm-fiat" | "expire"
                    | "deactivate" | "ignore"),
                    _,
                )) => name,
                _ => label,
            };
            *steps.entry(name.to_owned()).or_insert(0) += 1;
        }
        if replay.read.is_some() {
            // The stop stores the message, and only a running BB says which send is next.
            replay.stop();
            replay.step("start")?;
            compare(runs, &done, last, &replay.state())?;
        }
    }
    if runs == 0 {
        return Err("TLC printed no run".to_owned());
    }
    steps.insert("runs".to_owned(), runs);
    Ok(steps)
}

fn compare(run: u32, done: &[&str], expected: &str, found: &str) -> Result<(), String> {
    if found == expected {
        return Ok(());
    }
    Err(format!(
        "The code and the model differ on run {run}, after these steps:\n  {}\n\
         model: {expected}\ncode:  {found}",
        done.join("\n  "),
    ))
}

struct Replay {
    path: PathBuf,
    tables: Connection,
    /// None while BB is stopped.
    bb: Option<Bb>,
    in_flight: Option<Outbound>,
    /// Read by the bot, and not yet given to `Bb::receive`, which stores and answers it.
    read: Option<Message>,
    now: Time,
    sends_before: i64,
    /// The lot of the latest offers. A P1's offer is never of an earlier one.
    offered: Option<LotId>,
}

impl Replay {
    fn new(path: PathBuf, sends_before: i64) -> Self {
        Self {
            bb: Some(Bb::open(&path).expect("the database opens")),
            tables: Connection::open(&path).expect("the database opens"),
            path,
            in_flight: None,
            read: None,
            now: Time(0),
            sends_before,
            offered: None,
        }
    }

    /// The tables after the step, or none while a message is read and not answered: the model
    /// stores it as it is read, and `Bb::receive` stores and answers it in one call. The step that
    /// answers it, or the stop before that, is then compared.
    fn step(&mut self, label: &str) -> Result<Option<String>, String> {
        let words: Vec<_> = label.split(' ').collect();
        match words[..] {
            ["clock"] => self.now.0 += TEN_MINUTES,
            ["start"] => self.bb = Some(Bb::open(&self.path).expect("the database opens")),
            ["stop"] => self.stop(),
            ["read", from, text] => {
                self.read = Some(message(from, text));
                return Ok(None);
            }
            ["ignore", from, text] => {
                let (now, message) = (self.now, message(from, text));
                let ignored = self.running().receive(&message, &FakeClock::new(now), &NoSpot);
                ignored.map_err(|err| format!("BB did not read it: {err}"))?;
            }
            ["answer" | "act" | "accept" | "ive-paid" | "cancel"] => {
                let (now, read) = (self.now, self.read.take());
                let bb = self.running();
                match read {
                    Some(message) => bb.receive(&message, &FakeClock::new(now), &NoSpot),
                    None => bb.answer_read(now, &FakeClock::new(now), &NoSpot),
                }
                .map_err(|err| format!("BB did not answer: {err}"))?;
            }
            ["release", id, to] => {
                let now = self.now;
                let Due::Send(send) = self.running().due(now).expect("the queue reads") else {
                    return Err(format!("BB releases nothing, and the model releases {id}"));
                };
                if send.to().as_str() != number(to) {
                    return Err(format!("BB releases a send to {}", send.to()));
                }
                let released = self.model_id(&id_of(&send));
                if released.to_string() != id {
                    return Err(format!("BB releases send {released}"));
                }
                self.in_flight = Some(send);
            }
            ["offers"] => {
                let now = self.now;
                let recorded = self.running().record_lot(lot(offered()), now);
                let recorded = recorded.expect("the lot records");
                self.offered = Some(recorded.expect("no plugin to ask").lot);
            }
            ["sale", p1] => {
                let (now, p1) = (self.now, number(p1).parse().expect("a fixture number"));
                let request = Request::Fiat(10_000.into());
                let spot = FixedSpot::new(Some(price(8_000_000.into())));
                let address = Some(BEAS_ADDRESS.parse().expect("a mainnet address"));
                let opened = self.running().open_sale(&p1, request, address, now, &spot);
                let opened = opened.expect("it writes");
                assert!(
                    matches!(opened, Some(SaleOutcome::Opened { .. })),
                    "a sale opens on the lot that is not offered: {opened:?}"
                );
                // With a kept spot, `1` on the P1 main menu would open Buy, which the model has not.
                let forget = self.tables.execute("DELETE FROM kept_spot", ());
                forget.expect("it writes");
            }
            ["p2-cancel", p1] => {
                let (now, sale) = (self.now, self.open_sale_of(number(p1)));
                let cancelled = self.running().cancel_sale(sale, now).expect("it writes");
                assert!(cancelled.is_some(), "P2 cancels an open sale");
            }
            ["confirm-fiat", p1] => {
                let (now, sale) = (self.now, self.open_sale_of(number(p1)));
                let confirmed = self.running().confirm_fiat(sale, now).expect("it writes");
                assert!(confirmed.is_some(), "P2 confirms the fiat of an open sale");
            }
            ["expire", p1] => {
                let sale = self.open_sale_of(number(p1));
                // Only this command's time moves, so that no held send falls due.
                let due = Time(self.now.0 + TWENTY_FOUR_HOURS);
                let next = self.running().sale_expiry_due(due).expect("it writes");
                assert_eq!(next, None, "the clock passed every sale expiry");
                let lots = self.running().lots().expect("the lots read");
                let (_, lot) = lots.iter().find(|(lot, _)| *lot == sale.lot).expect("its lot");
                assert_eq!(lot.sale_state(sale.sale), Some(SaleState::Expired));
            }
            ["deactivate", p1] => {
                let p1 = number(p1).parse().expect("a fixture number");
                let deactivated = self.running().deactivate_p1(&p1).expect("it writes");
                assert!(
                    deactivated.is_some(),
                    "a P1 with no open sale is deactivated"
                );
            }
            ["announce"] => {
                let now = self.now;
                self.running()
                    .announce("Desk note", None, now)
                    .expect("it queues");
            }
            ["accepted"] => self.answered(&Answer::Accepted),
            ["network", "failure"] => self.answered(&rejected(Reason::NetworkFailure)),
            ["other", "rejection"] => self.answered(&rejected(Reason::Other)),
            _ => return Err(format!("no such step: {label}")),
        }
        Ok(self.read.is_none().then(|| self.state()))
    }

    const fn running(&mut self) -> &mut Bb {
        self.bb
            .as_mut()
            .expect("the model steps BB only while it runs")
    }

    fn open_sale_of(&mut self, number: &str) -> SaleRef {
        let bb = self.running();
        let p1s = bb.p1s().expect("the P1s read");
        let p1 = p1s
            .iter()
            .find(|(_, p1)| p1.signal_number.as_str() == number);
        let (id, _) = p1.expect("a P1 of this run");
        let lots = bb.lots().expect("the lots read");
        let open = open_sale_of(*id, &lots);
        open.expect("in the model, only an open sale ends").sale
    }

    fn answered(&mut self, answer: &Answer) {
        let (now, send) = (self.now, self.in_flight.take());
        let send = send.expect("the model answers only a posted send");
        self.running()
            .answered(send, answer, now)
            .expect("it writes");
    }

    /// A message read and not answered is one BB stored, and then stopped before the write that
    /// answers it completes. A fault on that write's last statement is that stop.
    fn stop(&mut self) {
        if let Some(message) = self.read.take() {
            let fault = "CREATE TRIGGER fault BEFORE DELETE ON inbox
                BEGIN SELECT RAISE(ABORT, 'BB stops'); END";
            self.tables.execute_batch(fault).expect("the fault is set");
            let now = self.now;
            let stopped = self.running().receive(&message, &FakeClock::new(now), &NoSpot);
            assert!(stopped.is_err(), "the fault stops the write");
            self.tables
                .execute_batch("DROP TRIGGER fault")
                .expect("the fault is gone");
        }
        self.bb = None;
        self.in_flight = None;
    }

    /// As `Log` in Traces.tla writes it.
    fn state(&self) -> String {
        let sender = |number: &str| {
            let screen = self.one("SELECT screen FROM screen WHERE sender = ?1", number);
            let kind = match screen.as_deref() {
                None => "none",
                Some(screen) if screen.contains("\"screen\":\"Offer") => {
                    let lot = self.offered.map(|lot| format!("\"lot\":{},", lot.0));
                    if !lot.is_some_and(|lot| screen.contains(&lot)) {
                        "offer-of-another-lot"
                    } else if screen.contains("\"screen\":\"Offer: address\"") {
                        "prompt"
                    } else {
                        "offer"
                    }
                }
                Some(screen) if screen.contains("\"screen\":\"Buy: pay\"") => "sale",
                Some(screen) if screen.contains("\"screen\":\"Buy: paid\"") => "paid",
                Some(_) => "menu",
            };
            let awaiting = "SELECT CAST(send AS TEXT) FROM awaiting_screen WHERE sender = ?1";
            let send = self
                .one(awaiting, number)
                .map_or(0, |send| self.model_id(&send));
            format!("{kind}:{send}")
        };
        let mut queue = self
            .tables
            .prepare("SELECT CAST(id AS TEXT), recipient, not_before FROM outbound ORDER BY id")
            .expect("the outbound queue reads");
        let queue = queue.query_map((), |row| {
            let (id, to, not_before) = <(String, String, i64)>::try_from(row)?;
            // Any other number stays as it is, and differs from the model.
            let name = match to.as_str() {
                ADA => "ada",
                BEA => "bea",
                other => other,
            };
            let due = if not_before <= self.now.0 {
                "due"
            } else {
                "held"
            };
            Ok(format!("/{}:{name}:{due}", self.model_id(&id)))
        });
        let queue: String = queue
            .expect("the outbound queue reads")
            .collect::<Result<_, _>>()
            .expect("the outbound queue reads");
        let inbox = "SELECT CAST(count(*) AS TEXT) FROM inbox WHERE ?1 = ?1";
        let inbox = self.one(inbox, "").expect("a count is one row");
        let next = self.bb.as_ref().map_or_else(
            || "stopped".to_owned(),
            |bb| match bb.due(self.now).expect("the queue reads") {
                Due::Send(send) => self.model_id(&id_of(&send)).to_string(),
                Due::At(_) | Due::Nothing => "0".to_owned(),
            },
        );
        format!("{} {} {queue} {inbox} {next}", sender(ADA), sender(BEA))
    }

    /// The one text `sql` reads for `value`, or none when no row has it.
    fn one(&self, sql: &str, value: &str) -> Option<String> {
        let row = self.tables.query_row(sql, (value,), |row| row.get(0));
        row.optional().expect("the tables read")
    }

    fn model_id(&self, id: &str) -> i64 {
        id.parse::<i64>().expect("an id is a whole number") - self.sends_before
    }
}

/// Its id in `outbound`, which BB shows only in a send's debug text.
fn id_of(send: &Outbound) -> String {
    let shown = format!("{send:?}");
    let id = shown
        .split_once("id: SendId(")
        .and_then(|(_, rest)| rest.split_once(')'));
    id.expect("a send's debug text has its id").0.to_owned()
}

/// Ada in custody mode and Bea in self-custody, onboarded, with no screen and an empty queue, and one lot that is not offered, for
/// a sale. Returns the ids used so far.
fn set_up(path: &Path) -> i64 {
    let mut bb = Bb::open(path).expect("the database opens");
    let recorded = bb.record_lot(lot(Offering::NotOffered), Time(0));
    recorded
        .expect("the lot records")
        .expect("no plugin to ask");
    for (number, name, custody_mode, who_holds_it) in [
        (ADA, "Ada", CustodyMode::Custody, "You hold it"),
        (BEA, "Bea", CustodyMode::SelfCustody, "I hold it"),
    ] {
        let p1 = NewP1 {
            signal_number: number.parse().expect("a fixture number"),
            display_name: name.to_owned(),
            nickname: name.to_owned(),
            base_premium: "4%".parse().expect("a percent"),
            introduction: None,
            default_trade_amount: 10_000.into(),
            custody_mode,
        };
        bb.add_p1(p1).expect("it writes").expect("a new P1");
        for text in [
            "start",
            "sip",
            "4 years",
            "Bitcoin only",
            "Signal only",
            who_holds_it,
        ] {
            accept_every_send(&mut bb);
            let message = message_from(number, text);
            bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot).expect("it writes");
        }
        accept_every_send(&mut bb);
    }
    drop(bb);
    let tables = Connection::open(path).expect("the database opens");
    let waiting = "SELECT (SELECT count(*) FROM screen) + (SELECT count(*) FROM awaiting_screen)
        + (SELECT count(*) FROM outbound)";
    let waiting: i64 = tables
        .query_row(waiting, (), |row| row.get(0))
        .expect("it reads");
    assert_eq!(
        waiting, 0,
        "each run starts with no screen and an empty queue"
    );
    tables
        .execute_batch("PRAGMA journal_mode = DELETE")
        .expect("one file to copy");
    let last = "SELECT max(seq) FROM sqlite_sequence WHERE name = 'outbound'";
    tables.query_row(last, (), |row| row.get(0)).unwrap_or(0)
}

fn accept_every_send(bb: &mut Bb) {
    while let Due::Send(send) = bb.due(Time(0)).expect("the queue reads") {
        bb.answered(send, &Answer::Accepted, Time(0))
            .expect("it writes");
    }
}

fn price(fiat: Fiat) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat).expect("a price")
}

fn offered() -> Offering {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Offering::Offered(Screenshot::try_from(&file).expect("an image"))
}

fn lot(offering: Offering) -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        purchase_cost: 80_000.into(),
        acquisition_price: price(7_500_000.into()),
        base_price: price(8_000_000.into()),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering,
        comment: None,
    }
}

fn rejected(reason: Reason) -> Answer {
    Answer::Rejected {
        code: -1,
        message: "Failed to send message".to_owned(),
        reason,
    }
}

fn number(name: &str) -> &'static str {
    if name == "ada" { ADA } else { BEA }
}

/// `1` accepts an offer, and `2` repeats it. On the P1 main menu, with no spot, each shows that menu
/// again. On the pay screen `1` is I've paid and `2` is Cancel. An address prompt refuses both. `0` is
/// Back, which the pay screen has not.
fn message(from: &str, text: &str) -> Message {
    let typed = match text {
        "one" => "1",
        "two" => "2",
        "back" => "0",
        _ => "trade",
    };
    message_from(number(from), typed)
}

fn message_from(number: &str, text: &str) -> Message {
    Message {
        sender: Sender::Other(number.parse().expect("a fixture number")),
        text: Some(text.to_owned()),
        files: vec![],
    }
}
