#[expect(dead_code, reason = "these cases send no message")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::{Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEvent, LotEventId, LotId, LotState, Offering, Recorded,
    Sending,
};
use bitcoin_buddy::domain::money::{FiatPerBitcoin, SignedSats};
use bitcoin_buddy::domain::pricing::NoSale;
use case_desk::{Desk, WREN};

const CID: &str = "+910000000012";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

/// Reads of Code item `referral-at-lock`. P2 profit sats are one of them on a lot whose referral
/// commission sats are above 0, as the worked lot's are.
const REFERRAL_AT_LOCK: [&str; 1] = ["referral_commission_sats"];
const REFERRAL_AT_LOCK_ON_THE_WORKED_LOT: [&str; 2] =
    ["p2_profit_sats", "referral_commission_sats"];

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn after(given: &str, acts: &[&str]) -> Desk {
    let mut desk = Desk::at(given);
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

fn how_many_returned(desk: &Desk) -> usize {
    let events = desk.lot_events().into_iter();
    let made = events.filter(|(.., event)| matches!(event, LotEvent::CustodyReservePayout { .. }));
    made.count()
}

fn the_returned_payout(desk: &Desk) -> LotEventId {
    match desk.lot().custody_reserve_payout() {
        Some(CustodyReservePayout::Made { id, .. }) => id,
        payout => panic!("{payout:?}"),
    }
}

fn acknowledges(desk: &mut Desk, payout: LotEventId, fee: u64) {
    let fee = Some(fee.into());
    let acknowledged = desk.bb.acknowledge_payout(LotId(1), payout, fee, desk.now);
    assert!(
        acknowledged.unwrap().is_some(),
        "the acknowledgement records"
    );
}

/// A recovered lot whose custodial sats are 500,000 and that has 500 sats left after its sale
/// allocations and payout-batch fees: the P1C buys 500,000 of its 500,500 net sats for its whole
/// purchase cost, and owes no payout batch.
fn with_500_sats_left(fee: Option<&str>) -> Desk {
    let mut desk = Desk::at("desk");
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
    assert!(desk.records("add_p1c"));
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
    for act in fee.into_iter().chain(["give_reserve_address"]) {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

fn acknowledged_with_1000_sats(mut desk: Desk) -> Desk {
    let payout = the_returned_payout(&desk);
    acknowledges(&mut desk, payout, 1_000);
    desk
}

#[test]
fn acknowledging_the_custody_reserve_payout_locks_the_worked_lot_with_gross_profit_sats_153666() {
    let mut desk = Desk::at("custody_reserve_payout_returned");
    let recorded = desk.records("acknowledge_custody_reserve_payout");
    let (reads, expected) = desk.reads_but("locked", &REFERRAL_AT_LOCK_ON_THE_WORKED_LOT);
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_later_lot_leaves_the_locked_lot_s_custodial_sats_and_broadcasts_nothing() {
    let mut desk = Desk::at("locked");
    let before = desk.lot_events();
    let recorded = desk.records("record_later_lot");
    let (reads, expected) =
        desk.reads_but("later_lot_recorded", &REFERRAL_AT_LOCK_ON_THE_WORKED_LOT);
    assert_eq!(
        (recorded, reads, desk.lot_events()),
        (true, expected, before)
    );
}

#[test]
fn acknowledging_the_custody_reserve_payout_of_350000_sats_with_1000_sats_records_that_fee_locks_the_lot_and_returns_no_further_payout()
 {
    let mut desk = Desk::at("custody_reserve_payout_returned");
    let payout = the_returned_payout(&desk);
    acknowledges(&mut desk, payout, 1_000);
    desk.bb.payouts_due(desk.now).unwrap();
    let lot = desk.lot();
    assert_eq!(
        (
            lot.payout(payout).unwrap().onchain_fee(),
            lot.state(),
            how_many_returned(&desk)
        ),
        (Some(1_000.into()), LotState::Locked, 1)
    );
}

#[test]
fn acknowledging_the_custody_reserve_payout_of_320000_sats_after_a_refused_acquisition_fee_locks_the_lot()
 {
    let mut desk = Desk::at("nofee_custody_reserve_payout_returned");
    let fee_recorded = desk.records("enter_acquisition_fee");
    let acknowledged = desk.records("acknowledge_custody_reserve_payout");
    let (reads, expected) = desk.reads("nofee_locked");
    assert_eq!((fee_recorded, acknowledged, reads), (false, true, expected));
}

#[test]
fn an_acquisition_fee_does_not_enter_after_the_lot_locks() {
    let mut desk = Desk::at("nofee_locked");
    let before = desk.lot_events();
    let recorded = desk.records("enter_acquisition_fee");
    assert_eq!(
        (recorded, desk.lot_events(), desk.lot().state()),
        (false, before, LotState::Locked)
    );
}

#[test]
fn acknowledging_the_payout_batch_of_560000_sats_leaves_the_lot_settlement_pending() {
    let desk = after(
        "settlement_pending",
        &["p1_payout_batch", "acknowledge_p1_payout_batch"],
    );
    assert_eq!(desk.lot().state(), LotState::SettlementPending);
}

#[test]
fn acknowledging_the_send_now_payout_batch_of_a_lot_with_no_custody_reserve_payout_locks_it_and_returns_none()
 {
    let mut desk = Desk::at("send_now_recovered");
    let acts = ["send_now_payout_batch", "acknowledge_send_now_payout_batch"];
    let recorded = acts.map(|act| desk.records(act));
    let (reads, expected) = desk.reads("send_now_locked");
    assert_eq!(
        (recorded, reads, how_many_returned(&desk)),
        ([true; 2], expected, 0)
    );
}

#[test]
fn acknowledging_an_uncovered_custody_reserve_payout_of_500000_sats_locks_the_lot_with_gross_profit_sats_of_minus_500()
 {
    let desk = acknowledged_with_1000_sats(with_500_sats_left(None));
    let lot = desk.lot();
    assert_eq!(
        (
            lot.custody_reserve_payout_sats().get(),
            lot.gross_profit_sats().get(),
            lot.state()
        ),
        (500_000, -500, LotState::Locked)
    );
}

#[test]
fn acknowledging_an_uncovered_custody_reserve_payout_of_530000_sats_with_its_acquisition_fee_locks_the_lot_with_gross_profit_sats_of_minus_30500()
 {
    let with_the_fee = with_500_sats_left(Some("enter_acquisition_fee"));
    let desk = acknowledged_with_1000_sats(with_the_fee);
    let lot = desk.lot();
    assert_eq!(
        (
            lot.custody_reserve_payout_sats().get(),
            lot.gross_profit_sats().get(),
            lot.state()
        ),
        (530_000, -30_500, LotState::Locked)
    );
}

#[test]
fn a_p1_naming_46480_on_the_locked_worked_lot_opens_no_sale_and_the_lot_stays_locked() {
    let mut desk = Desk::at("locked");
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let request = Request::Fiat(46_480.into());
    let wren = WREN.parse().unwrap();
    let opened = desk
        .bb
        .open_sale(&wren, request, DESTINATION.parse().ok(), desk.now, &oracle);
    let lot = desk.lot();
    assert_eq!(
        (
            opened.unwrap(),
            lot.reserved_fiat().get(),
            lot.recovered_fiat().get(),
            lot.state()
        ),
        (
            Some(SaleOutcome::NoSale(NoSale::LotNotOpen)),
            0,
            80_000,
            LotState::Locked
        )
    );
}

#[test]
fn a_send_now_external_sale_of_50000_sats_for_4000_on_the_locked_worked_lot_does_not_record() {
    let mut desk = Desk::at("locked");
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        note: None,
    };
    let recorded = desk.bb.record_external_sale(LotId(1), sale, desk.now);
    let lot = desk.lot();
    assert_eq!(
        (recorded.unwrap(), lot.recovered_fiat().get(), lot.state()),
        (None, 80_000, LotState::Locked)
    );
}

#[test]
fn the_low_remainder_lot_locks_with_gross_profit_sats_and_p2_profit_sats_of_minus_11000() {
    let desk = Desk::at("low_remainder_locked");
    let (reads, expected) = desk.reads_but("low_remainder_locked", &REFERRAL_AT_LOCK);
    assert_eq!(reads, expected);
}

#[test]
fn p2_profit_sats_are_read_at_lock_and_a_later_lot_leaves_them_as_they_were() {
    let mut desk = Desk::at("locked");
    let at_lock = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    assert!(desk.records("record_later_lot"));
    let after_the_later_lot = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    assert_eq!((at_lock.is_some(), after_the_later_lot), (true, at_lock));
}

#[test]
fn the_uncovered_custody_reserve_payout_of_500000_sats_leaves_p2_profit_sats_of_minus_500() {
    let desk = acknowledged_with_1000_sats(with_500_sats_left(None));
    let p2_profit_sats = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    assert_eq!(p2_profit_sats.map(SignedSats::get), Some(-500));
}

#[test]
fn the_uncovered_custody_reserve_payout_of_530000_sats_leaves_p2_profit_sats_of_minus_30500() {
    let with_the_fee = with_500_sats_left(Some("enter_acquisition_fee"));
    let desk = acknowledged_with_1000_sats(with_the_fee);
    let p2_profit_sats = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    assert_eq!(p2_profit_sats.map(SignedSats::get), Some(-30_500));
}
