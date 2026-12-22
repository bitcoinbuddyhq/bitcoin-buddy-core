//! Runs the Payouts and Pay now rows of Code item `electrum-send`, with the Electrum plugin on.

#[expect(dead_code, reason = "these cases play no P1 and read no sale")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::dev::{FixtureDaemon, SignAnswer, Told};
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEvent, LotEventId, LotId, LotState, Sending, Time,
};
use bitcoin_buddy::domain::money::Sats;
use case_desk::Desk;

const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";

const AAAA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

const HOUR: i64 = 60 * 60 * 1000;
const A_WEEK_LATER: Time = Time(168 * HOUR);

const PAYOUTS: &str = "\
1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back";

const THE_PURCHASE_S_BATCHES: &str = "\
Choose the payout batch to open.

1. Lot 1 — 50,000 sats
0. Go back";

const THE_PURCHASE_S_BATCH: &str = "\
Lot 1 — payout batch of 50,000 sats
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh — 50,000 sats

1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back";

const RESTORED_LOT_S_BATCH: &str = "\
Lot 1 — payout batch of 50,000 sats
This lot was restored. Check the inventory wallet before you pay.
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 50,000 sats

1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back";

const FEE_PROMPT: &str = "\
Enter the on-chain fee in sats.

0. Go back";

const CONFIRM_THE_RESTORED_LOT_S_FEE: &str = "\
Acknowledge this payout batch of lot 1.
Payout batch: 50,000 sats
On-chain fee: 2,000 sats

2. Confirm
0. Go back";

const NOT_RETURNED_YET: &str = "\
Reserve address recorded.
Lot 1 — custody-reserve payout of 350,000 sats
No payout is returned yet. Acknowledge each payout batch of this lot first.
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: 30,000 sats
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Change the reserve address
0. Go back";

const SENDING_30000: &str = "\
Reserve address recorded.
Lot 1 — custody-reserve payout of 30,000 sats
No payout is returned yet.
Custodial sats: 0
Send-later sats: 0
Acquisition fee: 30,000 sats
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Change the reserve address
0. Go back";

const RETURNED_ON_CONFIRM: &str = "\
Confirm this reserve address for lot 1.
bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Confirm returns this payout. Its address and the acquisition fee cannot change after that.

1. Confirm
0. Go back";

const SENT_WITH_A_FEE: &str = "\
Lot 1 — custody-reserve payout of 350,000 sats
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: 30,000 sats
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

const SENT_WITH_NO_FEE: &str = "\
Lot 1 — custody-reserve payout of 320,000 sats
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

type OnDesk = Desk<FixtureDaemon>;

fn shown(desk: &mut OnDesk, texts: &str) -> String {
    let replies = texts.split(' ').map(|text| desk.p2(text));
    replies.last().flatten().unwrap()
}

fn sign(outputs: &[(&str, u64)]) -> Told {
    let outputs = outputs.iter();
    let outputs = outputs.map(|(address, sats)| (address.parse().unwrap(), (*sats).into()));
    Told::Sign(outputs.collect())
}

/// Each sign, add, and broadcast BB tells the daemon while `texts` are sent.
fn told_while(desk: &mut OnDesk, texts: &str) -> (String, Vec<Told>) {
    let before = desk.daemon().told().len();
    let reply = shown(desk, texts);
    (reply, desk.daemon().told().split_off(before))
}

/// Each sign BB tells the daemon while `texts` are sent.
fn signs_while(desk: &mut OnDesk, texts: &str) -> (String, Vec<Told>) {
    let (reply, told) = told_while(desk, texts);
    let signs = told
        .into_iter()
        .filter(|told| matches!(told, Told::Sign(_)));
    (reply, signs.collect())
}

fn acknowledged(sats: &str) -> String {
    format!("Payout batch of {sats} sats acknowledged.\n\n{PAYOUTS}")
}

/// The latest payout batch of lot 1.
fn the_batch(desk: &OnDesk) -> LotEventId {
    let events = desk.lot_events().into_iter();
    let mut made = events.filter(|(.., event)| matches!(event, LotEvent::PayoutBatch { .. }));
    made.next_back().unwrap().0
}

fn onchain_fee(desk: &OnDesk, payout: LotEventId) -> Option<u128> {
    let fee = desk.lot().payout(payout).unwrap().onchain_fee();
    fee.map(Sats::get)
}

/// The worked lot open with the P1's completed self-custody purchase of 50,000 sats to `XY2K`,
/// and a daemon that signs each payout with an on-chain fee of 2,000 sats.
fn with_the_purchase() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&[
        "record_worked_lot",
        "add_p1",
        "p1_opens_small_sale",
        "confirm_small_sale",
    ]);
    desk.daemon().signs_each_with(2_000.into());
    desk
}

