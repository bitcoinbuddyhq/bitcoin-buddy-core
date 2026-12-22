//! Runs the send-through-Electrum seams of Code item `electrum-send`: what BB tells the daemon to
//! sign, add, and broadcast.

#[expect(dead_code, reason = "these cases play no P1 and read no sale")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use std::error::Error;
use std::future::pending;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{
    AddAnswer, BroadcastAnswer, FakeClock, FakeSignalCli, FixtureDaemon, SignAnswer, Told,
};
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEvent, LotEventId, LotId, LotState, Sending, Time,
};
use bitcoin_buddy::domain::money::{Sats, SignedSats};
use bitcoin_buddy::ports::{Clock, OffsetFromUtc};
use case_desk::{Desk, P2};
use tokio::time::{sleep, timeout};

const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
const AAAA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const BBBB: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

const HOUR: i64 = 60 * 60 * 1000;
const MINUTE: i64 = 60 * 1000;
/// 168 hours after the lot was recorded.
const A_WEEK_LATER: Time = Time(168 * HOUR);
const WAIT: Duration = Duration::from_secs(4);

type OnDesk = Desk<FixtureDaemon>;

/// The worked lot open, with the P1's completed self-custody purchase of 50,000 sats to `XY2K`.
fn with_the_purchase() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&[
        "record_worked_lot",
        "add_p1",
        "p1_opens_small_sale",
        "confirm_small_sale",
    ]);
    desk
}

/// That purchase sent as `txid` at 168 hours, with an on-chain fee of 2,000 sats.
fn with_the_purchase_sent_as(txid: &str) -> (OnDesk, LotEventId) {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(signs(txid, 2_000));
    desk.now = A_WEEK_LATER;
    desk.bb.payouts_due(desk.now).unwrap();
    let batch = only_batch(&desk);
    (desk, batch)
}

/// A send-now external sale of 50,000 sats for 4,000 fiat to `AR0S`.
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

fn signs(txid: &str, onchain_fee: u64) -> SignAnswer {
    SignAnswer::Signs {
        txid: txid.to_owned(),
        onchain_fee: onchain_fee.into(),
    }
}

fn sign(outputs: &[(&str, u64)]) -> Told {
    let outputs = outputs.iter();
    Told::Sign(
        outputs
            .map(|(address, sats)| (address.parse().unwrap(), (*sats).into()))
            .collect(),
    )
}

fn add(txid: &str) -> Told {
    Told::Add(txid.to_owned())
}

fn broadcast(txid: &str) -> Told {
    Told::Broadcast(txid.to_owned())
}

/// Each sign BB told the daemon.
fn told_to_sign(desk: &OnDesk) -> Vec<Told> {
    let told = desk.daemon().told().into_iter();
    told.filter(|told| matches!(told, Told::Sign(_))).collect()
}

/// What BB tells the daemon while `act` runs.
fn told_during(desk: &mut OnDesk, act: impl FnOnce(&mut OnDesk)) -> Vec<Told> {
    let before = desk.daemon().told().len();
    act(desk);
    desk.daemon().told().split_off(before)
}

/// BB stops inside `act`, where the daemon holds its answer.
fn stops_in(desk: &mut OnDesk, act: impl FnOnce(&mut OnDesk)) {
    catch_unwind(AssertUnwindSafe(|| act(desk))).expect_err("BB stops");
}

/// BB starts again and runs the payout clock: broadcast-again, batches falling due, then retries.
fn starts_again(desk: OnDesk) -> OnDesk {
    let mut desk = desk.restart();
    desk.bb.broadcast_again(desk.now).unwrap();
    desk.bb.payouts_due(desk.now).unwrap();
    desk
}

fn only_batch(desk: &OnDesk) -> LotEventId {
    let lot = desk.lot();
    let mut batches = lot.unacknowledged_payout_batches();
    batches.next().unwrap().0
}

fn custody_reserve_payout(desk: &OnDesk) -> Option<LotEventId> {
    match desk.lot().custody_reserve_payout() {
        Some(CustodyReservePayout::Made { id, .. }) => Some(id),
        _ => None,
    }
}

/// The on-chain fee and the txid of each payout of lot 1, in the order they were made.
fn payouts(desk: &OnDesk) -> Vec<(Option<u128>, Option<String>)> {
    let lot = desk.lot();
    let events = desk.lot_events().into_iter();
    let made = events.filter(|(.., event)| {
        matches!(
            event,
            LotEvent::PayoutBatch { .. } | LotEvent::CustodyReservePayout { .. }
        )
    });
    let payout = |(id, ..): (LotEventId, Time, LotEvent)| {
        let payout = lot.payout(id).unwrap();
        let txid = payout.transaction().map(|sent| sent.txid.clone());
        (payout.onchain_fee().map(Sats::get), txid)
    };
    made.map(payout).collect()
}

