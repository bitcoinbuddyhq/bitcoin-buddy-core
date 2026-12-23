#[expect(dead_code, reason = "these cases send no message")]
mod case_desk;
mod electrum_on;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FixtureDaemon;
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, LotEvent, LotEventId, LotId, LotState, Sending,
};
use case_desk::Desk;
use electrum_on::electrum_on;
use rusqlite::Connection;

const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
const OTHER_RESERVE_ADDRESS: &str =
    "bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

fn returned(desk: &Desk) -> Option<(String, u128)> {
    let lot = desk.lot();
    match lot.custody_reserve_payout() {
        Some(CustodyReservePayout::Made { address, .. }) => {
            Some((address.to_string(), lot.custody_reserve_payout_sats().get()))
        }
        _ => None,
    }
}

fn to_the_reserve_address(sats: u128) -> (String, u128) {
    (RESERVE_ADDRESS.to_owned(), sats)
}

fn recorded_address(desk: &Desk) -> Option<String> {
    use CustodyReservePayout::{Made, NotMade};
    match desk.lot().custody_reserve_payout() {
        Some(NotMade { address } | Made { address, .. }) => Some(address.to_string()),
        _ => None,
    }
}

fn how_many_returned(desk: &Desk) -> usize {
    let events = desk.lot_events().into_iter();
    let made = events.filter(|(.., event)| matches!(event, LotEvent::CustodyReservePayout { .. }));
    made.count()
}

fn after(given: &str, acts: &[&str]) -> Desk {
    let mut desk = Desk::at(given);
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

fn settlement_pending() -> Desk {
    let acts = ["confirm_p1", "confirm_p1c", "p1_payout_batch"];
    after("both_sales_open", &acts)
}

fn sold_whole(send: Sending) -> Desk {
    let mut desk = Desk::at("offered");
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 80_000.into(),
        sats: 1_000_000.into(),
        send,
        note: None,
    };
    let recorded = desk.bb.record_external_sale(LotId(1), sale, desk.now);
    assert!(recorded.unwrap().is_some(), "the external sale records");
    desk
}

fn to_the_recipient() -> Sending {
    Sending::Now {
        recipient: RECIPIENT.parse().unwrap(),
    }
}

fn acknowledges(desk: &mut Desk, payout: LotEventId, fee: u64) {
    let fee = Some(fee.into());
    let acknowledged = desk
        .bb
        .acknowledge_payout(LotId(1), payout, fee, desk.now)
        .unwrap();
    assert!(acknowledged.is_some(), "the acknowledgement records");
}

fn returns_and_acknowledges_its_batch(desk: &mut Desk) {
    let batch = desk.bb.pay_now(LotId(1), desk.now).unwrap().unwrap();
    acknowledges(desk, batch, 2_000);
}

fn with_the_plugin_on(desk: &Desk) -> Bb<FixtureDaemon> {
    let bb = Bb::open(&desk.path()).unwrap();
    electrum_on(bb, FixtureDaemon::new(None))
}

fn stops_bb_as_it_returns_the_payout(desk: &Desk) {
    let file = Connection::open(desk.path()).unwrap();
    let fault = "CREATE TRIGGER fault BEFORE INSERT ON lot_event
        WHEN NEW.kind = 'custody-reserve payout'
        BEGIN SELECT RAISE(FAIL, 'fault'); END";
    file.execute_batch(fault).unwrap();
}

fn the_batch(desk: &Desk) -> LotEventId {
    let lot = desk.lot();
    let (batch, _) = lot.unacknowledged_payout_batches().next().unwrap();
    batch
}

#[test]
fn a_reserve_address_given_before_the_payout_batch_is_returned_is_recorded_and_returns_no_payout() {
    let mut desk = Desk::at("settlement_pending");
    let recorded = desk.records("give_reserve_address");
    assert_eq!(
        (
            recorded,
            recorded_address(&desk).as_deref(),
            how_many_returned(&desk),
            desk.lot().unacknowledged_payout_batches().count()
        ),
        (true, Some(RESERVE_ADDRESS), 0, 0)
    );
}

#[test]
fn acknowledging_the_payout_batch_then_returns_one_custody_reserve_payout_of_350000_sats_and_the_lot_stays_settlement_pending()
 {
    let mut desk = after("reserve_given", &["p1_payout_batch"]);
    let batch = the_batch(&desk);
    acknowledges(&mut desk, batch, 2_000);
    let lot = desk.lot();
    assert_eq!(
        (
            returned(&desk),
            how_many_returned(&desk),
            lot.payout(batch).unwrap().onchain_fee(),
            lot.state()
        ),
        (
            Some(to_the_reserve_address(350_000)),
            1,
            Some(2_000.into()),
            LotState::SettlementPending
        )
    );
}