fn send_now() -> ExternalSale {
    ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: AR0S.parse().unwrap(),
        },
        note: None,
    }
}

#[test]
fn pay_now_on_the_lot_s_screen_sends_the_purchase_and_says_so_above_that_screen() {
    let mut desk = with_the_purchase();
    desk.signs_as(&["small_payout_batch_sent"]);
    let (reply, told) = told_while(&mut desk, "menu 3 2 7");
    assert_eq!(
        (reply.lines().next(), told),
        (
            Some("Payout batch of 50,000 sats sent. It is in Payouts."),
            vec![
                sign(&[(XY2K, 50_000)]),
                Told::Add(AAAA.to_owned()),
                Told::Broadcast(AAAA.to_owned())
            ]
        )
    );
}

#[test]
fn when_the_daemon_gives_no_answer_pay_now_says_electrum_signed_no_payout_batch_and_records_nothing()
 {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    let reply = shown(&mut desk, "menu 3 2 7");
    let events = desk.lot_events().into_iter();
    let batches = events.filter(|(.., event)| matches!(event, LotEvent::PayoutBatch { .. }));
    assert_eq!(
        (reply.lines().next(), batches.count()),
        (
            Some("Electrum signed no payout batch. Use Pay now to try again."),
            0
        )
    );
}

#[test]
fn after_pay_now_signed_nothing_payouts_lists_the_send_now_batch_only_when_it_falls_due() {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    desk.now = Time(24 * HOUR);
    desk.bb
        .record_external_sale(LotId(1), send_now(), desk.now)
        .unwrap()
        .unwrap();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    shown(&mut desk, "menu 3 2 7");

    desk.signs_as(&["small_payout_batch_sent"]);
    for time in [
        Time(24 * HOUR + HOUR / 2),
        Time(25 * HOUR),
        Time(A_WEEK_LATER.0 - 1),
    ] {
        desk.bb.payouts_due(time).unwrap();
        desk.now = time;
    }
    let before_due = (desk.daemon().told(), shown(&mut desk, "menu 2 1"));
    desk.now = A_WEEK_LATER;
    desk.bb.payouts_due(desk.now).unwrap();

    assert_eq!(
        (
            before_due,
            desk.daemon().told(),
            shown(&mut desk, "menu 2 1")
        ),
        (
            (
                vec![sign(&[(AR0S, 50_000)])],
                format!("There is no payout batch.\n\n{PAYOUTS}")
            ),
            vec![
                sign(&[(AR0S, 50_000)]),
                sign(&[(AR0S, 50_000)]),
                Told::Add(AAAA.to_owned()),
                Told::Broadcast(AAAA.to_owned())
            ],
            THE_PURCHASE_S_BATCHES.to_owned()
        )
    );
}

#[test]
fn payouts_1_lists_the_purchase_sent_by_pay_now_and_acknowledge_omits_the_fee_without_asking() {
    let mut desk = with_the_purchase();
    shown(&mut desk, "menu 3 2 7");
    let listed = [shown(&mut desk, "menu 2 1"), shown(&mut desk, "1")];
    let reply = shown(&mut desk, "1");
    let batch = the_batch(&desk);
    assert_eq!(
        (listed, reply, onchain_fee(&desk, batch), desk.lot().state()),
        (
            [THE_PURCHASE_S_BATCHES, THE_PURCHASE_S_BATCH].map(str::to_owned),
            acknowledged("50,000"),
            Some(2_000),
            LotState::Open
        )
    );
}

#[test]
fn payouts_1_lists_the_purchase_sent_by_the_clock_at_168_hours_and_acknowledge_omits_the_fee_without_asking()
 {
    let mut desk = with_the_purchase();
    desk.now = A_WEEK_LATER;
    desk.bb.payouts_due(desk.now).unwrap();
    let reply = shown(&mut desk, "menu 2 1 1 1");
    let batch = the_batch(&desk);
    let returned = desk
        .lot_events()
        .into_iter()
        .filter(|(.., event)| matches!(event, LotEvent::PayoutBatch { sent: None, .. }));
    assert_eq!(
        (
            reply,
            returned.count(),
            onchain_fee(&desk, batch),
            desk.lot().state()
        ),
        (acknowledged("50,000"), 0, Some(2_000), LotState::Open)
    );
}

