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
use bitcoin_buddy::ports::ElectrumRpc;
use case_desk::{Desk, P2, WREN};
use fake_electrum::{
    Answer, Call, DEPOSIT_TXID, FIRST, FIRST_TXID, FakeElectrum, Home, NOT_IN_WALLET, NOT_LOADED,
    UNSIGNED, call, login,
};
use serde_json::{Value, json};
use tokio::process::Command;
use tokio::time::{sleep, timeout};

const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
/// Spends the change of `FIRST`.
const SECOND: &str = "02000000000101e4446131284c8ad4f789b45f3001dd7cb6ba4d4d51e9b0c5853304aef0a3c3500000000000fdffffff02204e000000000000160014e8df018c7e326cc253faac7e46cdc51e68542c429065000000000000160014751e76e8199196d454941c45d1b3a323f1433bd601010100000000";
const SECOND_TXID: &str = "238c399aecb9153d0f2f66fe26879a37782b066e692a521d67c5790fd0d624c2";
const NO_PASSWORD: &str =
    "Password required. Unlock the wallet, or add a --password option to your command";

const HOUR: i64 = 60 * 60 * 1000;
/// 168 hours after the lot was recorded.
const A_WEEK_LATER: Time = Time(168 * HOUR);
const TWO_WEEKS_LATER: Time = Time(2 * 168 * HOUR);
const THREE_WEEKS_LATER: Time = Time(3 * 168 * HOUR);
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

/// `desk` with the Electrum plugin on, asking `daemon`.
fn electrum_on<D: ElectrumRpc>(desk: Desk, daemon: D) -> Desk<D> {
    let mut desk = desk.with_electrum(daemon);
    desk.bb.turn_on_electrum().unwrap();
    desk
}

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
    let desk = electrum_on(desk, fake.daemon());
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