#[test]
fn with_no_reserve_address_neither_the_acknowledgement_nor_the_retry_returns_a_payout() {
    let mut desk = settlement_pending();
    assert!(desk.records("acknowledge_p1_payout_batch"));
    desk.bb.payouts_due(desk.now).unwrap();
    assert_eq!(how_many_returned(&desk), 0);
}

#[test]
fn a_reserve_address_given_after_the_payout_batch_is_acknowledged_returns_320000_sats_at_once() {
    let mut desk = settlement_pending();
    assert!(desk.records("acknowledge_p1_payout_batch"));
    let recorded = desk.records("give_reserve_address");
    assert_eq!(
        (recorded, returned(&desk)),
        (true, Some(to_the_reserve_address(320_000)))
    );
}

#[test]
fn an_acquisition_fee_entered_after_the_custody_reserve_payout_is_returned_does_not_record_and_it_stays_320000_sats()
 {
    let given = "nofee_custody_reserve_payout_returned";
    let mut desk = Desk::at(given);
    let recorded = desk.records("enter_acquisition_fee");
    let (reads, expected) = desk.reads(given);
    assert_eq!(
        (
            recorded,
            desk.lot().acquisition_fee(),
            reads,
            returned(&desk)
        ),
        (false, None, expected, Some(to_the_reserve_address(320_000)))
    );
}

#[test]
fn with_an_acquisition_fee_of_140000_sats_the_custody_reserve_payout_is_460000_sats() {
    let mut desk = settlement_pending();
    for act in [
        "enter_other_acquisition_fee",
        "give_reserve_address",
        "acknowledge_p1_payout_batch",
    ] {
        assert!(desk.records(act), "{act} did not record");
    }
    assert_eq!(returned(&desk), Some(to_the_reserve_address(460_000)));
}

#[test]
fn an_open_lot_a_closing_lot_and_a_settlement_pending_lot_with_no_source_record_no_reserve_address()
{
    let givens = ["recorded", "both_open_with_fee", "send_now_recovered"];
    let refused = givens.map(|given| {
        let mut desk = Desk::at(given);
        let before = desk.lot_events();
        let recorded = desk.records("give_reserve_address");
        (recorded, desk.lot_events() == before)
    });
    assert_eq!(refused, [(false, true); 3]);
}

#[test]
fn a_second_reserve_address_given_before_the_payout_replaces_the_first_and_returns_no_payout() {
    let mut desk = Desk::at("reserve_given");
    let recorded = desk.records("give_other_reserve_address");
    assert_eq!(
        (
            recorded,
            recorded_address(&desk).as_deref(),
            how_many_returned(&desk)
        ),
        (true, Some(OTHER_RESERVE_ADDRESS), 0)
    );
}

#[test]
fn the_custody_reserve_payout_of_350000_sats_goes_to_the_reserve_address_given_last() {
    let acts = ["acknowledge_p1_payout_batch"];
    let desk = after("reserve_replaced", &acts);
    let to_the_last = Some((OTHER_RESERVE_ADDRESS.to_owned(), 350_000));
    assert_eq!(
        (returned(&desk), how_many_returned(&desk)),
        (to_the_last, 1)
    );
}

#[test]
fn a_reserve_address_given_after_the_payout_is_returned_does_not_record_and_the_payout_keeps_its_address()
 {
    let acts = ["acknowledge_p1_payout_batch"];
    let mut desk = after("reserve_replaced", &acts);
    let recorded = desk.records("give_reserve_address");
    let to_the_last = Some((OTHER_RESERVE_ADDRESS.to_owned(), 350_000));
    assert_eq!((recorded, returned(&desk)), (false, to_the_last));
}

#[test]
fn a_send_later_external_sale_of_1000000_sats_is_the_custody_reserve_payout_with_the_entered_fee() {
    let payouts = [None, Some("enter_acquisition_fee")].map(|fee| {
        let mut desk = sold_whole(Sending::Later);
        for act in fee.into_iter().chain(["give_reserve_address"]) {
            assert!(desk.records(act), "{act} did not record");
        }
        returned(&desk)
    });
    assert_eq!(
        payouts,
        [
            Some(to_the_reserve_address(1_000_000)),
            Some(to_the_reserve_address(1_030_000))
        ]
    );
}