fn acknowledges(desk: &mut OnDesk, payout: LotEventId, onchain_fee: Option<u64>) -> bool {
    let fee = onchain_fee.map(Sats::from);
    let acknowledged = desk.bb.acknowledge_payout(LotId(1), payout, fee, desk.now);
    acknowledged.unwrap().is_some()
}

fn p2_profit_sats(desk: &OnDesk) -> Option<i128> {
    let p2_profit_sats = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    p2_profit_sats.map(SignedSats::get)
}

fn restore_lot_1(desk: &OnDesk) {
    let mut file = Database::open(&desk.path()).unwrap();
    file.append(LotId(1), desk.now, LotEvent::Restored).unwrap();
}

#[test]
fn at_168_hours_the_daemon_is_told_to_send_the_purchase_its_2000_sats_fee_is_recorded_and_no_manual_payout_is_returned()
 {
    let (desk, _) = with_the_purchase_sent_as(AAAA);
    assert_eq!(
        (told_to_sign(&desk), payouts(&desk), desk.lot().state()),
        (
            vec![sign(&[(XY2K, 50_000)])],
            vec![(Some(2_000), Some(AAAA.to_owned()))],
            LotState::Open
        )
    );
}

#[test]
fn acknowledging_the_sent_purchase_omits_the_fee_and_its_2000_sats_stay_and_the_lot_stays_open() {
    let (mut desk, batch) = with_the_purchase_sent_as(AAAA);
    let acknowledged = acknowledges(&mut desk, batch, None);
    assert_eq!(
        (acknowledged, payouts(&desk), desk.lot().state()),
        (
            true,
            vec![(Some(2_000), Some(AAAA.to_owned()))],
            LotState::Open
        )
    );
}

#[test]
fn acknowledging_the_sent_purchase_with_a_fee_of_9999_sats_does_not_acknowledge_it() {
    let (mut desk, batch) = with_the_purchase_sent_as(AAAA);
    let acknowledged = acknowledges(&mut desk, batch, Some(9_999));
    let unacknowledged = desk.lot().unacknowledged_payout_batches().count();
    assert_eq!(
        (
            acknowledged,
            unacknowledged,
            payouts(&desk),
            desk.lot().state()
        ),
        (
            false,
            1,
            vec![(Some(2_000), Some(AAAA.to_owned()))],
            LotState::Open
        )
    );
}

#[test]
fn pay_now_before_168_hours_tells_the_daemon_to_send_the_purchase_and_records_its_2000_sats_fee() {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    let paid = desk.bb.pay_now(LotId(1), Time(HOUR)).unwrap();
    assert_eq!(
        (paid.is_some(), told_to_sign(&desk), payouts(&desk)),
        (
            true,
            vec![sign(&[(XY2K, 50_000)])],
            vec![(Some(2_000), Some(AAAA.to_owned()))]
        )
    );
}

#[test]
fn after_pay_now_the_clock_at_168_hours_sends_only_the_send_now_sale_recorded_since() {
    let mut desk = with_the_purchase();
    desk.daemon().signs_each_with(2_000.into());
    desk.bb.pay_now(LotId(1), Time(HOUR)).unwrap().unwrap();
    let sale = desk
        .bb
        .record_external_sale(LotId(1), send_now(), Time(2 * HOUR));
    sale.unwrap().unwrap();
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(
        told_to_sign(&desk),
        [sign(&[(XY2K, 50_000)]), sign(&[(AR0S, 50_000)])]
    );
}

#[test]
fn pay_now_and_the_clock_at_168_hours_together_send_the_purchase_once_and_a_second_pay_now_sends_nothing()
 {
    let mut desk = with_the_purchase();
    desk.daemon().signs_each_with(2_000.into());
    desk.bb.pay_now(LotId(1), A_WEEK_LATER).unwrap().unwrap();
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let second = desk.bb.pay_now(LotId(1), A_WEEK_LATER).unwrap();
    assert_eq!(
        (second, told_to_sign(&desk)),
        (None, vec![sign(&[(XY2K, 50_000)])])
    );
}

#[test]
fn without_pay_now_the_settlement_pending_worked_lot_s_batch_is_not_sent_before_168_hours() {
    let mut desk = Desk::on("on_settlement_pending");
    desk.daemon().signs_each_with(2_000.into());
    desk.bb.payouts_due(Time(A_WEEK_LATER.0 - 1)).unwrap();
    assert_eq!(
        (told_to_sign(&desk), desk.lot().state()),
        (vec![], LotState::SettlementPending)
    );
}