#[test]
fn on_the_offered_lot_the_send_now_sale_sent_by_pay_now_is_acknowledged_without_a_fee_and_the_lot_stays_offered()
 {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["add_p1", "add_p1c", "record_offered_lot"]);
    let recorded = desk.bb.record_external_sale(LotId(1), send_now(), desk.now);
    recorded.unwrap().unwrap();
    desk.daemon().signs_each_with(2_000.into());
    let (_, signs) = signs_while(&mut desk, "menu 3 2 7");
    let reply = shown(&mut desk, "menu 2 1 1 1");
    let lot = desk.lot();
    assert_eq!(
        (
            signs,
            reply,
            onchain_fee(&desk, the_batch(&desk)),
            lot.state(),
            lot.recovered_fiat().get(),
            lot.has_expired_offers(desk.now)
        ),
        (
            vec![sign(&[(AR0S, 50_000)])],
            acknowledged("50,000"),
            Some(2_000),
            LotState::Offered,
            4_000,
            false
        )
    );
}

#[test]
fn on_the_closing_lot_the_purchase_of_560000_sats_sent_by_pay_now_is_acknowledged_without_a_fee_and_the_lot_stays_closing()
 {
    let mut desk = Desk::on("on_both_sales_open");
    desk.runs(&["confirm_p1"]);
    desk.daemon().signs_each_with(2_000.into());
    let (_, signs) = signs_while(&mut desk, "menu 3 2 7");
    let reply = shown(&mut desk, "menu 2 1 1 1");
    let lot = desk.lot();
    assert_eq!(
        (
            signs,
            reply,
            onchain_fee(&desk, the_batch(&desk)),
            lot.reserved_fiat().get(),
            lot.state()
        ),
        (
            vec![sign(&[(XY2K, 560_000)])],
            acknowledged("560,000"),
            Some(2_000),
            33_520,
            LotState::Closing
        )
    );
}

#[test]
fn the_restored_lot_s_returned_batch_says_to_check_the_inventory_wallet_and_asks_for_the_fee() {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    let mut file = Database::open(&desk.path()).unwrap();
    file.append(LotId(1), desk.now, LotEvent::Restored).unwrap();
    let recorded = desk.bb.record_external_sale(LotId(1), send_now(), desk.now);
    recorded.unwrap().unwrap();
    desk.daemon().signs_each_with(2_000.into());
    let (_, signs) = signs_while(&mut desk, "menu 3 2 7");
    let replies = ["menu 2 1 1", "1", "2000", "2"].map(|texts| shown(&mut desk, texts));
    assert_eq!(
        (signs, replies, onchain_fee(&desk, the_batch(&desk))),
        (
            vec![],
            [
                RESTORED_LOT_S_BATCH.to_owned(),
                FEE_PROMPT.to_owned(),
                CONFIRM_THE_RESTORED_LOT_S_FEE.to_owned(),
                acknowledged("50,000")
            ],
            Some(2_000)
        )
    );
}

/// The worked lot settlement pending with its acquisition fee of 30,000 sats entered and its
/// payout batch of 560,000 sats sent, and P2 on Payouts.
fn on_payouts_with_the_batch_sent() -> OnDesk {
    let mut desk = Desk::on("on_p1_payout_batch_sent");
    shown(&mut desk, "menu 2");
    desk
}