#[test]
fn with_a_send_now_external_sale_only_the_entered_fee_of_30000_sats_is_returned_once_its_batch_is_acknowledged()
 {
    let mut desk = sold_whole(to_the_recipient());
    for act in ["enter_acquisition_fee", "give_reserve_address"] {
        assert!(desk.records(act), "{act} did not record");
    }
    let before = returned(&desk);
    returns_and_acknowledges_its_batch(&mut desk);
    assert_eq!(
        (before, returned(&desk)),
        (None, Some(to_the_reserve_address(30_000)))
    );
}

#[test]
fn with_a_send_now_external_sale_and_no_fee_acknowledging_its_batch_returns_no_custody_reserve_payout_and_locks_the_lot()
 {
    let mut desk = sold_whole(to_the_recipient());
    returns_and_acknowledges_its_batch(&mut desk);
    assert_eq!(
        (how_many_returned(&desk), desk.lot().state()),
        (0, LotState::Locked)
    );
}

#[test]
fn after_a_stop_right_after_the_acknowledgement_the_lot_has_its_one_payout_of_320000_sats_and_the_retry_returns_no_other()
 {
    let mut desk = settlement_pending();
    for act in ["give_reserve_address", "acknowledge_p1_payout_batch"] {
        assert!(desk.records(act), "{act} did not record");
    }
    let mut desk = desk.restart();
    let at_the_start = returned(&desk);
    desk.bb.payouts_due(desk.now).unwrap();
    assert_eq!(
        (at_the_start, how_many_returned(&desk)),
        (Some(to_the_reserve_address(320_000)), 1)
    );
}

#[test]
fn a_fault_as_the_acknowledgement_returns_the_payout_records_no_acknowledgement() {
    let mut desk = settlement_pending();
    assert!(desk.records("give_reserve_address"));
    let (batch, before) = (the_batch(&desk), desk.lot_events());
    stops_bb_as_it_returns_the_payout(&desk);
    let fee = Some(2_000.into());
    let stopped = desk.bb.acknowledge_payout(LotId(1), batch, fee, desk.now);
    assert_eq!((stopped.is_err(), desk.lot_events()), (true, before));
}

#[test]
fn a_fault_as_the_reserve_address_returns_the_payout_records_no_reserve_address() {
    let mut desk = settlement_pending();
    assert!(desk.records("acknowledge_p1_payout_batch"));
    let before = desk.lot_events();
    stops_bb_as_it_returns_the_payout(&desk);
    let address = RESERVE_ADDRESS.parse().unwrap();
    let stopped = desk.bb.give_reserve_address(LotId(1), address, desk.now);
    assert_eq!((stopped.is_err(), desk.lot_events()), (true, before));
}

#[test]
fn with_the_electrum_plugin_on_the_acknowledgement_returns_no_payout_and_the_retry_after_a_restart_with_it_off_returns_one_of_320000_sats()
 {
    let mut desk = settlement_pending();
    assert!(desk.records("give_reserve_address"));
    let mut plugin_on = with_the_plugin_on(&desk);
    let fee = Some(2_000.into());
    let acknowledged = plugin_on.acknowledge_payout(LotId(1), the_batch(&desk), fee, desk.now);
    plugin_on.payouts_due(desk.now).unwrap();
    plugin_on.turn_off_electrum().unwrap();
    drop(plugin_on);
    let mut desk = desk.restart();
    let with_it_on = (acknowledged.unwrap().is_some(), how_many_returned(&desk));
    desk.bb.payouts_due(desk.now).unwrap();
    let after_the_retry = returned(&desk);
    desk.bb.payouts_due(desk.now).unwrap();
    assert_eq!(
        (with_it_on, after_the_retry, how_many_returned(&desk)),
        ((true, 0), Some(to_the_reserve_address(320_000)), 1)
    );
}

#[test]
fn with_the_electrum_plugin_on_a_reserve_address_is_recorded_and_returns_no_manual_payout() {
    let mut desk = settlement_pending();
    assert!(desk.records("acknowledge_p1_payout_batch"));
    let address = RESERVE_ADDRESS.parse().unwrap();
    let mut plugin_on = with_the_plugin_on(&desk);
    let given = plugin_on.give_reserve_address(LotId(1), address, desk.now);
    assert_eq!(
        (
            given.unwrap().is_some(),
            recorded_address(&desk).as_deref(),
            how_many_returned(&desk)
        ),
        (true, Some(RESERVE_ADDRESS), 0)
    );
}
