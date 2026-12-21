//! Runs the seams of Code item `loss-close`, and the lot cases that name it.

#[expect(dead_code, reason = "these cases send no message")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::{Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyReservePayout, ExternalSale, Lot, LotEvent, LotId, LotState, Sending,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin, Sats, SignedSats};
use case_desk::Desk;

const CID: &str = "+910000000012";
const AR0S: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const XY2K: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";

fn after(given: &str, acts: &[&str]) -> Desk {
    let mut desk = Desk::at(given);
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

/// Whether `act` records, with the lot events it appends.
fn appended_by(desk: &mut Desk, act: &str) -> (bool, Vec<LotEvent>) {
    let before = desk.lot_events().len();
    let recorded = desk.records(act);
    let appended = desk.lot_events().split_off(before).into_iter();
    (recorded, appended.map(|(.., event)| event).collect())
}

/// Each external sale's price, in whole fiat per bitcoin, in the order P2 recorded them.
fn prices(lot: &Lot) -> Vec<Option<u64>> {
    let price = |sale: &ExternalSale| sale.price().and_then(FiatPerBitcoin::whole_per_bitcoin);
    let sales = lot.external_sales();
    sales.map(|(_, sale)| price(sale).map(Fiat::get)).collect()
}

fn recovered_saleable_and_state(lot: &Lot) -> (u64, u128, LotState) {
    (
        lot.recovered_fiat().get(),
        lot.saleable_sats().get(),
        lot.state(),
    )
}

/// The custody-reserve payout returned and not yet acknowledged, with its sats.
fn returned(desk: &Desk) -> Option<(String, u128)> {
    let lot = desk.lot();
    match lot.custody_reserve_payout() {
        Some(CustodyReservePayout::Made { address, .. }) => {
            Some((address.to_string(), lot.custody_reserve_payout_sats().get()))
        }
        _ => None,
    }
}

/// The on-chain fee recorded for the first payout `made` matches.
fn recorded_fee(desk: &Desk, made: fn(&LotEvent) -> bool) -> Option<u128> {
    let mut events = desk.lot_events().into_iter();
    let (payout, ..) = events.find(|(.., event)| made(event)).unwrap();
    let fee = desk.lot().payout(payout).unwrap().onchain_fee();
    fee.map(Sats::get)
}

fn p2_profit_sats(desk: &Desk) -> Option<i128> {
    let p2_profit_sats = desk.bb.p2_profit_sats(LotId(1)).unwrap();
    p2_profit_sats.map(SignedSats::get)
}

#[test]
fn an_acquisition_fee_on_the_lot_closed_at_a_loss_by_send_now_after_its_payout_batch_is_acknowledged_records_and_returns_no_payout()
 {
    let mut desk = after(
        "sent_out",
        &["sent_out_payout_batch", "acknowledge_sent_out_payout_batch"],
    );
    let (recorded, appended) = appended_by(&mut desk, "enter_acquisition_fee");
    let (reads, expected) = desk.reads("sent_out_with_fee");
    let fee = LotEvent::AcquisitionFee {
        sats: 30_000.into(),
    };
    assert_eq!((recorded, reads, appended), (true, expected, vec![fee]));
}

#[test]
fn after_the_custody_reserve_payout_of_the_lot_closed_at_a_loss_is_acknowledged_an_acquisition_fee_does_not_record_and_no_further_payout_is_returned()
 {
    let mut desk = Desk::at("loss_nofee_custody_reserve_payout_acknowledged");
    let before = desk.lot_events();
    let recorded = desk.records("enter_acquisition_fee");
    desk.bb.payouts_due(desk.now).unwrap();
    let (reads, expected) = desk.reads("loss_nofee_custody_reserve_payout_acknowledged");
    assert_eq!(
        (recorded, reads, desk.lot_events()),
        (false, expected, before)
    );
}

#[test]
fn confirming_the_p1c_sale_that_holds_the_last_saleable_sats_closes_the_lot_at_a_loss_and_returns_no_payout()
 {
    let mut desk = Desk::at("p1c_holds_rest");
    let (recorded, appended) = appended_by(&mut desk, "confirm_p1c_rest");
    let (reads, expected) = desk.reads("p1c_rest_confirmed");
    let sale = desk.sale("p1c_opens_sale_for_rest").sale;
    let confirmation = LotEvent::FiatConfirmation { sale };
    assert_eq!(
        (recorded, reads, appended),
        (true, expected, vec![confirmation])
    );
}

#[test]
fn acknowledging_the_custody_reserve_payout_of_the_lot_closed_at_a_loss_leaves_it_closed_at_a_loss_with_gross_profit_sats_of_minus_31000()
 {
    let mut desk = after("loss_reserve_given", &["custody_reserve_payout"]);
    let recorded = desk.records("acknowledge_custody_reserve_payout");
    let (reads, expected) = desk.reads("loss_acknowledged");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn send_later_of_946416_sats_for_59151_fiat_records_at_price_6250000_and_the_worked_lot_stays_open()
{
    let mut desk = Desk::at("recorded");
    let recorded = desk.records("send_later_most");
    let (reads, expected) = desk.reads("send_later_most_recorded");
    assert_eq!(
        (recorded, reads, prices(&desk.lot())),
        (true, expected, vec![Some(6_250_000)])
    );
}

#[test]
fn send_later_of_the_last_120250_sats_for_4810_fiat_records_at_price_4000000_and_closes_the_worked_lot_at_a_loss()
 {
    let mut desk = Desk::at("send_later_most_recorded");
    let recorded = desk.records("send_later_rest");
    let (reads, expected) = desk.reads("send_later_all");
    let price = prices(&desk.lot()).pop().flatten();
    assert_eq!((recorded, reads, price), (true, expected, Some(4_000_000)));
}

#[test]
fn an_acquisition_fee_of_30000_sats_records_on_the_lot_closed_at_a_loss_and_net_sats_stay_1066666()
{
    let mut desk = Desk::at("send_later_all");
    let recorded = desk.records("enter_acquisition_fee");
    let lot = desk.lot();
    assert_eq!(
        (
            recorded,
            lot.acquisition_fee().map(Sats::get),
            lot.net_sats().get(),
            lot.state()
        ),
        (true, Some(30_000), 1_066_666, LotState::ClosedAtLoss)
    );
}

#[test]
fn a_send_now_external_sale_of_50000_sats_for_4000_on_the_lot_closed_at_a_loss_does_not_record() {
    let mut desk = after("send_later_all", &["enter_acquisition_fee"]);
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: AR0S.parse().unwrap(),
        },
        note: None,
    };
    let recorded = desk.bb.record_external_sale(LotId(1), sale, desk.now);
    let lot = desk.lot();
    assert_eq!(
        (recorded.unwrap(), lot.recovered_fiat().get(), lot.state()),
        (None, 63_961, LotState::ClosedAtLoss)
    );
}

