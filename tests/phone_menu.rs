//! Runs the Phone and Electrum on or off seam of Code item `electrum-rpc`.

#[expect(dead_code, reason = "these cases read no figures and play no P1")]
mod case_desk;
#[expect(dead_code, reason = "these cases take few of its answers")]
mod fake_electrum;
mod onboarded;
mod sends;
mod support;

use std::time::Duration;

use bitcoin_buddy::adapters::electrum_rpc::ElectrumDaemon;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeClock, FakeSignalCli};
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEventId, LotId, Payout, Sending, Time,
};
use bitcoin_buddy::domain::money::Sats;
use case_desk::{Desk, P2};
use fake_electrum::{
    Answer, Call, FIRST, FIRST_TXID, FakeElectrum, NOT_IN_WALLET, NOT_LOADED, SECOND, SECOND_TXID,
    call,
};
use serde_json::json;
use tokio::time::{sleep, timeout};

const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
const THIRD: &str = "0100000001c997a5e56e104102fa209c6a852dd90660a20b2d9c352423edce25857fcd3704000000004847304402204e45e16932b8af514961a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522ec8eca07de4860a4acdd12909d831cc56cbbac4622082221a8768d1d0901ffffffff0200ca9a3b00000000434104ae1a62fe09c5f51b13905f07f06b99a2f7159b2225f374cd378d71302fa28414e7aab37397f554a7df5f142c21c1b7303b8a0626f1baded5c72a704f7e6cd84cac00286bee0000000043410411db93e1dcdb8a016b49840f8c53bc1eb68a382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf9744464f82e160bfa9b8b64f9d4c03f999b8643f656b412a3ac00000000";

const HOUR: i64 = 60 * 60 * 1000;
const WAIT: Duration = Duration::from_secs(20);

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
0. Go back";

const PHONE: &str = "\
1. Analytics export
2. Update signal-cli
3. Info
4. Electrum on or off
0. Go back";

const PHONE_TO_BE_IMPLEMENTED: &str = "\
To be implemented.

1. Analytics export
2. Update signal-cli
3. Info
4. Electrum on or off
0. Go back";

const ELECTRUM_OFF: &str = "\
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const ELECTRUM_ON: &str = "\
Electrum: on

1. Turn on
2. Turn off
0. Go back";

const TURNED_ON: &str = "\
Electrum is on.
Electrum: on

1. Turn on
2. Turn off
0. Go back";

const TURNED_ON_WITH_NO_ANSWER: &str = "\
Electrum is on, but it did not answer. Start it, then load and unlock the wallet.
Electrum: on

1. Turn on
2. Turn off
0. Go back";

const TURNED_OFF: &str = "\
Electrum is off.
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const LOT_1_NOT_CONFIRMED: &str = "\
Electrum is off. These payouts are not confirmed:
Lot 1 — payout batch of 50,000 sats
Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const THREE_NOT_CONFIRMED: &str = "\
Electrum is off. These payouts are not confirmed:
Lot 1 — payout batch of 50,000 sats
Lot 2 — payout batch of 20,000 sats
Lot 3 — custody-reserve payout of 320,000 sats
Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const LOTS_1_AND_3_NOT_CONFIRMED: &str = "\
Electrum is off. These payouts are not confirmed:
Lot 1 — payout batch of 50,000 sats
Lot 3 — custody-reserve payout of 320,000 sats
Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const LOT_2_THEN_LOT_1_NOT_CONFIRMED: &str = "\
Electrum is off. These payouts are not confirmed:
Lot 2 — payout batch of 20,000 sats
Lot 1 — payout batch of 50,000 sats
Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const CANNOT_TELL: &str = "\
Electrum is off. It did not answer, so BB cannot tell which payouts are confirmed.
Before you spend from the inventory wallet by hand, check in Electrum that each payout BB sent is confirmed. One that Electrum does not show is not confirmed. BB broadcasts a payout again only while Electrum is on.
Electrum: off

