//! Runs the reach-the-daemon and start seams of Code item `electrum-rpc`: what BB asks a fake
//! Electrum daemon at the wire, and what BB records from its answers.

#[expect(dead_code, reason = "these cases read no figures and play no P1")]
mod case_desk;
mod fake_electrum;
mod onboarded;
mod sends;
mod support;

use std::fs;
use std::io;
use std::net::TcpListener;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use bitcoin_buddy::adapters::electrum_rpc::{ElectrumDaemon, NoDaemon};
use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::dev::FakeSignalCli;
use bitcoin_buddy::domain::SignalNumber;
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{ExternalSale, LotEvent, LotId, Sending, Time};
use bitcoin_buddy::domain::money::Sats;
use case_desk::{Desk, P2, WREN};
use fake_electrum::{
    Answer, Call, FIRST, FIRST_TXID, FakeElectrum, Home, NOT_IN_WALLET, UNSIGNED, call, login,
};
use serde_json::{Value, json};
use tokio::process::Command;
use tokio::time::{sleep, timeout};

const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const NO_PASSWORD: &str =
    "Password required. Unlock the wallet, or add a --password option to your command";

const HOUR: i64 = 60 * 60 * 1000;
/// 168 hours after the lot was recorded.
const A_WEEK_LATER: Time = Time(168 * HOUR);
const WAIT: Duration = Duration::from_secs(20);
const PORT_WAIT: Duration = Duration::from_secs(10);
const PORT_RETRY: Duration = Duration::from_millis(20);

const TO_THE_COMMENT_MENU: [&str; 9] = [
    "menu",
    "3",
    "1",
    "1066666",
    "7500000",
    "8000000",
    "1",
    "p2-lot@fixture",
    "2",
];

const CONFIRM_WITH_THE_DEPOSIT_ADDRESS: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat account: p2-lot@fixture
Not offered
No comment
Deposit address: bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

1. Confirm
0. Go back";

const NO_DEPOSIT_ADDRESS: &str = "\
7/7 Electrum gave no deposit address.

1. Retry
0. Go back";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

type OnDesk = Desk<ElectrumDaemon>;

/// The worked lot open, with the P1's completed self-custody purchase of 50,000 sats to `XY2K`.
fn with_the_purchase() -> (FakeElectrum, OnDesk) {
    let fake = FakeElectrum::start();
    let mut desk = Desk::at("desk");
    desk.runs(&[
        "record_worked_lot",
        "add_p1",
        "p1_opens_small_sale",
        "confirm_small_sale",
    ]);
    let desk = desk.with_electrum_on(fake.daemon());
    (fake, desk)
}

/// That purchase sent at 168 hours.
fn with_the_purchase_sent() -> (FakeElectrum, OnDesk) {
    let (fake, desk) = with_the_purchase();
    let mut desk = desk;
    desk.now = A_WEEK_LATER;
    desk.bb.payouts_due(desk.now).unwrap();
    assert_eq!(sent(&desk, LotId(1)), [the_purchase_sent()]);
    (fake, desk)
}

/// The next lot, recorded now, with a send-now external sale of 50,000 sats.
fn with_another_lot(desk: &mut OnDesk, lot: LotId) {
    desk.runs(&["record_later_lot"]);
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: AR0S.parse().unwrap(),
        },
        note: None,
    };
    let sale = desk.bb.record_external_sale(lot, sale, desk.now);
    sale.unwrap().unwrap();
}

/// The txid and the on-chain fee of each payout sent from `lot`, in the order they were made.
fn sent(desk: &OnDesk, lot: LotId) -> Vec<(String, u128)> {
    let events = Database::open(&desk.path()).unwrap().lot_events(lot);
    let events = events.unwrap().into_iter();
    let sent = events.filter_map(|(.., event)| match event {
        LotEvent::PayoutBatch { sent, .. } | LotEvent::CustodyReservePayout { sent } => sent,
        _ => None,
    });
    sent.map(|sent| (sent.txid, sent.onchain_fee.get()))
        .collect()
}