#[test]
fn the_custody_reserve_payout_of_the_lot_closed_at_a_loss_by_send_later_moves_both_allocations_and_the_acquisition_fee()
 {
    let desk = after("send_later_all", &["enter_acquisition_fee"]);
    assert_eq!(desk.lot().custody_reserve_payout_sats().get(), 1_096_666);
}

#[test]
fn with_the_p1c_sale_holding_the_last_saleable_sats_send_later_of_120250_sats_for_4810_does_not_record_and_the_lot_stays_open()
 {
    let mut desk = Desk::at("p1c_holds_rest");
    let recorded = desk.records("send_later_rest");
    let (reads, expected) = desk.reads("p1c_holds_rest");
    assert_eq!(
        (recorded, reads, desk.lot().recovered_fiat().get()),
        (false, expected, 59_151)
    );
}

#[test]
fn send_now_of_946416_sats_for_59151_fiat_records_and_the_fresh_worked_lot_stays_open() {
    let mut desk = Desk::at("recorded");
    let recorded = desk.records("send_now_most");
    assert_eq!(
        (recorded, recovered_saleable_and_state(&desk.lot())),
        (true, (59_151, 120_250, LotState::Open))
    );
}

#[test]
fn send_now_of_the_last_120250_sats_for_4810_fiat_records_at_price_4000000_and_closes_the_lot_at_a_loss()
 {
    let mut desk = after("recorded", &["send_now_most"]);
    let recorded = desk.records("send_now_rest");
    let (reads, expected) = desk.reads("sent_out");
    let price = prices(&desk.lot()).pop().flatten();
    assert_eq!((recorded, reads, price), (true, expected, Some(4_000_000)));
}

#[test]
fn at_168_hours_the_lot_closed_at_a_loss_by_send_now_returns_one_payout_batch_of_946416_sats_and_120250_sats_to_their_recipients()
 {
    let mut desk = Desk::at("sent_out");
    let returned = desk.records("sent_out_payout_batch");
    let lot = desk.lot();
    let batches = lot.unacknowledged_payout_batches().map(|(_, outputs)| {
        let outputs = outputs.into_iter();
        let outputs = outputs.map(|output| (output.address.to_string(), output.sats.get()));
        outputs.collect::<Vec<_>>()
    });
    assert_eq!(
        (returned, batches.collect::<Vec<_>>()),
        (
            true,
            vec![vec![(AR0S.to_owned(), 946_416), (XY2K.to_owned(), 120_250)]]
        )
    );
}