#[test]
fn at_168_hours_the_worked_lot_s_batch_of_560000_sats_is_sent_with_its_2000_sats_fee_and_the_lot_stays_settlement_pending()
 {
    let desk = Desk::on("on_p1_payout_batch_sent");
    let (reads, expected) = desk.reads("on_p1_payout_batch_sent");
    assert_eq!(
        (reads, told_to_sign(&desk), payouts(&desk)),
        (
            expected,
            vec![sign(&[(XY2K, 560_000)])],
            vec![(Some(2_000), Some(AAAA.to_owned()))]
        )
    );
}

#[test]
fn acknowledging_the_sent_batch_of_560000_sats_omits_the_fee_and_the_lot_stays_settlement_pending()
{
    let mut desk = Desk::on("on_p1_payout_batch_sent");
    let acknowledged = desk.records("acknowledge_sent_p1_payout_batch");
    assert_eq!(
        (acknowledged, payouts(&desk), desk.lot().state()),
        (
            true,
            vec![(Some(2_000), Some(AAAA.to_owned()))],
            LotState::SettlementPending
        )
    );
}

#[test]
fn the_reserve_address_after_that_acknowledgement_sends_350000_sats_and_records_the_1000_sats_fee()
{
    let desk = Desk::on("on_custody_reserve_payout_sent");
    let (reads, expected) = desk.reads("on_custody_reserve_payout_sent");
    assert_eq!(
        (
            reads,
            told_to_sign(&desk).pop(),
            payouts(&desk).pop().map(|(fee, _)| fee),
            desk.lot().state()
        ),
        (
            expected,
            Some(sign(&[(RESERVE_ADDRESS, 350_000)])),
            Some(Some(1_000)),
            LotState::SettlementPending
        )
    );
}

#[test]
fn acknowledging_the_sent_custody_reserve_payout_omits_the_fee_locks_the_lot_and_sends_no_further_payout()
 {
    let mut desk = Desk::on("on_locked");
    let told = told_during(&mut desk, |desk| {
        desk.bb.payouts_due(desk.now).unwrap();
    });
    let (reads, expected) = desk.reads("on_locked");
    let signs = told
        .into_iter()
        .filter(|told| matches!(told, Told::Sign(_)));
    assert_eq!(
        (reads, signs.count(), payouts(&desk).len()),
        (expected, 0, 2)
    );
}

#[test]
fn with_no_acquisition_fee_the_daemon_sends_320000_sats_and_30000_entered_after_that_send_does_not_record()
 {
    let mut desk = Desk::on("on_nofee_custody_reserve_payout_sent");
    let entered = desk.records("enter_acquisition_fee");
    desk.bb.payouts_due(desk.now).unwrap();
    let (reads, expected) = desk.reads("on_nofee_custody_reserve_payout_sent");
    assert_eq!(
        (
            entered,
            reads,
            told_to_sign(&desk).pop(),
            payouts(&desk).len()
        ),
        (
            false,
            expected,
            Some(sign(&[(RESERVE_ADDRESS, 320_000)])),
            2
        )
    );
}

#[test]
fn acknowledging_the_sent_320000_sats_omits_the_fee_and_locks_the_lot() {
    let mut desk = Desk::on("on_nofee_custody_reserve_payout_sent");
    let payout = custody_reserve_payout(&desk).unwrap();
    let acknowledged = acknowledges(&mut desk, payout, None);
    assert_eq!((acknowledged, desk.lot().state()), (true, LotState::Locked));
}

/// The lot closed at a loss by send-now allocations of 946,416 sats and 120,250 sats, with that
/// payout batch sent and an on-chain fee of 2,000 sats.
fn closed_at_a_loss_by_send_now() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&[
        "record_worked_lot",
        "send_now_most",
        "send_now_rest",
        "sent_out_payout_batch_sent",
    ]);
    desk
}

/// The lot closed at a loss after the P1C confirmation, with its acquisition fee of 30,000 sats,
/// and its custody-reserve payout sent and an on-chain fee of 1,000 sats.
fn the_other_loss_close_sent() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&[
        "record_worked_lot",
        "send_later_most",
        "add_p1c",
        "p1c_opens_sale_for_rest",
        "confirm_p1c_rest",
        "enter_acquisition_fee",
        "give_reserve_address",
        "custody_reserve_payout_sent",
    ]);
    desk
}