fn the_purchase_sent() -> (String, u128) {
    (FIRST_TXID.to_owned(), 2_000)
}

fn an_hour_after(time: Time) -> Time {
    Time(time.0 + HOUR)
}

fn add(signed: &str) -> Call {
    call("addtransaction", json!({ "tx": signed }))
}

fn broadcast(signed: &str) -> Call {
    call("broadcast", json!({ "tx": signed }))
}

/// The adds and broadcasts among `asked`, and the name of each `paytomany`.
fn told(asked: Vec<Call>) -> Vec<Call> {
    let told = asked.into_iter().filter_map(|(method, params)| {
        let params = match method.as_str() {
            "addtransaction" | "broadcast" => params,
            "paytomany" => Value::Null,
            _ => return None,
        };
        Some((method, params))
    });
    told.collect()
}

fn paytomany() -> Call {
    call("paytomany", Value::Null)
}

#[test]
fn the_due_batch_is_asked_for_with_no_fee_wallet_or_password_and_then_signed_added_and_broadcast() {
    let (fake, mut desk) = with_the_purchase();
    let asked = fake.asked_during(|| {
        desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    });
    let outputs = json!([[XY2K, "0.0005"]]);
    assert_eq!(
        asked,
        [
            call("paytomany", json!({ "outputs": outputs, "unsigned": true })),
            call("deserialize", json!({ "tx": UNSIGNED })),
            call("signtransaction", json!({ "tx": UNSIGNED })),
            add(FIRST),
            broadcast(FIRST),
        ]
    );
}

#[test]
fn the_sent_batch_is_recorded_with_the_signed_transaction_s_txid_and_a_fee_of_2000_sats() {
    let (_fake, mut desk) = with_the_purchase();
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(sent(&desk, LotId(1)), [the_purchase_sent()]);
}

#[test]
fn an_amount_is_asked_for_in_bitcoin_as_text() {
    let in_bitcoin = [1, 20_000, 100_000_000, 123_456_789, 2_100_000_000_000_000]
        .map(|sats| Sats::from(sats).in_bitcoin());
    assert_eq!(
        in_bitcoin,
        ["0.00000001", "0.0002", "1", "1.23456789", "21000000"]
    );
}

#[test]
fn with_rpcport_7777_in_the_config_a_listener_there_gets_no_connection() {
    let listener = bind_7777();
    listener.set_nonblocking(true).unwrap();
    let (fake, mut desk) = with_the_purchase();
    let mut config = login();
    config["rpcport"] = json!(7777);
    fake.home.configures(&config);
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let connection = listener.accept().map(drop).map_err(|err| err.kind());
    assert_eq!(
        (sent(&desk, LotId(1)), connection),
        (vec![the_purchase_sent()], Err(io::ErrorKind::WouldBlock))
    );
}

/// Port 7777 is shared with other test runs.
fn bind_7777() -> TcpListener {
    let deadline = Instant::now() + PORT_WAIT;
    loop {
        match TcpListener::bind("127.0.0.1:7777") {
            Err(err) if err.kind() == io::ErrorKind::AddrInUse && Instant::now() < deadline => {
                thread::sleep(PORT_RETRY);
            }
            bound => return bound.unwrap(),
        }
    }
}

#[test]
fn a_sent_batch_not_in_the_wallet_is_added_and_broadcast_an_hour_later_and_not_once_it_confirms() {
    let (fake, desk) = with_the_purchase_sent();
    let an_hour_later = an_hour_after(desk.now);
    fake.answers_status(FIRST_TXID, Answer::Error(NOT_IN_WALLET));
    let not_in_wallet = fake.asked_during(|| {
        desk.bb.broadcast_again(an_hour_later).unwrap();
    });
    fake.reports(FIRST_TXID, 1);
    let confirmed = fake.asked_during(|| {
        desk.bb
            .broadcast_again(an_hour_after(an_hour_later))
            .unwrap();
    });
    assert_eq!(
        (told(not_in_wallet), told(confirmed)),
        (vec![add(FIRST), broadcast(FIRST)], vec![])
    );
}