1. Turn on
2. Turn off
0. Go back";

const BATCH_ACKNOWLEDGED: &str = "\
Payout batch of 50,000 sats acknowledged.

1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back";

const TO_PHONE: &str = "menu 6 4";
const TO_ELECTRUM: &str = "menu 6 4 4";

type OnDesk = Desk<ElectrumDaemon>;

fn shown(desk: &mut OnDesk, texts: &str) -> String {
    let replies = texts.split(' ').map(|text| desk.p2(text));
    replies.last().flatten().unwrap()
}

fn with_electrum_off() -> (FakeElectrum, OnDesk) {
    let fake = FakeElectrum::start();
    let desk = desk_on(&fake);
    (fake, desk)
}

fn desk_on(fake: &FakeElectrum) -> OnDesk {
    Desk::at("desk").with_electrum(fake.daemon())
}

fn starts_again(desk: &mut OnDesk, fake: &FakeElectrum) {
    let bb = Bb::open(&desk.path()).unwrap();
    desk.bb = bb.with_electrum(fake.daemon());
}

fn with_the_purchase() -> (FakeElectrum, OnDesk) {
    let (fake, mut desk) = with_electrum_off();
    desk.runs(&[
        "record_worked_lot",
        "add_p1",
        "p1_opens_small_sale",
        "confirm_small_sale",
    ]);
    desk.bb.turn_on_electrum().unwrap();
    (fake, desk)
}

fn pays_now(desk: &mut OnDesk, lot: LotId) -> LotEventId {
    desk.bb.pay_now(lot, desk.now).unwrap().unwrap()
}

fn with_the_batch_sent() -> (FakeElectrum, OnDesk, LotEventId) {
    let (fake, mut desk) = with_the_purchase();
    let batch = pays_now(&mut desk, LotId(1));
    (fake, desk, batch)
}

fn records_lot(desk: &mut OnDesk, lot: LotId, fiat: u64, sats: u64, send: Sending) {
    desk.runs(&["record_later_lot"]);
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send,
        note: None,
    };
    let sale = desk.bb.record_external_sale(lot, sale, desk.now);
    sale.unwrap().unwrap();
}

fn send_now(recipient: &str) -> Sending {
    Sending::Now {
        recipient: recipient.parse().unwrap(),
    }
}

fn with_three_payouts_sent() -> (FakeElectrum, OnDesk) {
    let (fake, mut desk, _) = with_the_batch_sent();
    records_lot(&mut desk, LotId(2), 4_000, 20_000, send_now(AR0S));
    fake.answers("signtransaction", Answer::Result(json!(SECOND)));
    pays_now(&mut desk, LotId(2));
    records_lot(&mut desk, LotId(3), 80_000, 320_000, Sending::Later);
    fake.answers("signtransaction", Answer::Result(json!(THIRD)));
    let address = RESERVE_ADDRESS.parse().unwrap();
    let given = desk
        .bb
        .give_reserve_address(LotId(3), address, desk.now)
        .unwrap();
    given.unwrap();
    (fake, desk)
}

fn status(txid: &str) -> Call {
    call("get_tx_status", json!({ "txid": txid }))
}

fn is_manual(desk: &OnDesk, payout: LotEventId) -> bool {
    desk.lot().payout(payout).map(Payout::transaction) == Some(None)
}

#[test]
fn desk_4_shows_phone_which_9_repeats_and_0_leaves_for_desk() {
    let (_fake, mut desk) = with_electrum_off();
    let shown = [TO_PHONE, "9", "0"].map(|texts| shown(&mut desk, texts));
    assert_eq!(shown, [PHONE, PHONE, DESK]);
}

#[test]
fn phone_1_2_and_3_answer_to_be_implemented() {
    let (_fake, mut desk) = with_electrum_off();
    shown(&mut desk, TO_PHONE);
    let shown = ["1", "2", "3"].map(|text| shown(&mut desk, text));
    assert_eq!(shown, [PHONE_TO_BE_IMPLEMENTED; 3]);
}