#[test]
fn the_loss_close_batch_sends_both_send_now_outputs_and_p2_profit_sats_are_minus_2000() {
    let desk = closed_at_a_loss_by_send_now();
    assert_eq!(
        (
            told_to_sign(&desk),
            p2_profit_sats(&desk),
            desk.lot().state()
        ),
        (
            vec![sign(&[(AR0S, 946_416), (XY2K, 120_250)])],
            Some(-2_000),
            LotState::ClosedAtLoss
        )
    );
}

#[test]
fn the_reserve_address_of_the_loss_close_by_send_now_with_its_30000_sats_fee_sends_30000_sats_and_returns_no_manual_payout()
 {
    let mut desk = closed_at_a_loss_by_send_now();
    desk.runs(&[
        "acknowledge_sent_out_payout_batch_sent",
        "enter_acquisition_fee",
        "give_reserve_address",
        "custody_reserve_payout_sent",
    ]);
    let made = payouts(&desk).into_iter().map(|(_, txid)| txid.is_some());
    assert_eq!(
        (told_to_sign(&desk).pop(), made.collect::<Vec<_>>()),
        (Some(sign(&[(RESERVE_ADDRESS, 30_000)])), vec![true, true])
    );
}

#[test]
fn the_other_loss_close_s_custody_reserve_payout_of_1096666_sats_leaves_p2_profit_sats_and_gross_profit_sats_at_minus_31000()
 {
    let desk = the_other_loss_close_sent();
    let lot = desk.lot();
    let referral = desk.bb.referral_commission_sats(LotId(1)).unwrap();
    let referral = referral.map(|sales| sales.into_values().map(Sats::get).sum::<u128>());
    assert_eq!(
        (
            told_to_sign(&desk),
            p2_profit_sats(&desk),
            lot.gross_profit_sats().get(),
            referral,
            lot.state()
        ),
        (
            vec![sign(&[(RESERVE_ADDRESS, 1_096_666)])],
            Some(-31_000),
            -31_000,
            Some(0),
            LotState::ClosedAtLoss
        )
    );
}

#[test]
fn acknowledging_either_loss_close_payout_omits_the_fee_and_the_lot_stays_closed_at_a_loss() {
    let mut by_send_now = closed_at_a_loss_by_send_now();
    let mut other = the_other_loss_close_sent();
    let acknowledged = [
        by_send_now.records("acknowledge_sent_out_payout_batch_sent"),
        other.records("acknowledge_sent_custody_reserve_payout"),
    ];
    assert_eq!(
        (acknowledged, by_send_now.lot().state(), other.lot().state()),
        ([true; 2], LotState::ClosedAtLoss, LotState::ClosedAtLoss)
    );
}

/// An open restored lot with the P1's completed self-custody purchase of 50,000 sats.
fn the_restored_lot_with_the_purchase() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    restore_lot_1(&desk);
    desk.runs(&["add_p1", "p1_opens_small_sale", "confirm_small_sale"]);
    desk.daemon().signs_each_with(2_000.into());
    desk.now = A_WEEK_LATER;
    desk
}

#[test]
fn a_restored_lot_s_batch_is_returned_by_hand_and_the_daemon_is_not_told_to_sign() {
    let mut desk = the_restored_lot_with_the_purchase();
    let told = told_during(&mut desk, |desk| {
        desk.bb.payouts_due(desk.now).unwrap();
    });
    let batches = desk.lot().unacknowledged_payout_batches().count();
    assert_eq!(
        (told, batches, payouts(&desk)),
        (vec![], 1, vec![(None, None)])
    );
}

#[test]
fn the_restored_lot_s_batch_is_acknowledged_with_2000_sats_and_not_with_the_fee_omitted() {
    let mut desk = the_restored_lot_with_the_purchase();
    desk.bb.payouts_due(desk.now).unwrap();
    let batch = only_batch(&desk);
    let acknowledged = [None, Some(2_000)].map(|fee| acknowledges(&mut desk, batch, fee));
    assert_eq!(
        (acknowledged, payouts(&desk), desk.lot().state()),
        ([false, true], vec![(Some(2_000), None)], LotState::Open)
    );
}

#[test]
fn a_batch_sent_before_the_backup_is_added_and_broadcast_after_the_restore_and_not_signed_again() {
    let (desk, batch) = with_the_purchase_sent_as(AAAA);
    restore_lot_1(&desk);
    let before = desk.daemon().told().len();
    let mut desk = starts_again(desk);
    let told = desk.daemon().told().split_off(before);
    let acknowledged = acknowledges(&mut desk, batch, None);
    assert_eq!(
        (told, acknowledged),
        (vec![add(AAAA), broadcast(AAAA)], true)
    );
}