/// The batch falls due after `fails`, and BB records nothing. An hour later, after `recovers`, BB
/// sends it.
fn is_sent_an_hour_later(
    fails: impl FnOnce(&mut FakeElectrum),
    recovers: impl FnOnce(&mut FakeElectrum),
) {
    let (mut fake, mut desk) = with_the_purchase();
    fails(&mut fake);
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let recorded = sent(&desk, LotId(1));
    recovers(&mut fake);
    desk.bb.payouts_due(an_hour_after(A_WEEK_LATER)).unwrap();
    assert_eq!(
        (recorded, sent(&desk, LotId(1))),
        (vec![], vec![the_purchase_sent()])
    );
}

fn is_sent_an_hour_after(method: &str, answer: Answer) {
    is_sent_an_hour_later(
        |fake| fake.answers(method, answer),
        |fake| fake.answers_as_at_first(),
    );
}

#[test]
fn with_nothing_on_the_socket_the_batch_stays_due() {
    is_sent_an_hour_later(FakeElectrum::stops, FakeElectrum::starts_again);
}

#[test]
fn with_no_config_the_batch_stays_due() {
    is_sent_an_hour_later(
        |fake| fs::remove_file(fake.home.config()).unwrap(),
        |fake| fake.home.configures(&login()),
    );
}

#[test]
fn with_another_rpcpassword_the_batch_stays_due() {
    let other = json!({ "rpcuser": "user", "rpcpassword": "other" });
    is_sent_an_hour_later(
        |fake| fake.home.configures(&other),
        |fake| fake.home.configures(&login()),
    );
}

#[test]
fn with_an_error_to_paytomany_the_batch_stays_due() {
    is_sent_an_hour_after("paytomany", Answer::Error(NO_PASSWORD));
}

#[test]
fn with_an_html_page_for_paytomany_the_batch_stays_due() {
    is_sent_an_hour_after("paytomany", Answer::HtmlPage);
}

#[test]
fn with_the_answer_to_paytomany_held_for_more_than_5_seconds_the_batch_stays_due() {
    is_sent_an_hour_after("paytomany", Answer::Held);
}

#[test]
fn with_the_answer_to_paytomany_not_whole_within_5_seconds_the_batch_stays_due() {
    is_sent_an_hour_after("paytomany", Answer::Dripped(json!(UNSIGNED)));
}

#[test]
fn with_a_signtransaction_answer_that_is_not_a_whole_transaction_the_batch_stays_due() {
    is_sent_an_hour_after("signtransaction", Answer::Result(json!(UNSIGNED)));
}

#[test]
fn an_add_answered_false_counts_as_added_so_the_second_lot_s_batch_is_asked_for() {
    let (fake, mut desk) = with_the_purchase_sent();
    with_another_lot(&mut desk, LotId(2));
    fake.reports(FIRST_TXID, 0);
    fake.answers("addtransaction", Answer::Result(json!(false)));
    fake.answers("paytomany", Answer::Error(NO_PASSWORD));
    let asked = fake.asked_during(|| {
        desk.bb.payouts_due(Time(2 * A_WEEK_LATER.0)).unwrap();
    });
    assert_eq!(told(asked), [add(FIRST), paytomany()]);
}

/// P2 skips the comment, after `answers`. Returns the methods BB asks, and the screen.
fn the_confirm_of_a_lot(answers: impl FnOnce(&FakeElectrum)) -> (Vec<String>, Option<String>) {
    let fake = FakeElectrum::start();
    answers(&fake);
    let mut desk = Desk::at("desk").with_electrum_on(fake.daemon());
    for text in TO_THE_COMMENT_MENU {
        desk.p2(text);
    }
    let mut shown = None;
    let asked = fake.asked_during(|| shown = desk.p2("2"));
    (asked.into_iter().map(|(method, _)| method).collect(), shown)
}

