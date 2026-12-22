//! Runs the plugin-enabled payout seams of Code item `electrum-send`, and the lot case that names
//! it: the acknowledgement, the reserve address, and the uncovered custody-reserve payout fee.

#[expect(dead_code, reason = "no P1 sends a message in these cases")]
mod case_desk;
mod onboarded;
mod per_bitcoin;
mod sends;
mod support;

use std::panic::{AssertUnwindSafe, catch_unwind};

use bitcoin_buddy::application::{Request, SaleOutcome};
use bitcoin_buddy::dev::{FixedSpot, FixtureDaemon, SignAnswer, Told};
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEvent, LotEventId, LotId, LotState, Offering, Recorded,
    Sending, Time,
};
use bitcoin_buddy::domain::money::{Sats, SignedSats};
use case_desk::Desk;
use per_bitcoin::per_bitcoin;

const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
const AAAA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CCCC: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const DDDD: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const CID: &str = "+910000000012";

const HOUR: i64 = 60 * 60 * 1000;

type OnDesk = Desk<FixtureDaemon>;

fn signs(txid: &str, onchain_fee: u64) -> SignAnswer {
    SignAnswer::Signs {
        txid: txid.to_owned(),
        onchain_fee: onchain_fee.into(),
    }
}

fn sign(outputs: &[(&str, u64)]) -> Told {
    let outputs = outputs.iter();
    let outputs = outputs.map(|(address, sats)| (address.parse().unwrap(), (*sats).into()));
    Told::Sign(outputs.collect())
}

fn add(txid: &str) -> Told {
    Told::Add(txid.to_owned())
}

fn broadcast(txid: &str) -> Told {
    Told::Broadcast(txid.to_owned())
}

/// What BB tells the daemon while `act` runs.
fn told_during<T>(desk: &mut OnDesk, act: impl FnOnce(&mut OnDesk) -> T) -> (T, Vec<Told>) {
    let before = desk.daemon().told().len();
    let done = act(desk);
    (done, desk.daemon().told().split_off(before))
}

fn signs_in(told: &[Told]) -> Vec<Told> {
    let told = told.iter().filter(|told| matches!(told, Told::Sign(_)));
    told.cloned().collect()
}

fn the_custody_reserve_payout(desk: &OnDesk) -> Option<LotEventId> {
    match desk.lot().custody_reserve_payout() {
        Some(CustodyReservePayout::Made { id, .. }) => Some(id),
        _ => None,
    }
}

fn onchain_fee(desk: &OnDesk, payout: LotEventId) -> Option<u128> {
    let fee = desk.lot().payout(payout).unwrap().onchain_fee();
    fee.map(Sats::get)
}

fn acknowledges(desk: &mut OnDesk, payout: LotEventId, onchain_fee: Option<u64>) -> bool {
    let fee = onchain_fee.map(Sats::from);
    let acknowledged = desk.bb.acknowledge_payout(LotId(1), payout, fee, desk.now);
    acknowledged.unwrap().is_some()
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

fn the_offered_lot_with_the_send_now_sale() -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&["add_p1", "add_p1c", "record_offered_lot"]);
    let recorded = desk.bb.record_external_sale(LotId(1), send_now(), desk.now);
    recorded.unwrap().unwrap();
    desk.daemon().signs_each_with(2_000.into());
    desk
}

#[test]
fn acknowledging_the_offered_lot_s_send_now_batch_sent_by_pay_now_omits_the_fee_and_keeps_it_offered_with_recovered_fiat_4000()
 {
    let mut desk = the_offered_lot_with_the_send_now_sale();
    let (batch, told) = told_during(&mut desk, |desk| desk.bb.pay_now(LotId(1), desk.now));
    let batch = batch.unwrap().unwrap();
    let acknowledged = acknowledges(&mut desk, batch, None);
    let lot = desk.lot();
    assert_eq!(
        (
            signs_in(&told),
            acknowledged,
            onchain_fee(&desk, batch),
            lot.state(),
            lot.recovered_fiat().get(),
            lot.has_expired_offers(Time(HOUR))
        ),
        (
            vec![sign(&[(AR0S, 50_000)])],
            true,
            Some(2_000),
            LotState::Offered,
            4_000,
            false
        )
    );
}

#[test]
fn after_that_acknowledgement_the_offers_expire_24_hours_after_the_lot_was_offered_and_it_is_open_with_recovered_fiat_4000()
 {
    let mut desk = the_offered_lot_with_the_send_now_sale();
    let batch = desk.bb.pay_now(LotId(1), desk.now).unwrap().unwrap();
    assert!(acknowledges(&mut desk, batch, None));
    let expired = desk.records("offer_expiry");
    let lot = desk.lot();
    assert_eq!(
        (expired, lot.state(), lot.recovered_fiat().get()),
        (true, LotState::Open, 4_000)
    );
}

