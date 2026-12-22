//! Runs the menu cases of Code item `loss-close` with the Electrum plugin off.

#[expect(dead_code, reason = "these cases read no figures and play no P1")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::domain::lot::{CustodyReservePayout, LotEvent, LotState};
use bitcoin_buddy::domain::money::Sats;
use case_desk::Desk;

const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";

const ROW: &str = "6. Acquisition fee\n";

const THE_LIST: &str = "\
Choose the custody-reserve payout to open.

1. Lot 1 — 30,000 sats
0. Go back";

const RETURNED: &str = "\
Custody-reserve payout of 30,000 sats returned.
Lot 1 — custody-reserve payout of 30,000 sats
Custodial sats: 0
Send-later sats: 0
Acquisition fee: 30,000 sats
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back";

fn after(given: &str, acts: &[&str]) -> Desk {
    let mut desk = Desk::at(given);
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

fn shown(desk: &mut Desk, texts: &str) -> Option<String> {
    let replies = texts.split(' ').map(|text| desk.p2(text));
    replies.last().flatten()
}

/// The lot's state line, and whether its screen offers the acquisition fee.
fn the_lots_screen(desk: &mut Desk) -> (Option<String>, bool) {
    let screen = shown(desk, "menu 3 2").unwrap();
    (
        screen.lines().next().map(str::to_owned),
        screen.contains(ROW),
    )
}

fn acquisition_fee(desk: &Desk) -> Option<u128> {
    desk.lot().acquisition_fee().map(Sats::get)
}

/// The lot closed at a loss by send now, with its payout batch acknowledged.
fn sent_out_and_paid() -> Desk {
    after(
        "sent_out",
        &["sent_out_payout_batch", "acknowledge_sent_out_payout_batch"],
    )
}

fn enters_30000_on_the_lots_screen(desk: &mut Desk) {
    shown(desk, "menu 3 2 6 30000 1");
}

fn returned(desk: &Desk) -> Option<(String, u128)> {
    let lot = desk.lot();
    match lot.custody_reserve_payout() {
        Some(CustodyReservePayout::Made { address, .. }) => {
            Some((address.to_string(), lot.custody_reserve_payout_sats().get()))
        }
        _ => None,
    }
}

#[test]
fn opening_the_worked_lot_closed_at_a_loss_offers_acquisition_fee() {
    let mut desk = Desk::at("p1c_rest_confirmed");
    assert_eq!(
        the_lots_screen(&mut desk),
        (Some("Lot 1: closed at a loss".to_owned()), true)
    );
}

#[test]
fn on_the_worked_lot_closed_at_a_loss_30000_then_confirm_records_an_acquisition_fee_of_30000_sats()
{
    let mut desk = Desk::at("p1c_rest_confirmed");
    enters_30000_on_the_lots_screen(&mut desk);
    assert_eq!(acquisition_fee(&desk), Some(30_000));
}

#[test]
fn once_that_fee_is_recorded_opening_the_lot_again_does_not_offer_acquisition_fee() {
    let mut desk = Desk::at("p1c_rest_confirmed");
    enters_30000_on_the_lots_screen(&mut desk);
    assert_eq!(
        the_lots_screen(&mut desk),
        (Some("Lot 1: closed at a loss".to_owned()), false)
    );
}

#[test]
fn on_the_lot_closed_at_a_loss_by_send_now_30000_then_confirm_records_the_fee_and_returns_no_payout()
 {
    let mut desk = sent_out_and_paid();
    let before = desk.lot_events().len();
    enters_30000_on_the_lots_screen(&mut desk);
    let appended = desk.lot_events().split_off(before).into_iter();
    let fee = LotEvent::AcquisitionFee {
        sats: 30_000.into(),
    };
    assert_eq!(
        appended.map(|(.., event)| event).collect::<Vec<_>>(),
        vec![fee]
    );
}

#[test]
fn once_that_fee_is_recorded_custody_reserve_payouts_lists_the_lot() {
    let mut desk = sent_out_and_paid();
    enters_30000_on_the_lots_screen(&mut desk);
    assert_eq!(shown(&mut desk, "menu 2 2").as_deref(), Some(THE_LIST));
}

#[test]
fn the_reserve_address_confirm_on_that_lot_returns_30000_sats_to_that_address_and_the_lot_stays_closed_at_a_loss()
 {
    let mut desk = sent_out_and_paid();
    enters_30000_on_the_lots_screen(&mut desk);
    shown(&mut desk, "menu 2 2 1");
    desk.p2(RESERVE_ADDRESS);
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), returned(&desk), desk.lot().state()),
        (
            Some(RETURNED),
            Some((RESERVE_ADDRESS.to_owned(), 30_000)),
            LotState::ClosedAtLoss
        )
    );
}

#[test]
fn the_lot_closed_at_a_loss_by_send_now_with_an_acquisition_fee_of_30000_sats_is_on_custody_reserve_payouts()
 {
    let mut desk = Desk::at("sent_out_fee_entered");
    assert_eq!(shown(&mut desk, "menu 2 2").as_deref(), Some(THE_LIST));
}