#[test]
fn phone_4_shows_electrum_off_until_p2_turns_it_on_and_9_repeats_it_and_0_shows_phone() {
    let (_fake, mut desk) = with_electrum_off();
    let shown = [TO_ELECTRUM, "9", "0"].map(|texts| shown(&mut desk, texts));
    assert_eq!(shown, [ELECTRUM_OFF, ELECTRUM_OFF, PHONE]);
}

#[test]
fn turn_off_while_electrum_is_off_replies_electrum_is_off() {
    let (_fake, mut desk) = with_electrum_off();
    shown(&mut desk, TO_ELECTRUM);
    assert_eq!(shown(&mut desk, "2"), TURNED_OFF);
}

#[test]
fn turn_on_asks_the_daemon_for_its_version_and_replies_electrum_is_on() {
    let (fake, mut desk) = with_electrum_off();
    shown(&mut desk, TO_ELECTRUM);
    let mut reply = String::new();
    let asked = fake.asked_during(|| reply = shown(&mut desk, "1"));
    assert_eq!(
        (asked, reply.as_str()),
        (vec![call("version", json!({}))], TURNED_ON)
    );
}

#[test]
fn turn_on_with_no_daemon_there_says_so_and_electrum_is_on() {
    let (mut fake, mut desk) = with_electrum_off();
    fake.stops();
    shown(&mut desk, TO_ELECTRUM);
    assert_eq!(shown(&mut desk, "1"), TURNED_ON_WITH_NO_ANSWER);
}

#[test]
fn a_restart_keeps_electrum_on() {
    let (fake, mut desk) = with_electrum_off();
    shown(&mut desk, "menu 6 4 4 1");
    starts_again(&mut desk, &fake);
    assert_eq!(shown(&mut desk, "9"), ELECTRUM_ON);
}

#[test]
fn turn_off_with_no_payout_sent_asks_the_daemon_nothing() {
    let (fake, mut desk) = with_the_purchase();
    shown(&mut desk, TO_ELECTRUM);
    let mut reply = String::new();
    let asked = fake.asked_during(|| reply = shown(&mut desk, "2"));
    assert_eq!((asked, reply.as_str()), (vec![], TURNED_OFF));
}

#[test]
fn pay_now_after_turn_off_returns_a_manual_payout_batch_and_asks_the_daemon_nothing() {
    let (fake, mut desk) = with_the_purchase();
    shown(&mut desk, "menu 6 4 4 2");
    let mut manual = false;
    let asked = fake.asked_during(|| {
        let batch = pays_now(&mut desk, LotId(1));
        manual = is_manual(&desk, batch);
    });
    assert_eq!((manual, asked), (true, vec![]));
}

#[test]
fn a_restart_keeps_electrum_off_and_pay_now_returns_a_manual_payout_batch() {
    let (fake, mut desk) = with_the_purchase();
    shown(&mut desk, "menu 6 4 4 2");
    starts_again(&mut desk, &fake);
    let shown = shown(&mut desk, TO_ELECTRUM);
    let batch = pays_now(&mut desk, LotId(1));
    assert_eq!(
        (shown.as_str(), is_manual(&desk, batch)),
        (ELECTRUM_OFF, true)
    );
}

#[test]
fn turn_off_names_the_sent_batch_with_0_confirmations() {
    let (_fake, mut desk, _) = with_the_batch_sent();
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), LOT_1_NOT_CONFIRMED);
}

#[test]
fn turn_off_names_the_sent_batch_that_is_not_in_the_wallet() {
    let (fake, mut desk, _) = with_the_batch_sent();
    fake.answers_status(FIRST_TXID, Answer::Error(NOT_IN_WALLET));
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), LOT_1_NOT_CONFIRMED);
}