/// Records `lot` as the next one, with a send-now external sale of `sats` to `recipient`.
fn records_lot(desk: &mut OnDesk, lot: LotId, sats: u64, recipient: &str) {
    desk.runs(&["record_later_lot"]);
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: sats.into(),
        send: Sending::Now {
            recipient: recipient.parse().unwrap(),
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
    is_sent_an_hour_after("paytomany", Answer::Late(json!(UNSIGNED)));
}

#[test]
fn with_the_answer_to_paytomany_not_whole_within_5_seconds_the_batch_stays_due() {
    is_sent_an_hour_after("paytomany", Answer::Slow(json!(UNSIGNED)));
}

#[test]
fn with_a_signtransaction_answer_that_is_not_a_whole_transaction_the_batch_stays_due() {
    is_sent_an_hour_after("signtransaction", Answer::Result(json!(UNSIGNED)));
}

#[test]
fn an_add_answered_false_counts_as_added_so_the_second_lot_s_batch_is_asked_for() {
    let (fake, mut desk) = with_the_purchase_sent();
    records_lot(&mut desk, LotId(2), 50_000, AR0S);
    fake.answers("addtransaction", Answer::Result(json!(false)));
    let asked = asked_when_the_next_batch_falls_due(&fake, &mut desk, TWO_WEEKS_LATER);
    assert_eq!(told(asked), [add(FIRST), paytomany()]);
}

/// The daemon signs nothing for the batch that falls due, so what it is told is only what comes
/// before the sign.
fn asked_when_the_next_batch_falls_due(
    fake: &FakeElectrum,
    desk: &mut OnDesk,
    due: Time,
) -> Vec<Call> {
    fake.answers("paytomany", Answer::Error(NO_PASSWORD));
    desk.now = due;
    fake.asked_during(|| {
        desk.bb.payouts_due(due).unwrap();
    })
}

/// What a clock one hour later tells the daemon to add and broadcast again.
fn told_an_hour_later(fake: &FakeElectrum, desk: &mut OnDesk) -> Vec<Call> {
    desk.now = an_hour_after(desk.now);
    let asked = fake.asked_during(|| {
        desk.bb.broadcast_again(desk.now).unwrap();
    });
    told(asked)
}

/// The purchase's batch sent, and then lot 2's batch of 20,000 sats, which spends its change. The
/// wallet then holds neither, and does not take the first. Lot 3 has a batch to fall due.
fn with_a_replaced_batch_and_one_that_spends_its_change() -> (FakeElectrum, OnDesk) {
    let (fake, mut desk) = with_the_purchase_sent();
    records_lot(&mut desk, LotId(2), 20_000, AR0S);
    fake.answers("signtransaction", Answer::Result(json!(SECOND)));
    desk.now = TWO_WEEKS_LATER;
    desk.bb.payouts_due(desk.now).unwrap();
    assert_eq!(sent(&desk, LotId(2)), [(SECOND_TXID.to_owned(), 2_000)]);
    records_lot(&mut desk, LotId(3), 50_000, XY2K);
    fake.answers_status(FIRST_TXID, Answer::Error(NOT_IN_WALLET));
    fake.answers_status(SECOND_TXID, Answer::Error(NOT_IN_WALLET));
    fake.answers("addtransaction", Answer::Result(json!(false)));
    (fake, desk)
}

#[test]
fn a_batch_that_spends_the_change_of_a_replaced_one_is_not_added_before_the_third_lot_s_batch() {
    let (fake, mut desk) = with_a_replaced_batch_and_one_that_spends_its_change();
    let asked = asked_when_the_next_batch_falls_due(&fake, &mut desk, THREE_WEEKS_LATER);
    assert_eq!(told(asked), [add(FIRST), paytomany()]);
}

#[test]
fn a_batch_that_spends_the_change_of_a_replaced_one_is_not_added_or_broadcast_an_hour_later() {
    let (fake, mut desk) = with_a_replaced_batch_and_one_that_spends_its_change();
    assert_eq!(
        told_an_hour_later(&fake, &mut desk),
        [add(FIRST), broadcast(FIRST)]
    );
}

#[test]
fn once_the_wallet_takes_the_first_batch_the_one_that_spends_its_change_goes_after_it() {
    let (fake, mut desk) = with_a_replaced_batch_and_one_that_spends_its_change();
    told_an_hour_later(&fake, &mut desk);
    fake.answers_as_at_first();
    assert_eq!(
        told_an_hour_later(&fake, &mut desk),
        [add(FIRST), broadcast(FIRST), add(SECOND), broadcast(SECOND)]
    );
}

#[test]
fn a_batch_of_lot_1_that_spends_the_change_of_an_earlier_batch_of_lot_2_goes_after_it() {
    let fake = FakeElectrum::start();
    let mut desk = electrum_on(Desk::at("desk"), fake.daemon());
    records_lot(&mut desk, LotId(1), 20_000, AR0S);
    records_lot(&mut desk, LotId(2), 50_000, XY2K);
    desk.bb.pay_now(LotId(2), desk.now).unwrap().unwrap();
    fake.answers("signtransaction", Answer::Result(json!(SECOND)));
    desk.bb.pay_now(LotId(1), desk.now).unwrap().unwrap();
    assert_eq!(
        told_an_hour_later(&fake, &mut desk),
        [add(FIRST), broadcast(FIRST), add(SECOND), broadcast(SECOND)]
    );
}

/// The purchase's batch sent, then `deposit` as the answer about the deposit that it spends, with
/// the batch itself not in the wallet. Lot 2 has a batch to fall due.
fn with_the_purchase_sent_and_its_deposit(deposit: Answer) -> (FakeElectrum, OnDesk) {
    let (fake, mut desk) = with_the_purchase_sent();
    records_lot(&mut desk, LotId(2), 50_000, AR0S);
    fake.answers_status(FIRST_TXID, Answer::Error(NOT_IN_WALLET));
    fake.answers_status(DEPOSIT_TXID, deposit);
    (fake, desk)
}

#[test]
fn a_batch_whose_deposit_was_replaced_is_not_added_before_the_second_lot_s_batch() {
    let (fake, mut desk) = with_the_purchase_sent_and_its_deposit(Answer::Error(NOT_IN_WALLET));
    let asked = asked_when_the_next_batch_falls_due(&fake, &mut desk, TWO_WEEKS_LATER);
    assert_eq!(told(asked), [paytomany()]);
}

#[test]
fn a_batch_whose_deposit_was_replaced_is_not_added_or_broadcast_an_hour_later() {
    let (fake, mut desk) = with_the_purchase_sent_and_its_deposit(Answer::Error(NOT_IN_WALLET));
    assert_eq!(told_an_hour_later(&fake, &mut desk), []);
}

#[test]
fn while_the_wallet_is_not_synchronized_the_second_lot_s_batch_waits_and_goes_after_the_first_is_added()
 {
    let (fake, mut desk) = with_the_purchase_sent_and_its_deposit(Answer::Error(NOT_IN_WALLET));
    fake.answers("is_synchronized", Answer::Result(json!(false)));
    let restored = asked_when_the_next_batch_falls_due(&fake, &mut desk, TWO_WEEKS_LATER);
    fake.answers("is_synchronized", Answer::Result(json!(true)));
    fake.reports(DEPOSIT_TXID, 1);
    let due = an_hour_after(TWO_WEEKS_LATER);
    let synchronized = asked_when_the_next_batch_falls_due(&fake, &mut desk, due);
    assert_eq!(
        (told(restored), told(synchronized)),
        (vec![], vec![add(FIRST), paytomany()])
    );
}

/// The first batch is not in the wallet, and the daemon gives `answer` about the last of `txids`.
/// BB asks about each of them in turn and nothing more, and the second lot's batch stays due.
fn waits_for_an_answer_about(txids: &[&str], answer: Answer) {
    let (fake, mut desk) = with_the_purchase_sent_and_its_deposit(Answer::Error(NOT_IN_WALLET));
    fake.answers_status(txids.last().unwrap(), answer);
    let asked = asked_when_the_next_batch_falls_due(&fake, &mut desk, TWO_WEEKS_LATER);
    let status = |txid: &&str| call("get_tx_status", json!({ "txid": txid }));
    let lots = desk.bb.lots().unwrap();
    let still_due = lots[1].1.due_allocations(desk.now).len();
    assert_eq!((asked, still_due), (txids.iter().map(status).collect(), 1));
}

#[test]
fn with_the_error_wallet_not_loaded_about_the_deposit_the_second_lot_s_batch_stays_due() {
    waits_for_an_answer_about(&[FIRST_TXID, DEPOSIT_TXID], Answer::Error(NOT_LOADED));
}

#[test]
fn with_the_error_wallet_not_loaded_about_the_first_batch_the_second_lot_s_batch_stays_due() {
    waits_for_an_answer_about(&[FIRST_TXID], Answer::Error(NOT_LOADED));
}

#[test]
fn a_sent_batch_that_the_daemon_does_not_add_is_still_broadcast_an_hour_later() {
    let (fake, mut desk) = with_the_purchase_sent();
    fake.answers("addtransaction", Answer::Error("could not add transaction"));
    assert_eq!(
        told_an_hour_later(&fake, &mut desk),
        [add(FIRST), broadcast(FIRST)]
    );
}

#[test]
fn with_the_connection_closed_on_the_ask_about_the_deposit_the_second_lot_s_batch_stays_due() {
    waits_for_an_answer_about(&[FIRST_TXID, DEPOSIT_TXID], Answer::Closes);
}

/// The daemon gives `answer` about the deposit that the first batch spends.
fn is_broadcast_and_not_added_an_hour_later(answer: Answer) {
    let (fake, mut desk) = with_the_purchase_sent_and_its_deposit(answer);
    assert_eq!(told_an_hour_later(&fake, &mut desk), [broadcast(FIRST)]);
}

#[test]
fn with_the_error_wallet_not_loaded_about_the_deposit_the_first_batch_is_broadcast_an_hour_later() {
    is_broadcast_and_not_added_an_hour_later(Answer::Error(NOT_LOADED));
}

#[test]
fn with_the_connection_closed_on_the_ask_about_the_deposit_the_first_batch_is_broadcast_an_hour_later()
 {
    is_broadcast_and_not_added_an_hour_later(Answer::Closes);
}

/// P2 skips the comment, after `answers`. Returns the methods BB asks, and the screen.
fn the_confirm_of_a_lot(answers: impl FnOnce(&FakeElectrum)) -> (Vec<String>, Option<String>) {
    let fake = FakeElectrum::start();
    answers(&fake);
    let mut desk = electrum_on(Desk::at("desk"), fake.daemon());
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
    let desk = electrum_on(desk, NoDaemon);
    let p2: SignalNumber = P2.parse().unwrap();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse().unwrap(), p2.clone());
    let fake = fake.await.unwrap();
    let mut bot = Command::new(env!("CARGO_BIN_EXE_bitcoin-buddy"));
    bot.arg("--data").arg(desk.path().parent().unwrap());
    bot.args(["--signal-cli", &fake.url().to_string()]);
    bot.env("HOME", home).kill_on_drop(true);
    bot.stdin(Stdio::null()).stdout(Stdio::null());
    let mut bot = bot.stderr(Stdio::piped()).spawn().unwrap();
    let subscribed = async {
        while !fake.p2_is_subscribed() {
            sleep(PORT_RETRY).await;
        }
    };
    timeout(WAIT, subscribed).await.unwrap();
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