#[test]
fn the_reserve_address_of_the_restored_worked_lot_returns_320000_sats_by_hand_without_signing() {
    let mut desk = Desk::on("on_both_sales_open");
    restore_lot_1(&desk);
    desk.runs(&[
        "confirm_p1",
        "confirm_p1c",
        "p1_payout_batch",
        "acknowledge_p1_payout_batch",
    ]);
    let told = told_during(&mut desk, |desk| {
        assert!(desk.records("give_reserve_address"));
    });
    let sats = desk.lot().custody_reserve_payout_sats().get();
    assert_eq!(
        (told, sats, payouts(&desk).pop()),
        (vec![], 320_000, Some((None, None)))
    );
}

#[test]
fn a_purchase_on_a_lot_recorded_after_the_restore_is_sent() {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot", "send_later_most", "send_later_rest"]);
    restore_lot_1(&desk);
    desk.runs(&[
        "record_later_lot",
        "add_p1",
        "p1_opens_small_sale",
        "confirm_small_sale",
    ]);
    desk.daemon().signs_each_with(2_000.into());
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(told_to_sign(&desk), [sign(&[(XY2K, 50_000)])]);
}

#[test]
fn when_the_daemon_holds_its_answer_to_the_sign_bb_signs_again_at_start_and_never_broadcasts_the_first()
 {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(SignAnswer::Holds);
    desk.daemon().answers_sign(signs(BBBB, 2_000));
    desk.now = A_WEEK_LATER;
    stops_in(&mut desk, |desk| {
        desk.bb.payouts_due(desk.now).unwrap();
    });
    let desk = starts_again(desk);
    assert_eq!(
        (desk.daemon().told(), payouts(&desk)),
        (
            vec![
                sign(&[(XY2K, 50_000)]),
                sign(&[(XY2K, 50_000)]),
                add(BBBB),
                broadcast(BBBB)
            ],
            vec![(Some(2_000), Some(BBBB.to_owned()))]
        )
    );
}

#[test]
fn when_bb_stops_right_after_the_write_of_the_sent_batch_it_adds_and_broadcasts_it_at_start_without_signing()
 {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    desk.daemon().answers_add(AddAnswer::Holds);
    desk.now = A_WEEK_LATER;
    stops_in(&mut desk, |desk| {
        desk.bb.payouts_due(desk.now).unwrap();
    });
    let before = desk.daemon().told().len();
    let desk = starts_again(desk);
    assert_eq!(
        (desk.daemon().told().split_off(before), payouts(&desk)),
        (
            vec![add(AAAA), broadcast(AAAA)],
            vec![(Some(2_000), Some(AAAA.to_owned()))]
        )
    );
}

#[test]
fn when_the_daemon_holds_its_answer_to_the_broadcast_bb_broadcasts_again_at_start_and_the_batch_stays_sent()
 {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    desk.daemon().answers_broadcast(BroadcastAnswer::Holds);
    desk.daemon()
        .answers_broadcast(BroadcastAnswer::Error("txn-already-in-mempool".to_owned()));
    desk.now = A_WEEK_LATER;
    stops_in(&mut desk, |desk| {
        desk.bb.payouts_due(desk.now).unwrap();
    });
    let before = desk.daemon().told().len();
    let desk = starts_again(desk);
    assert_eq!(
        (desk.daemon().told().split_off(before), payouts(&desk)),
        (
            vec![add(AAAA), broadcast(AAAA)],
            vec![(Some(2_000), Some(AAAA.to_owned()))]
        )
    );
}

#[test]
fn a_broadcast_the_daemon_rejected_goes_again_an_hour_after_the_acknowledgement_and_not_once_it_confirms()
 {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    let rejected = BroadcastAnswer::Error("mempool min fee not met".to_owned());
    desk.daemon().answers_broadcast(rejected);
    desk.now = A_WEEK_LATER;
    desk.bb.payouts_due(desk.now).unwrap();
    let batch = only_batch(&desk);
    acknowledges(&mut desk, batch, None);
    let an_hour_later = told_during(&mut desk, |desk| {
        desk.bb
            .broadcast_again(Time(A_WEEK_LATER.0 + HOUR))
            .unwrap();
    });
    desk.daemon().confirms(AAAA, 1);
    let once_confirmed = told_during(&mut desk, |desk| {
        desk.bb
            .broadcast_again(Time(A_WEEK_LATER.0 + 2 * HOUR))
            .unwrap();
    });
    assert_eq!(
        (an_hour_later, once_confirmed),
        (vec![add(AAAA), broadcast(AAAA)], vec![])
    );
}