#[test]
fn acknowledging_the_closing_lot_s_batch_of_560000_sats_sent_by_pay_now_omits_the_fee_and_keeps_it_closing_with_reserved_fiat_33520()
 {
    let mut desk = Desk::on("on_both_sales_open");
    desk.runs(&["confirm_p1"]);
    desk.daemon().signs_each_with(2_000.into());
    let (batch, told) = told_during(&mut desk, |desk| desk.bb.pay_now(LotId(1), desk.now));
    let batch = batch.unwrap().unwrap();
    let acknowledged = acknowledges(&mut desk, batch, None);
    let lot = desk.lot();
    assert_eq!(
        (
            signs_in(&told),
            acknowledged,
            onchain_fee(&desk, batch),
            lot.reserved_fiat().get(),
            lot.state()
        ),
        (
            vec![sign(&[(XY2K, 560_000)])],
            true,
            Some(2_000),
            33_520,
            LotState::Closing
        )
    );
}

/// The closing worked lot with Wren's batch of 560,000 sats sent by Pay now, and Cid's sale open.
fn with_the_batch_sent_by_pay_now_and_cid_s_sale_open() -> (OnDesk, LotEventId) {
    let mut desk = Desk::on("on_both_sales_open");
    desk.runs(&["confirm_p1"]);
    desk.daemon().signs_each_with(2_000.into());
    let batch = desk.bb.pay_now(LotId(1), desk.now).unwrap().unwrap();
    (desk, batch)
}

#[test]
fn after_that_acknowledgement_cid_s_sale_expires_24_hours_after_it_opened_and_the_lot_is_open_with_recovered_fiat_46480()
 {
    let (mut desk, batch) = with_the_batch_sent_by_pay_now_and_cid_s_sale_open();
    assert!(acknowledges(&mut desk, batch, None));
    let before = desk.lot().reserved_fiat().get();
    desk.bb.sale_expiry_due(Time(25 * HOUR)).unwrap();
    let lot = desk.lot();
    let (reserved, recovered) = (lot.reserved_fiat().get(), lot.recovered_fiat().get());
    assert_eq!(
        (before, reserved, recovered, lot.state()),
        (33_520, 0, 46_480, LotState::Open)
    );
}

#[test]
fn a_batch_not_acknowledged_when_cid_s_sale_expires_is_still_on_payouts_and_acknowledging_it_leaves_the_lot_open()
 {
    let (mut desk, batch) = with_the_batch_sent_by_pay_now_and_cid_s_sale_open();
    desk.bb.sale_expiry_due(Time(25 * HOUR)).unwrap();
    let after_the_expiry = desk.lot().state();
    let payouts = ["menu", "2", "1"].map(|text| desk.p2(text));
    let acknowledged = acknowledges(&mut desk, batch, None);
    assert_eq!(
        (
            after_the_expiry,
            payouts[2].as_deref(),
            acknowledged,
            desk.lot().state()
        ),
        (
            LotState::Open,
            Some("Choose the payout batch to open.\n1. Lot 1 — 560,000 sats\n0. Go back"),
            true,
            LotState::Open
        )
    );
}

/// The worked lot settlement pending, with its acquisition fee of 30,000 sats entered, the reserve
/// address recorded, and its payout batch of 560,000 sats sent as `AAAA`.
fn with_the_address_and_the_batch_sent() -> (OnDesk, LotEventId) {
    let mut desk = Desk::on("on_settlement_pending");
    desk.runs(&["give_reserve_address", "p1_payout_batch_sent"]);
    let lot = desk.lot();
    let batch = lot.unacknowledged_payout_batches().next().unwrap().0;
    (desk, batch)
}

#[test]
fn when_the_daemon_holds_its_answer_to_the_custody_reserve_sign_at_the_acknowledgement_bb_signs_again_at_start_and_never_broadcasts_the_first()
 {
    let (mut desk, batch) = with_the_address_and_the_batch_sent();
    desk.daemon().answers_sign(SignAnswer::Holds);
    desk.daemon().answers_sign(signs(DDDD, 1_000));
    let acknowledging = catch_unwind(AssertUnwindSafe(|| acknowledges(&mut desk, batch, None)));
    acknowledging.expect_err("BB stops");
    let before = desk.daemon().told().len();
    let mut desk = desk.restart();
    desk.bb.broadcast_again(desk.now).unwrap();
    desk.bb.payouts_due(desk.now).unwrap();
    let payout = the_custody_reserve_payout(&desk).unwrap();
    let told = desk.daemon().told();
    assert_eq!(
        (
            desk.lot().unacknowledged_payout_batches().count(),
            told[before..].to_vec(),
            onchain_fee(&desk, payout),
            told.contains(&broadcast(CCCC))
        ),
        (
            0,
            vec![
                add(AAAA),
                broadcast(AAAA),
                add(AAAA),
                sign(&[(RESERVE_ADDRESS, 350_000)]),
                add(DDDD),
                broadcast(DDDD)
            ],
            Some(1_000),
            false
        )
    );
}