#[test]
fn a_synchronized_wallet_s_unused_address_is_the_deposit_address_on_the_confirm() {
    let (asked, shown) = the_confirm_of_a_lot(|_| {});
    assert_eq!(
        (asked, shown.as_deref()),
        (
            vec!["is_synchronized".to_owned(), "getunusedaddress".to_owned()],
            Some(CONFIRM_WITH_THE_DEPOSIT_ADDRESS)
        )
    );
}

#[test]
fn with_null_for_the_unused_address_the_confirm_says_electrum_gave_no_deposit_address() {
    let (_, shown) =
        the_confirm_of_a_lot(|fake| fake.answers("getunusedaddress", Answer::Result(Value::Null)));
    assert_eq!(shown.as_deref(), Some(NO_DEPOSIT_ADDRESS));
}

#[test]
fn a_wallet_that_is_not_synchronized_is_not_asked_for_an_address() {
    let (asked, shown) =
        the_confirm_of_a_lot(|fake| fake.answers("is_synchronized", Answer::Result(json!(false))));
    assert_eq!(
        (asked, shown.as_deref()),
        (vec!["is_synchronized".to_owned()], Some(NO_DEPOSIT_ADDRESS))
    );
}

/// Starts `bitcoin-buddy` in `home`, on a desk with the plugin on, and has a P1 send `trade`.
/// Returns the reply, and what BB wrote on stderr.
async fn starts_and_answers_trade(home: &Path) -> (Option<String>, String) {
    let mut desk = Desk::at("desk");
    desk.runs(&["add_p1"]);
    desk.p2("menu");
    let desk = desk.with_electrum_on(NoDaemon);
    let p2: SignalNumber = P2.parse().unwrap();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse().unwrap(), p2.clone());
    let fake = fake.await.unwrap();
    let mut bot = Command::new(env!("CARGO_BIN_EXE_bitcoin-buddy"));
    bot.arg("--data").arg(desk.path().parent().unwrap());
    bot.args(["--signal-cli", &fake.url().to_string()]);
    bot.env("HOME", home).kill_on_drop(true);
    bot.stdin(Stdio::null()).stdout(Stdio::null());
    let mut bot = bot.stderr(Stdio::piped()).spawn().unwrap();
    let connected = async {
        while fake.connections() < 1 {
            sleep(PORT_RETRY).await;
        }
    };
    timeout(WAIT, connected).await.unwrap();
    let friend = SignalCli::connect_as(fake.url(), WREN.parse().unwrap());
    let mut friend = friend.await.unwrap();
    friend.send(&p2, "trade").await.unwrap();
    let reply = timeout(WAIT, friend.receive()).await.unwrap().unwrap();
    bot.start_kill().unwrap();
    let stderr = bot.wait_with_output().await.unwrap().stderr;
    (reply.text, String::from_utf8(stderr).unwrap())
}

#[tokio::test]
async fn with_nothing_on_the_socket_bitcoin_buddy_says_so_on_stderr_and_answers_trade() {
    let home = Home::fresh();
    let (reply, stderr) = starts_and_answers_trade(home.path()).await;
    assert_eq!(
        (reply.as_deref(), stderr.as_str()),
        (
            Some(P1_MENU),
            "The Electrum daemon did not answer. The Electrum plugin stays on.\n"
        )
    );
}

#[tokio::test]
async fn with_the_daemon_there_bitcoin_buddy_asks_for_its_version_and_writes_no_line() {
    let fake = FakeElectrum::start();
    let (_, stderr) = starts_and_answers_trade(fake.home.path()).await;
    assert_eq!(
        (fake.asked(), stderr.as_str()),
        (vec![call("version", json!({}))], "")
    );
}