#[test]
fn a_batch_the_daemon_gave_no_answer_for_records_nothing_and_is_sent_an_hour_later() {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let recorded = payouts(&desk);
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    desk.bb.payouts_due(Time(A_WEEK_LATER.0 + HOUR)).unwrap();
    assert_eq!(
        (recorded, payouts(&desk)),
        (vec![], vec![(Some(2_000), Some(AAAA.to_owned()))])
    );
}

#[test]
fn the_weekly_batch_includes_both_sales_after_pay_now_signed_nothing() {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    desk.bb
        .record_external_sale(LotId(1), send_now(), Time(24 * HOUR))
        .unwrap()
        .unwrap();
    let at_pay_now = Time(A_WEEK_LATER.0 - 5 * MINUTE);
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    desk.bb.pay_now(LotId(1), at_pay_now).unwrap();
    let second_sale = ExternalSale {
        send: Sending::Now {
            recipient: XY2K.parse().unwrap(),
        },
        ..send_now()
    };
    desk.bb
        .record_external_sale(LotId(1), second_sale, Time(A_WEEK_LATER.0 - 2 * MINUTE))
        .unwrap()
        .unwrap();

    desk.daemon().answers_sign(signs(AAAA, 2_000));
    desk.now = A_WEEK_LATER;
    desk.bb.payouts_due(desk.now).unwrap();
    desk.p2("menu").unwrap();
    desk.p2("2").unwrap();

    assert_eq!(
        (desk.daemon().told(), desk.p2("1").unwrap().as_str()),
        (
            vec![
                sign(&[(AR0S, 50_000)]),
                sign(&[(AR0S, 50_000), (XY2K, 50_000)]),
                add(AAAA),
                broadcast(AAAA)
            ],
            "Choose the payout batch to open.\n\n1. Lot 1 — 100,000 sats\n0. Go back"
        )
    );
}

#[test]
fn a_batch_falling_due_includes_the_same_lot_s_unsigned_allocation() {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    desk.bb
        .record_external_sale(LotId(1), send_now(), Time(24 * HOUR))
        .unwrap()
        .unwrap();
    for hour in 168..192 {
        desk.bb.payouts_due(Time(hour * HOUR)).unwrap();
    }
    let second_sale = ExternalSale {
        send: Sending::Now {
            recipient: XY2K.parse().unwrap(),
        },
        ..send_now()
    };
    desk.bb
        .record_external_sale(LotId(1), second_sale, Time(192 * HOUR))
        .unwrap()
        .unwrap();
    for hour in 192..336 {
        desk.bb.payouts_due(Time(hour * HOUR)).unwrap();
    }
    let before = told_to_sign(&desk).len();
    desk.daemon().signs_each_with(2_000.into());

    desk.now = Time(336 * HOUR);
    desk.bb.payouts_due(desk.now).unwrap();
    desk.p2("menu").unwrap();
    desk.p2("2").unwrap();

    assert_eq!(
        (
            told_to_sign(&desk).split_off(before),
            desk.p2("1").unwrap().as_str()
        ),
        (
            vec![sign(&[(AR0S, 50_000), (XY2K, 50_000)])],
            "Choose the payout batch to open.\n\n1. Lot 1 — 100,000 sats\n0. Go back"
        )
    );
}

#[test]
fn retry_due_payouts_does_not_send_a_payout_the_daemon_gave_no_answer_for_again_within_the_hour() {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    let next = desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    desk.daemon().signs_each_with(2_000.into());
    desk.bb
        .payouts_due(Time(A_WEEK_LATER.0 + HOUR - 1))
        .unwrap();
    assert_eq!(
        (next, told_to_sign(&desk).len(), payouts(&desk)),
        (Some(Time(A_WEEK_LATER.0 + HOUR)), 1, vec![])
    );
}

#[test]
fn once_pay_now_sends_a_batch_the_daemon_gave_no_answer_for_retry_due_payouts_no_longer_wakes_for_it()
 {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    desk.daemon().signs_each_with(2_000.into());
    desk.bb.pay_now(LotId(1), A_WEEK_LATER).unwrap();
    let next = desk.bb.payouts_due(Time(A_WEEK_LATER.0 + 2 * HOUR));
    assert_eq!(next.unwrap(), None);
}