#[test]
fn turn_off_names_the_sent_batch_that_p2_has_acknowledged() {
    let (_fake, mut desk, batch) = with_the_batch_sent();
    let acknowledged = desk
        .bb
        .acknowledge_payout(LotId(1), batch, None, desk.now)
        .unwrap();
    acknowledged.unwrap();
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), LOT_1_NOT_CONFIRMED);
}

#[test]
fn turn_off_does_not_name_the_sent_batch_with_1_confirmation() {
    let (fake, mut desk, _) = with_the_batch_sent();
    fake.reports(FIRST_TXID, 1);
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), TURNED_OFF);
}

#[test]
fn a_second_turn_off_names_no_payout_and_asks_the_daemon_nothing() {
    let (fake, mut desk, _) = with_the_batch_sent();
    shown(&mut desk, "menu 6 4 4 2");
    let mut reply = String::new();
    let asked = fake.asked_during(|| reply = shown(&mut desk, "2"));
    assert_eq!((asked, reply.as_str()), (vec![], TURNED_OFF));
}

#[test]
fn p2_acknowledges_the_sent_batch_after_turn_off_with_no_fee_asked_and_its_2000_sats_stay() {
    let (_fake, mut desk, batch) = with_the_batch_sent();
    shown(&mut desk, "menu 6 4 4 2");
    let reply = shown(&mut desk, "menu 2 1 1 1");
    let fee = desk.lot().payout(batch).unwrap().onchain_fee();
    assert_eq!(
        (reply.as_str(), fee.map(Sats::get)),
        (BATCH_ACKNOWLEDGED, Some(2_000))
    );
}

#[test]
fn turn_off_names_each_unconfirmed_payout_in_the_order_bb_sent_them() {
    let (_fake, mut desk) = with_three_payouts_sent();
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), THREE_NOT_CONFIRMED);
}

#[test]
fn turn_off_leaves_out_lot_2_s_batch_with_1_confirmation() {
    let (fake, mut desk) = with_three_payouts_sent();
    fake.reports(SECOND_TXID, 1);
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), LOTS_1_AND_3_NOT_CONFIRMED);
}

#[test]
fn turn_off_names_lot_2_s_batch_first_when_bb_sent_it_first() {
    let (fake, mut desk) = with_electrum_off();
    records_lot(&mut desk, LotId(1), 4_000, 50_000, send_now(XY2K));
    records_lot(&mut desk, LotId(2), 4_000, 20_000, send_now(AR0S));
    desk.bb.turn_on_electrum().unwrap();
    fake.answers("signtransaction", Answer::Result(json!(FIRST)));
    pays_now(&mut desk, LotId(2));
    fake.answers("signtransaction", Answer::Result(json!(SECOND)));
    pays_now(&mut desk, LotId(1));
    assert_eq!(
        shown(&mut desk, "menu 6 4 4 2"),
        LOT_2_THEN_LOT_1_NOT_CONFIRMED
    );
}

#[test]
fn at_no_answer_about_lot_2_s_batch_turn_off_asks_about_no_other_and_cannot_tell() {
    let (fake, mut desk) = with_three_payouts_sent();
    fake.answers_status(SECOND_TXID, Answer::Closes);
    shown(&mut desk, TO_ELECTRUM);
    let mut reply = String::new();
    let asked = fake.asked_during(|| reply = shown(&mut desk, "2"));
    assert_eq!(
        (asked, reply.as_str()),
        (vec![status(FIRST_TXID), status(SECOND_TXID)], CANNOT_TELL)
    );
}

#[test]
fn with_nothing_on_the_socket_turn_off_cannot_tell() {
    let (mut fake, mut desk, _) = with_the_batch_sent();
    fake.stops();
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), CANNOT_TELL);
}

#[test]
fn with_the_error_wallet_not_loaded_turn_off_cannot_tell() {
    let (fake, mut desk, _) = with_the_batch_sent();
    fake.answers_status(FIRST_TXID, Answer::Error(NOT_LOADED));
    assert_eq!(shown(&mut desk, "menu 6 4 4 2"), CANNOT_TELL);
}