#[test]
fn acknowledging_that_payout_batch_with_2000_sats_records_the_fee_leaves_p2_profit_sats_of_minus_2000_and_the_lot_closed_at_a_loss()
 {
    let mut desk = after("sent_out", &["sent_out_payout_batch"]);
    let recorded = desk.records("acknowledge_sent_out_payout_batch");
    let batch = |event: &LotEvent| matches!(event, LotEvent::PayoutBatch { .. });
    assert_eq!(
        (
            recorded,
            recorded_fee(&desk, batch),
            p2_profit_sats(&desk),
            desk.lot().state()
        ),
        (true, Some(2_000), Some(-2_000), LotState::ClosedAtLoss)
    );
}

#[test]
fn an_acquisition_fee_of_30000_sats_on_the_lot_closed_at_a_loss_by_send_now_is_a_custody_reserve_payout_of_30000_sats()
 {
    let mut desk = Desk::at("sent_out");
    let recorded = desk.records("enter_acquisition_fee");
    let (reads, expected) = desk.reads("sent_out_fee_entered");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn on_the_offered_lot_send_later_of_946416_sats_for_59151_fiat_records_at_price_6250000_and_the_lot_stays_offered()
 {
    let mut desk = Desk::at("offered");
    let recorded = desk.records("send_later_most");
    let lot = desk.lot();
    assert_eq!(
        (recorded, prices(&lot), recovered_saleable_and_state(&lot)),
        (
            true,
            vec![Some(6_250_000)],
            (59_151, 120_250, LotState::Offered)
        )
    );
}

#[test]
fn on_the_offered_lot_send_later_of_the_last_120250_sats_records_at_price_4000000_and_closes_it_at_a_loss()
 {
    let mut desk = after("offered", &["send_later_most"]);
    let recorded = desk.records("send_later_rest");
    let lot = desk.lot();
    assert_eq!(
        (
            recorded,
            prices(&lot).pop().flatten(),
            recovered_saleable_and_state(&lot)
        ),
        (true, Some(4_000_000), (63_961, 0, LotState::ClosedAtLoss))
    );
}

#[test]
fn giving_the_reserve_address_of_the_lot_closed_at_a_loss_after_the_p1c_confirmation_returns_one_custody_reserve_payout_of_1096666_sats()
 {
    let mut desk = after("p1c_rest_confirmed", &["enter_acquisition_fee"]);
    let recorded = desk.records("give_reserve_address");
    let (reads, expected) = desk.reads("loss_reserve_given");
    assert_eq!(
        (recorded, reads, returned(&desk)),
        (
            true,
            expected,
            Some((RESERVE_ADDRESS.to_owned(), 1_096_666))
        )
    );
}

#[test]
fn acknowledging_that_custody_reserve_payout_with_1000_sats_leaves_p2_profit_sats_of_minus_31000_and_referral_commission_sats_of_0()
 {
    let desk = Desk::at("loss_acknowledged");
    let payout = |event: &LotEvent| matches!(event, LotEvent::CustodyReservePayout { .. });
    let sales = desk.bb.referral_commission_sats(LotId(1)).unwrap();
    let referral_commission_sats = sales.map(|sales| sales.into_values().sum::<Sats>().get());
    assert_eq!(
        (
            recorded_fee(&desk, payout),
            p2_profit_sats(&desk),
            referral_commission_sats,
            desk.lot().state()
        ),
        (Some(1_000), Some(-31_000), Some(0), LotState::ClosedAtLoss)
    );
}

#[test]
fn giving_the_reserve_address_of_the_lot_closed_at_a_loss_by_send_now_returns_a_custody_reserve_payout_of_its_30000_sats_acquisition_fee()
 {
    let mut desk = Desk::at("sent_out_with_fee");
    let recorded = desk.records("give_reserve_address");
    assert_eq!(
        (recorded, returned(&desk), desk.lot().state()),
        (
            true,
            Some((RESERVE_ADDRESS.to_owned(), 30_000)),
            LotState::ClosedAtLoss
        )
    );
}

#[test]
fn the_p1c_naming_10101_again_on_the_lot_closed_at_a_loss_opens_no_sale_and_the_lot_stays_closed_at_a_loss()
 {
    let mut desk = Desk::at("p1c_rest_confirmed");
    let spot = FiatPerBitcoin::per_bitcoin(8_000_000.into()).unwrap();
    let oracle = FixedSpot::new(Some(spot));
    let request = Request::Fiat(10_101.into());
    let cid = CID.parse().unwrap();
    let opened = desk.bb.open_sale(&cid, request, None, desk.now, &oracle);
    let no_sale = matches!(opened.unwrap(), Some(SaleOutcome::NoSale(_)));
    let lot = desk.lot();
    assert_eq!(
        (
            no_sale,
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get(),
            lot.state()
        ),
        (true, 69_252, 0, LotState::ClosedAtLoss)
    );
}