#[test]
fn a_batch_falling_due_is_signed_and_listed_before_a_batch_being_retried() {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    desk.now = Time(HOUR);
    desk.runs(&["record_later_lot"]);
    let first_sale = ExternalSale {
        send: Sending::Now {
            recipient: XY2K.parse().unwrap(),
        },
        ..send_now()
    };
    desk.bb
        .record_external_sale(LotId(1), first_sale, desk.now)
        .unwrap()
        .unwrap();
    desk.bb
        .record_external_sale(LotId(2), send_now(), desk.now)
        .unwrap()
        .unwrap();
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();

    desk.daemon().signs_each_with(2_000.into());
    desk.now = Time(A_WEEK_LATER.0 + HOUR);
    desk.bb.payouts_due(desk.now).unwrap();
    desk.p2("menu").unwrap();
    desk.p2("2").unwrap();

    assert_eq!(
        (told_to_sign(&desk), desk.p2("1").unwrap().as_str()),
        (
            vec![
                sign(&[(XY2K, 50_000)]),
                sign(&[(AR0S, 50_000)]),
                sign(&[(XY2K, 50_000)])
            ],
            "Choose the payout batch to open.\n\n1. Lot 2 — 50,000 sats\n2. Lot 1 — 50,000 sats\n0. Go back"
        )
    );
}

#[test]
fn at_start_the_batch_falling_due_is_signed_and_listed_before_the_batch_that_fell_due_while_stopped()
 {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["record_worked_lot"]);
    desk.now = Time(HOUR);
    desk.runs(&["record_later_lot"]);
    desk.now = Time(24 * HOUR);
    desk.bb
        .record_external_sale(LotId(1), send_now(), desk.now)
        .unwrap()
        .unwrap();
    let second_lot_sale = ExternalSale {
        send: Sending::Now {
            recipient: XY2K.parse().unwrap(),
        },
        ..send_now()
    };
    desk.bb
        .record_external_sale(LotId(2), second_lot_sale, desk.now)
        .unwrap()
        .unwrap();
    desk.bb.payouts_due(Time(A_WEEK_LATER.0 - 1)).unwrap();
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    desk.daemon().answers_sign(signs(BBBB, 2_000));

    desk.now = Time(A_WEEK_LATER.0 + HOUR);
    let mut desk = starts_again(desk);
    desk.p2("menu").unwrap();
    desk.p2("2").unwrap();

    assert_eq!(
        (desk.daemon().told(), desk.p2("1").unwrap().as_str()),
        (
            vec![
                sign(&[(XY2K, 50_000)]),
                add(AAAA),
                broadcast(AAAA),
                add(AAAA),
                sign(&[(AR0S, 50_000)]),
                add(BBBB),
                broadcast(BBBB)
            ],
            "Choose the payout batch to open.\n\n1. Lot 2 — 50,000 sats\n2. Lot 1 — 50,000 sats\n0. Go back"
        )
    );
}

#[test]
fn before_the_second_lot_s_batch_is_signed_the_daemon_is_told_to_add_the_unconfirmed_first() {
    let (mut desk, _) = with_the_purchase_sent_as(AAAA);
    desk.runs(&["record_later_lot"]);
    let sale = desk.bb.record_external_sale(LotId(2), send_now(), desk.now);
    sale.unwrap().unwrap();
    desk.daemon().answers_sign(signs(BBBB, 2_000));
    let told = told_during(&mut desk, |desk| {
        desk.bb.payouts_due(Time(2 * A_WEEK_LATER.0)).unwrap();
    });
    assert_eq!(
        told,
        [
            add(AAAA),
            sign(&[(AR0S, 50_000)]),
            add(BBBB),
            broadcast(BBBB)
        ]
    );
}

#[test]
fn a_second_lot_s_due_batch_waits_an_hour_after_the_daemon_rejects_the_add() {
    let (mut desk, _) = with_the_purchase_sent_as(AAAA);
    desk.runs(&["record_later_lot"]);
    let sale = desk.bb.record_external_sale(LotId(2), send_now(), desk.now);
    sale.unwrap().unwrap();
    desk.daemon()
        .answers_add(AddAnswer::Error("could not add transaction".to_owned()));
    desk.daemon().answers_sign(signs(BBBB, 2_000));
    let due = Time(2 * A_WEEK_LATER.0);

    let when_due = told_during(&mut desk, |desk| {
        desk.bb.payouts_due(due).unwrap();
    });
    let an_hour_later = told_during(&mut desk, |desk| {
        desk.bb.payouts_due(Time(due.0 + HOUR)).unwrap();
    });

    assert_eq!(
        (when_due, an_hour_later),
        (
            vec![add(AAAA)],
            vec![
                add(AAAA),
                sign(&[(AR0S, 50_000)]),
                add(BBBB),
                broadcast(BBBB)
            ]
        )
    );
}