#[test]
fn when_the_daemon_signs_nothing_at_the_acknowledgement_the_batch_is_acknowledged_and_an_hour_later_350000_sats_are_sent()
 {
    let (mut desk, batch) = with_the_address_and_the_batch_sent();
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    let acknowledged = acknowledges(&mut desk, batch, None);
    let at_the_acknowledgement = the_custody_reserve_payout(&desk);
    desk.daemon().answers_sign(signs(CCCC, 1_000));
    let an_hour_later = Time(desk.now.0 + HOUR);
    let (_, told) = told_during(&mut desk, |desk| desk.bb.payouts_due(an_hour_later));
    assert_eq!(
        (
            acknowledged,
            at_the_acknowledgement,
            signs_in(&told),
            the_custody_reserve_payout(&desk).is_some()
        ),
        (true, None, vec![sign(&[(RESERVE_ADDRESS, 350_000)])], true)
    );
}

#[test]
fn the_reserve_address_before_the_sent_batch_is_acknowledged_records_and_sends_nothing_and_that_acknowledgement_sends_350000_sats()
 {
    let mut desk = Desk::on("on_p1_payout_batch_sent");
    let (given, at_the_address) =
        told_during(&mut desk, |desk| desk.records("give_reserve_address"));
    let made_then = the_custody_reserve_payout(&desk);
    desk.signs_as(&["custody_reserve_payout_sent"]);
    let (_, at_the_acknowledgement) = told_during(&mut desk, |desk| {
        desk.records("acknowledge_sent_p1_payout_batch")
    });
    let payout = the_custody_reserve_payout(&desk).unwrap();
    let sent = desk.lot().payout(payout).unwrap().transaction().is_some();
    assert_eq!(
        (
            given,
            signs_in(&at_the_address),
            made_then,
            signs_in(&at_the_acknowledgement),
            sent
        ),
        (
            true,
            vec![],
            None,
            vec![sign(&[(RESERVE_ADDRESS, 350_000)])],
            true
        )
    );
}

#[test]
fn on_the_loss_close_by_send_now_with_no_acquisition_fee_the_reserve_address_does_not_record_and_nothing_is_sent()
 {
    let mut desk = Desk::on("desk_plugin_on");
    desk.runs(&[
        "record_worked_lot",
        "send_now_most",
        "send_now_rest",
        "sent_out_payout_batch_sent",
        "acknowledge_sent_out_payout_batch_sent",
    ]);
    let (given, told) = told_during(&mut desk, |desk| desk.records("give_reserve_address"));
    assert_eq!(
        (given, signs_in(&told), desk.lot().custody_reserve_payout()),
        (false, vec![], None)
    );
}

#[test]
fn when_the_daemon_signs_nothing_at_the_reserve_address_it_is_recorded_and_an_hour_later_320000_sats_are_sent()
 {
    let mut desk = Desk::on("on_both_sales_open");
    desk.runs(&[
        "confirm_p1",
        "confirm_p1c",
        "p1_payout_batch_sent",
        "acknowledge_sent_p1_payout_batch",
    ]);
    desk.daemon().answers_sign(SignAnswer::NoAnswer);
    let given = desk.records("give_reserve_address");
    let at_the_address = desk
        .lot()
        .custody_reserve_payout()
        .map(|payout| matches!(payout, CustodyReservePayout::NotMade { .. }));
    desk.signs_as(&["custody_reserve_payout_sent"]);
    let an_hour_later = Time(desk.now.0 + HOUR);
    let (_, told) = told_during(&mut desk, |desk| desk.bb.payouts_due(an_hour_later));
    assert_eq!(
        (given, at_the_address, signs_in(&told)),
        (true, Some(true), vec![sign(&[(RESERVE_ADDRESS, 320_000)])])
    );
}

#[test]
fn an_open_lot_and_a_closing_lot_record_no_reserve_address_and_send_nothing() {
    let mut open = Desk::on("desk_plugin_on");
    open.runs(&["record_worked_lot"]);
    let mut closing = Desk::on("on_both_sales_open");
    closing.runs(&["confirm_p1"]);
    let given = [&mut open, &mut closing].map(|desk| {
        let (given, told) = told_during(desk, |desk| desk.records("give_reserve_address"));
        (given, told)
    });
    assert_eq!(given, [(false, vec![]), (false, vec![])]);
}