#[test]
fn a_clock_an_hour_after_turn_off_asks_the_daemon_nothing() {
    let (fake, mut desk, _) = with_the_batch_sent();
    shown(&mut desk, "menu 6 4 4 2");
    let asked = fake.asked_during(|| {
        desk.bb.broadcast_again(Time(desk.now.0 + HOUR)).unwrap();
    });
    assert_eq!(asked, []);
}

#[tokio::test]
async fn an_hour_after_turn_on_the_bot_adds_and_broadcasts_the_sent_batch_again() {
    let (fake, mut desk, _) = with_the_batch_sent();
    shown(&mut desk, "menu 6 4 4 2");
    let clock = FakeClock::new(desk.now);
    let signal = FakeSignalCli::bind("tcp://127.0.0.1:0".parse().unwrap(), P2.parse().unwrap());
    let signal = signal.await.unwrap();
    let bb = Bb::open(&desk.path()).unwrap().with_electrum(fake.daemon());
    let bot = SignalCli::connect(signal.url()).await.unwrap();
    tokio::spawn(bot::serve(bot, bb, clock.clone(), NoSpot));
    let before = fake.asked().len();

    signal.send_from_p2s_phone(&P2.parse().unwrap(), "1");
    let turned_on = once_asked(&fake, before, "version").await;
    clock.advance(Duration::from_hours(1));
    let an_hour_later = once_asked(&fake, before + turned_on.len(), "broadcast").await;

    let told = an_hour_later.into_iter();
    let told = told.filter(|(method, _)| method != "get_tx_status");
    let first = json!({ "tx": FIRST });
    assert_eq!(
        (turned_on, told.collect::<Vec<_>>()),
        (
            vec![call("version", json!({}))],
            vec![
                call("addtransaction", first.clone()),
                call("broadcast", first)
            ]
        )
    );
}

/// The daemon signs nothing for a custody-reserve payout. P2 turns Electrum off, and gives another
/// reserve address, which returns that payout to P2.
#[tokio::test]
async fn an_hour_after_bb_returned_a_payout_that_electrum_had_not_signed_the_bot_answers_menu() {
    let (fake, mut desk) = with_electrum_off();
    records_lot(&mut desk, LotId(1), 80_000, 320_000, Sending::Later);
    desk.bb.turn_on_electrum().unwrap();
    fake.answers("paytomany", Answer::Error(NOT_LOADED));
    for address in [RESERVE_ADDRESS, XY2K] {
        let address = address.parse().unwrap();
        let given = desk.bb.give_reserve_address(LotId(1), address, desk.now);
        given.unwrap().unwrap();
        shown(&mut desk, "menu 6 4 4 2");
    }
    let returned = desk
        .lot()
        .custody_reserve_payout()
        .is_some_and(|payout| matches!(payout, CustodyReservePayout::Made { .. }));
    let clock = FakeClock::new(Time(desk.now.0 + HOUR));
    let signal = FakeSignalCli::bind("tcp://127.0.0.1:0".parse().unwrap(), P2.parse().unwrap());
    let signal = signal.await.unwrap();
    let bot = SignalCli::connect(signal.url()).await.unwrap();
    tokio::spawn(bot::serve(bot, desk.bb, clock, NoSpot));

    signal.send_from_p2s_phone(&P2.parse().unwrap(), "menu");
    let answered = async {
        let is_main_menu = |body: &str| body.starts_with("1. Open sales");
        while !signal.sent().iter().any(|sent| is_main_menu(&sent.body)) {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let answered = timeout(Duration::from_secs(5), answered).await.is_ok();
    assert_eq!((returned, answered), (true, true));
}

async fn once_asked(fake: &FakeElectrum, before: usize, method: &str) -> Vec<Call> {
    let waits = async {
        while !fake.asked()[before..]
            .iter()
            .any(|(asked, _)| asked == method)
        {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let _ = timeout(WAIT, waits).await;
    fake.asked().split_off(before)
}