/// The bot on `desk`'s database file and daemon, once P2 has written to BB.
async fn bot_on(
    desk: &mut OnDesk,
    clock: &(impl Clock + Clone + 'static),
) -> Result<FakeSignalCli, Box<dyn Error>> {
    desk.p2("menu");
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, P2.parse()?).await?;
    let signal = SignalCli::connect(fake.url()).await?;
    let bb = Bb::open(&desk.path())?.with_electrum_plugin(desk.daemon().clone());
    tokio::spawn(bot::serve(signal, bb, clock.clone(), NoSpot));
    Ok(fake)
}

/// What the daemon was told, once it was told `told` `times` times.
async fn once_told(desk: &OnDesk, told: &Told, times: usize) -> Vec<Told> {
    let so_far = || {
        let all = desk.daemon().told();
        let count = all.iter().filter(|each| *each == told).count();
        (count, all)
    };
    let waits = async {
        while so_far().0 < times {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let _ = timeout(WAIT, waits).await;
    so_far().1
}

/// A clock whose timer is still pending when the message branch reads the new time.
#[derive(Clone)]
struct MessageFirstClock(FakeClock);

impl Clock for MessageFirstClock {
    fn now(&self) -> Time {
        self.0.now()
    }

    fn at(&self, _: Time) -> impl Future<Output = ()> + Send {
        pending()
    }

    fn offset_from_utc(&self, at: Time) -> OffsetFromUtc {
        self.0.offset_from_utc(at)
    }
}

#[tokio::test]
async fn a_message_runs_broadcast_again_before_signing_a_batch_that_fell_due()
-> Result<(), Box<dyn Error>> {
    let mut desk = with_the_purchase();
    desk.now = Time(HOUR);
    desk.runs(&["record_later_lot"]);
    desk.bb
        .record_external_sale(LotId(2), send_now(), desk.now)?
        .unwrap();
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    desk.bb.payouts_due(A_WEEK_LATER)?;
    let clock = MessageFirstClock(FakeClock::new(A_WEEK_LATER));
    let fake = bot_on(&mut desk, &clock).await?;
    let before = once_told(&desk, &broadcast(AAAA), 2).await.len();
    desk.daemon().answers_sign(signs(BBBB, 2_000));

    clock.0.advance(Duration::from_hours(1));
    fake.send_from_p2s_phone(&P2.parse()?, "menu");

    once_told(&desk, &broadcast(BBBB), 1).await;
    let told = once_told(&desk, &broadcast(AAAA), 3).await;
    let told = told.into_iter().skip(before).take(6).collect::<Vec<_>>();
    assert_eq!(
        told,
        [
            add(AAAA),
            broadcast(AAAA),
            add(AAAA),
            sign(&[(AR0S, 50_000)]),
            add(BBBB),
            broadcast(BBBB)
        ]
    );
    Ok(())
}

#[tokio::test]
async fn the_clock_driver_broadcasts_an_unconfirmed_payout_transaction_at_start_and_an_hour_later()
-> Result<(), Box<dyn Error>> {
    let (mut desk, _) = with_the_purchase_sent_as(AAAA);
    let before = desk.daemon().told().len();
    let clock = FakeClock::new(A_WEEK_LATER);
    let _fake = bot_on(&mut desk, &clock).await?;
    let at_start = once_told(&desk, &broadcast(AAAA), 2)
        .await
        .split_off(before);

    clock.advance(Duration::from_hours(1));

    let an_hour_later = once_told(&desk, &broadcast(AAAA), 3)
        .await
        .split_off(before);
    assert_eq!(
        (at_start, an_hour_later.len()),
        (vec![add(AAAA), broadcast(AAAA)], 4)
    );
    Ok(())
}

#[tokio::test]
async fn the_clock_driver_sends_a_payout_the_daemon_gave_no_answer_for_an_hour_later()
-> Result<(), Box<dyn Error>> {
    let mut desk = with_the_purchase();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    desk.daemon().answers_sign(signs(AAAA, 2_000));
    let clock = FakeClock::new(A_WEEK_LATER);
    let _fake = bot_on(&mut desk, &clock).await?;
    let at_start = once_told(&desk, &sign(&[(XY2K, 50_000)]), 1).await;

    clock.advance(Duration::from_hours(1));

    let an_hour_later = once_told(&desk, &broadcast(AAAA), 1).await;
    assert_eq!(
        (at_start, an_hour_later),
        (
            vec![sign(&[(XY2K, 50_000)])],
            vec![
                sign(&[(XY2K, 50_000)]),
                sign(&[(XY2K, 50_000)]),
                add(AAAA),
                broadcast(AAAA)
            ]
        )
    );
    Ok(())
}