#[test]
fn the_reserve_address_before_the_sent_batch_is_acknowledged_records_and_sends_nothing() {
    let mut desk = on_payouts_with_the_batch_sent();
    shown(&mut desk, "2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    let (reply, signs) = signs_while(&mut desk, "1");
    assert_eq!((reply.as_str(), signs), (NOT_RETURNED_YET, vec![]));
}

#[test]
fn confirming_a_replacement_reserve_address_sends_the_due_payout_within_the_hour() {
    let mut desk = Desk::on("on_both_sales_open");
    desk.runs(&[
        "confirm_p1",
        "confirm_p1c",
        "p1_payout_batch_sent",
        "acknowledge_sent_p1_payout_batch",
    ]);
    shown(&mut desk, "menu 2 2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    let (_, first) = signs_while(&mut desk, "1");
    desk.now = Time(desk.now.0 + HOUR / 2);
    desk.daemon().signs_each_with(1_000.into());
    let replacement = "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3";
    let (_, before_confirm) = signs_while(&mut desk, &format!("menu 2 2 1 1 {replacement}"));

    let (_, at_confirm) = signs_while(&mut desk, "1");

    assert_eq!(
        (first, before_confirm, at_confirm),
        (
            vec![sign(&[(RESERVE_ADDRESS, 320_000)])],
            vec![],
            vec![sign(&[(replacement, 320_000)])]
        )
    );
}

#[test]
fn acknowledging_the_sent_batch_with_the_address_recorded_sends_350000_sats_and_its_row_shows_that_sent_payout()
 {
    let mut desk = on_payouts_with_the_batch_sent();
    shown(&mut desk, "2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    shown(&mut desk, "1 0 0");
    desk.signs_as(&["custody_reserve_payout_sent"]);
    let (reply, signs) = signs_while(&mut desk, "1 1 1");
    let row = shown(&mut desk, "2 1");
    assert_eq!(
        (reply, signs, row.as_str()),
        (
            acknowledged("560,000"),
            vec![sign(&[(RESERVE_ADDRESS, 350_000)])],
            SENT_WITH_A_FEE
        )
    );
}

#[test]
fn acknowledge_on_the_sent_custody_reserve_payout_omits_the_fee_without_asking_and_locks_the_lot() {
    let mut desk = Desk::on("on_custody_reserve_payout_sent");
    let row = shown(&mut desk, "menu 2 2 1");
    let reply = shown(&mut desk, "1");
    assert_eq!(
        (row.as_str(), reply, desk.lot().state()),
        (
            SENT_WITH_A_FEE,
            format!("Custody-reserve payout of 350,000 sats acknowledged.\n\n{PAYOUTS}"),
            LotState::Locked
        )
    );
}

#[test]
fn with_no_acquisition_fee_the_sent_row_stays_320000_sats_after_30000_is_entered_and_acknowledge_locks_the_lot()
 {
    let mut desk = Desk::on("on_nofee_custody_reserve_payout_sent");
    let entered = desk.records("enter_acquisition_fee");
    let row = shown(&mut desk, "menu 2 2 1");
    let reply = shown(&mut desk, "1");
    assert_eq!(
        (entered, row.as_str(), reply, desk.lot().state()),
        (
            false,
            SENT_WITH_NO_FEE,
            format!("Custody-reserve payout of 320,000 sats acknowledged.\n\n{PAYOUTS}"),
            LotState::Locked
        )
    );
}

/// The lot closed at a loss by send now, with its payout batch sent and acknowledged.
fn sent_out_and_paid() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&[
        "record_worked_lot",
        "send_now_most",
        "send_now_rest",
        "sent_out_payout_batch_sent",
        "acknowledge_sent_out_payout_batch_sent",
    ]);
    desk
}

#[test]
fn on_the_loss_close_by_send_now_30000_then_confirm_records_the_fee_and_sends_nothing() {
    let mut desk = sent_out_and_paid();
    let (reply, signs) = signs_while(&mut desk, "menu 3 2 6 30000 1");
    assert_eq!(
        (
            reply.lines().next(),
            signs,
            desk.lot().custody_reserve_payout()
        ),
        (
            Some("Acquisition fee of 30,000 sats recorded."),
            vec![],
            Some(CustodyReservePayout::NoAddress)
        )
    );
}

#[test]
fn the_reserve_address_confirm_on_that_lot_records_it_and_sends_30000_sats_to_it() {
    let mut desk = sent_out_and_paid();
    shown(&mut desk, "menu 3 2 6 30000 1");
    shown(&mut desk, "menu 2 2 1");
    shown(&mut desk, RESERVE_ADDRESS);
    desk.signs_as(&["custody_reserve_payout_sent"]);
    let (reply, signs) = signs_while(&mut desk, "1");
    let sent = match desk.lot().custody_reserve_payout() {
        Some(CustodyReservePayout::Made { id, .. }) => {
            desk.lot().payout(id).unwrap().transaction().is_some()
        }
        _ => false,
    };
    assert_eq!(
        (reply.as_str(), signs, sent, desk.lot().state()),
        (
            SENDING_30000,
            vec![sign(&[(RESERVE_ADDRESS, 30_000)])],
            true,
            LotState::ClosedAtLoss
        )
    );
}

#[test]
fn on_the_restored_worked_lot_the_reserve_address_confirm_says_it_returns_the_payout_and_1_returns_320000_sats()
 {
    let mut desk = Desk::on("on_both_sales_open");
    let mut file = Database::open(&desk.path()).unwrap();
    file.append(LotId(1), desk.now, LotEvent::Restored).unwrap();
    desk.runs(&[
        "confirm_p1",
        "confirm_p1c",
        "p1_payout_batch",
        "acknowledge_p1_payout_batch",
    ]);
    shown(&mut desk, "menu 2 2 1");
    let confirm = shown(&mut desk, RESERVE_ADDRESS);
    let (reply, signs) = signs_while(&mut desk, "1");
    assert_eq!(
        (confirm.as_str(), reply.lines().next(), signs),
        (
            RETURNED_ON_CONFIRM,
            Some("Custody-reserve payout of 320,000 sats returned."),
            vec![]
        )
    );
}