/// A recovered lot whose custodial sats are 500,000 and that has 500 sats left after its sale
/// allocations and payout-batch fees, with `fee` entered, and its custody-reserve payout sent with
/// an on-chain fee of 1,000 sats.
fn with_500_sats_left_sent(fee: Option<&str>) -> OnDesk {
    let mut desk = Desk::on("desk_plugin_on");
    let lot = Recorded {
        net_sats: 500_500.into(),
        acquisition_price: per_bitcoin(8_371_600),
        purchase_cost: 41_900.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    };
    desk.bb.record_lot(lot, desk.now).unwrap().unwrap();
    desk.runs(&["add_p1c"]);
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let request = Request::Fiat(41_900.into());
    let opened = desk
        .bb
        .open_sale(&CID.parse().unwrap(), request, None, desk.now, &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("the P1C's sale opens");
    };
    assert_eq!(desk.lot().saleable_sats(), 500.into());
    desk.bb.confirm_fiat(sale, desk.now).unwrap().unwrap();
    let then = ["give_reserve_address", "custody_reserve_payout_sent"];
    let acts: Vec<_> = fee.into_iter().chain(then).collect();
    desk.runs(&acts);
    desk
}

/// The payout, gross profit sats, P2 profit sats, referral commission sats, and the lot's state.
fn figures(desk: &OnDesk) -> (u128, i128, Option<i128>, Option<u128>, LotState) {
    let lot = desk.lot();
    let p2_profit_sats = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    let referral = desk.bb.referral_commission_sats(LotId(1)).unwrap();
    let referral = referral.map(|sales| sales.into_values().map(Sats::get).sum());
    (
        lot.custody_reserve_payout_sats().get(),
        lot.gross_profit_sats().get(),
        p2_profit_sats.map(SignedSats::get),
        referral,
        lot.state(),
    )
}

#[test]
fn acknowledging_the_sent_uncovered_custody_reserve_payout_of_530000_sats_omits_the_fee_and_locks_the_lot_at_minus_30500()
 {
    let mut desk = with_500_sats_left_sent(Some("enter_acquisition_fee"));
    let acknowledged = desk.records("acknowledge_sent_custody_reserve_payout");
    assert_eq!(
        (acknowledged, figures(&desk)),
        (
            true,
            (530_000, -30_500, Some(-30_500), Some(0), LotState::Locked)
        )
    );
}

#[test]
fn acknowledging_the_sent_uncovered_custody_reserve_payout_of_500000_sats_omits_the_fee_and_locks_the_lot_at_minus_500()
 {
    let mut desk = with_500_sats_left_sent(None);
    let acknowledged = desk.records("acknowledge_sent_custody_reserve_payout");
    assert_eq!(
        (acknowledged, figures(&desk)),
        (true, (500_000, -500, Some(-500), Some(0), LotState::Locked))
    );
}

#[test]
fn an_acquisition_fee_entered_after_the_500000_sats_send_does_not_record_and_sends_no_further_payout()
 {
    let mut desk = with_500_sats_left_sent(None);
    let (entered, told) = told_during(&mut desk, |desk| {
        let entered = desk.records("enter_acquisition_fee");
        desk.bb.payouts_due(desk.now).unwrap();
        entered
    });
    let made = desk.lot_events().into_iter();
    let made = made.filter(|(.., event)| matches!(event, LotEvent::CustodyReservePayout { .. }));
    assert_eq!(
        (
            entered,
            desk.lot().custody_reserve_payout_sats().get(),
            signs_in(&told),
            made.count()
        ),
        (false, 500_000, vec![], 1)
    );
}

#[test]
fn an_acquisition_fee_on_the_loss_close_by_send_now_after_its_sent_batch_is_acknowledged_records_and_tells_the_daemon_to_send_nothing()
 {
    let mut desk = Desk::on("desk_plugin_on");
    let given = &desk.cases["given"]["on_sent_out_with_fee"]["acts"];
    let acts: Vec<String> = given
        .as_array()
        .unwrap()
        .iter()
        .map(|act| act.as_str().unwrap().to_owned())
        .collect();
    let (last, before) = acts.split_last().unwrap();
    let before: Vec<&str> = before.iter().map(String::as_str).collect();
    desk.runs(&before);
    let events = desk.lot_events().len();
    let (recorded, told) = told_during(&mut desk, |desk| desk.records(last));
    let appended: Vec<_> = desk
        .lot_events()
        .split_off(events)
        .into_iter()
        .map(|(.., event)| event)
        .collect();
    let (reads, expected) = desk.reads("on_sent_out_with_fee");
    let fee = LotEvent::AcquisitionFee {
        sats: 30_000.into(),
    };
    assert_eq!(
        (recorded, appended, signs_in(&told), reads),
        (true, vec![fee], vec![], expected)
    );
}
