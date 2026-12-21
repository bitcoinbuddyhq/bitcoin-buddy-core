mod batches;
mod onboarded;
mod sends;
mod support;

use batches::{batch, batches};
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::sale::open_sales;
use bitcoin_buddy::domain::{File, Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const A_WEEK_LATER: Time = Time(168 * 60 * 60 * 1000);
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const NOTE: &str = "cash at the meetup";

const LOT_1_SCREEN: &str = "\
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const SATS_PROMPT: &str = "Enter the sats sold.\n0. Go back";
const FIAT_PROMPT: &str = "Enter the fiat received, like 10,000.\n0. Go back";
const NOTE_PROMPT: &str = "Enter the note.\n0. Go back";
const RECIPIENT_PROMPT: &str = "Enter the recipient's bitcoin address.\n0. Go back";

const NOTE_MENU: &str = "\
Add a note? You can skip it.
1. Enter
2. Skip
0. Go back";

const SEND_MENU: &str = "\
Send the sats now or later?
1. Send now (To a recipient address, in the next payout batch)
2. Send later (With the custody-reserve payout)
0. Go back";

const SEND_NOW_CONFIRM: &str = "\
Confirm this external sale on lot 1.
Sats: 50,000
Fiat: Rs. 4,000
Price: Rs. 80,00,000 per bitcoin
No note
Send now
Recipient: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq
1. Confirm
0. Go back";

const EXTERNAL_SALE_RECORDED: &str = "\
External sale recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,016,666 sats left, Rs. 76,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
7. Pay now
0. Go back";

const CURRENT_OF_THE_WORKED_LOT: &str = "Current: 1,066,666 sats left, Rs. 80,000 to recover";
const CURRENT_WITH_THE_OPEN_P1_SALE: &str = "Current: 506,666 sats left, Rs. 33,520 to recover";

const TO_THE_NOTE_MENU: [&str; 3] = ["1", "50000", "4000"];
const TO_THE_SEND_NOW_CONFIRM: [&str; 6] = ["1", "50000", "4000", "2", "1", RECIPIENT];
const TO_THE_SEND_LATER_CONFIRM: [&str; 5] = ["1", "100000", "8000", "2", "2"];

const CURRENT_OF_THE_COSTLIEST_LOT: &str =
    "Current: 184,467,440,738 sats left, Rs. 1,84,46,74,40,738 to recover";
const CURRENT_OF_LOT_2: &str = "Current: 266,666 sats left, Rs. 20,000 to recover";

const LOT_2_CONFIRM: &str = "\
Confirm this external sale on lot 2.
Sats: 10,000
Fiat: Rs. 800
Price: Rs. 80,00,000 per bitcoin
No note
Send later
1. Confirm
0. Go back";

const EXTERNAL_SALE_RECORDED_ON_LOT_2: &str = "\
External sale recorded.
Lot 2: open
Lot Opening: 266,666 sats, Rs. 20,000 purchased
Current: 256,666 sats left, Rs. 19,200 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const TO_LOT_2S_CONFIRM: [&str; 5] = ["1", "10000", "800", "2", "2"];

const LOT_SALES: &str = "\
Sales on lot 1:
Wren — Rs. 46,480, 560,000 sats, open
External sale — Rs. 4,000, 50,000 sats, send now
0. Go back";

const P2_MAIN_MENU_WITH_AN_OPEN_SALE: &str = "\
1. Open sales (1)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered_lot() -> Recorded {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&file).unwrap()),
        ..worked_lot()
    }
}

/// The worked self-custody P1 of sale.md.
fn wren() -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn send_now(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        note: None,
    }
}

fn send_later(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        send: Sending::Later,
        ..send_now(sats, fiat)
    }
}

fn each_way(sats: u64, fiat: u64) -> [ExternalSale; 2] {
    [send_now(sats, fiat), send_later(sats, fiat)]
}

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn the_worked_lot(bb: &mut Bb) {
    bb.record_lot(worked_lot(), Time(0)).unwrap();
}

fn the_offered_lot(bb: &mut Bb) {
    bb.record_lot(offered_lot(), Time(0)).unwrap();
}

/// Wren names 46,480 at spot 8,000,000 per bitcoin, which reserves 46,480 and takes 560,000 sats.
fn the_open_p1_sale(bb: &mut Bb) {
    bb.add_p1(wren()).unwrap().unwrap();
    answer_sends(bb);
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let destination = Some(DESTINATION.parse().unwrap());
    let request = Request::Fiat(46_480.into());
    bb.open_sale(
        &WREN.parse().unwrap(),
        request,
        destination,
        Time(0),
        &oracle,
    )
    .unwrap();
}

/// Wren accepts the offer of 46,480 for 560,000 sats.
fn the_offered_lot_after_the_p1_accepts(bb: &mut Bb) {
    add_onboarded(bb, wren());
    the_offered_lot(bb);
    answer_sends(bb);
    let destination = Some(DESTINATION.parse().unwrap());
    bb.accept_offer(&WREN.parse().unwrap(), None, destination, Time(0))
        .unwrap();
}

fn the_worked_lot_with_the_open_p1_sale(bb: &mut Bb) {
    the_worked_lot(bb);
    the_open_p1_sale(bb);
}

/// 184,467,440,738 net sats at 100,000,000 per bitcoin, so 1 sat can take a price above any Fiat.
fn the_costliest_lot(bb: &mut Bb) {
    bb.record_lot(
        Recorded {
            net_sats: 184_467_440_738.into(),
            acquisition_price: per_bitcoin(100_000_000),
            purchase_cost: 184_467_440_738.into(),
            base_price: per_bitcoin(100_000_000),
            ..worked_lot()
        },
        Time(0),
    )
    .unwrap();
}

/// The worked lot, then the second lot of menu.md's Inventory and Record a lot, and P2 on lot 2's
/// screen.
fn on_lot_2s_screen(folder: &Folder) -> Bb {
    let mut bb = open(folder);
    the_worked_lot(&mut bb);
    bb.record_lot(
        Recorded {
            net_sats: 266_666.into(),
            purchase_cost: 20_000.into(),
            ..worked_lot()
        },
        Time(0),
    )
    .unwrap();
    send_all(&mut bb, &["menu", "3", "2", "2"]);
    bb
}

/// Each lot's external sales, in the order the lots were recorded.
fn external_sales_by_lot(bb: &Bb) -> Vec<Vec<ExternalSale>> {
    let sales = |lot: &Lot| lot.external_sales().map(|(_, sale)| sale.clone()).collect();
    bb.lots()
        .unwrap()
        .iter()
        .map(|(_, lot)| sales(lot))
        .collect()
}

/// Records `sale` on lot 1 with the command, standing alone after `given`. Whether it recorded,
/// and lot 1 after it.
fn record(given: fn(&mut Bb), sale: ExternalSale) -> (bool, Lot) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    given(&mut bb);
    let recorded = bb
        .record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .is_some();
    (recorded, bb.lots().unwrap().swap_remove(0).1)
}

/// Each external sale's price, in whole fiat per bitcoin.
fn prices(lot: &Lot) -> Vec<Option<u64>> {
    let price = |sale: &ExternalSale| sale.price().and_then(FiatPerBitcoin::whole_per_bitcoin);
    let sales = lot.external_sales();
    sales.map(|(_, sale)| price(sale).map(Fiat::get)).collect()
}

fn external_sales(bb: &Bb) -> Vec<ExternalSale> {
    let lots = bb.lots().unwrap();
    let sales = lots.iter().flat_map(|(_, lot)| lot.external_sales());
    sales.map(|(_, sale)| sale.clone()).collect()
}

/// Recovered fiat and reserved fiat of lot 1.
fn recovered_and_reserved(bb: &Bb) -> (u64, u64) {
    let (_, lot) = &bb.lots().unwrap()[0];
    (lot.recovered_fiat().get(), lot.reserved_fiat().get())
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(bb).pop()
}

fn send_all(bb: &mut Bb, texts: &[&str]) -> Option<String> {
    let replies = texts.iter().map(|text| send(bb, text));
    replies.last().flatten()
}

fn walk(bb: &mut Bb, steps: &[(&str, &str)]) {
    for (nth, (text, reply)) in steps.iter().enumerate() {
        let got = send(bb, text);
        assert_eq!(got.as_deref(), Some(*reply), "step {nth}, `{text}`");
    }
}

fn on_the_worked_lots_screen(folder: &Folder) -> Bb {
    let mut bb = open(folder);
    the_worked_lot(&mut bb);
    send_all(&mut bb, &["menu", "3", "2"]);
    bb
}

/// P2 after `texts` from the worked lot's screen.
fn at(texts: &[&str]) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = on_the_worked_lots_screen(&folder);
    send_all(&mut bb, texts);
    (folder, bb)
}

fn line_starting<'r>(reply: Option<&'r str>, start: &str) -> Option<&'r str> {
    reply?.lines().find(|line| line.starts_with(start))
}

fn not_accepted(prompt: &str) -> String {
    format!("That was not accepted.\n{prompt}")
}

fn does_not_fit(current: &str) -> String {
    format!("The fiat or the sats do not fit.\n{current}\n{FIAT_PROMPT}")
}

fn send_later_confirm() -> String {
    let send_now = format!("Send now\nRecipient: {RECIPIENT}");
    SEND_NOW_CONFIRM
        .replace("Sats: 50,000", "Sats: 100,000")
        .replace("Fiat: Rs. 4,000", "Fiat: Rs. 8,000")
        .replace(&send_now, "Send later")
}

/// That P1 sale, then a send-now external sale of 50,000 sats for 4,000 fiat.
fn the_open_p1_sale_then_a_send_now_external_sale(bb: &mut Bb) {
    the_worked_lot_with_the_open_p1_sale(bb);
    let sale = send_now(50_000, 4_000);
    bb.record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .unwrap();
}

/// P2 on the worked lot's screen after `given`, and that screen.
fn on_the_lots_screen_after(given: fn(&mut Bb)) -> (Folder, Bb, String) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    given(&mut bb);
    let screen = send_all(&mut bb, &["menu", "3", "2"]).unwrap();
    (folder, bb, screen)
}

fn on_lot_sales_after(given: fn(&mut Bb)) -> (Folder, Bb) {
    let (folder, mut bb, _) = on_the_lots_screen_after(given);
    send(&mut bb, "2");
    (folder, bb)
}

#[test]
fn send_now_of_50000_sats_for_4000_fiat_records_at_price_8000000_recovering_4000_and_the_lot_stays_open()
 {
    let (recorded, lot) = record(the_worked_lot, send_now(50_000, 4_000));
    assert_eq!(
        (
            recorded,
            prices(&lot),
            lot.recovered_fiat().get(),
            lot.state()
        ),
        (true, vec![Some(8_000_000)], 4_000, LotState::Open)
    );
}

#[test]
fn send_later_of_100000_sats_for_8000_fiat_records_at_price_8000000_recovering_8000_and_the_lot_stays_open()
 {
    let (recorded, lot) = record(the_worked_lot, send_later(100_000, 8_000));
    assert_eq!(
        (
            recorded,
            prices(&lot),
            lot.recovered_fiat().get(),
            lot.state()
        ),
        (true, vec![Some(8_000_000)], 8_000, LotState::Open)
    );
}

#[test]
fn send_later_of_100000_sats_for_7000_fiat_records_at_price_7000000_below_the_base_price_recovering_7000()
 {
    let (recorded, lot) = record(the_worked_lot, send_later(100_000, 7_000));
    assert_eq!(
        (recorded, prices(&lot), lot.recovered_fiat().get()),
        (true, vec![Some(7_000_000)], 7_000)
    );
}

#[test]
fn the_next_payout_batch_includes_the_50000_sats_of_a_send_now_external_sale_to_its_recipient() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    the_worked_lot(&mut bb);
    bb.record_external_sale(LotId(1), send_now(50_000, 4_000), Time(0))
        .unwrap()
        .unwrap();
    bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(batches(&bb), [batch(LotId(1), &[(RECIPIENT, 50_000)])]);
}

#[test]
fn a_send_later_external_sale_of_100000_sats_is_in_no_payout_batch() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    the_worked_lot(&mut bb);
    bb.record_external_sale(LotId(1), send_later(100_000, 8_000), Time(0))
        .unwrap()
        .unwrap();
    bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(batches(&bb), []);
}

#[test]
fn the_lots_custody_reserve_payout_is_the_100000_sats_sent_later_and_none_of_the_50000_sent_now() {
    let payouts = [send_later(100_000, 8_000), send_now(50_000, 4_000)].map(|sale| {
        let (_, lot) = record(the_worked_lot, sale);
        lot.custody_reserve_payout_sats().get()
    });
    assert_eq!(payouts, [100_000, 0]);
}

#[test]
fn send_now_of_545_sats_for_40_fiat_does_not_record_and_recovered_fiat_stays_0() {
    let (recorded, lot) = record(the_worked_lot, send_now(545, 40));
    assert_eq!((recorded, lot.recovered_fiat().get()), (false, 0));
}

#[test]
fn send_now_of_546_sats_for_40_fiat_records_recovering_40() {
    let (recorded, lot) = record(the_worked_lot, send_now(546, 40));
    assert_eq!((recorded, lot.recovered_fiat().get()), (true, 40));
}

#[test]
fn send_later_of_545_sats_for_40_fiat_records_recovering_40() {
    let (recorded, lot) = record(the_worked_lot, send_later(545, 40));
    assert_eq!((recorded, lot.recovered_fiat().get()), (true, 40));
}

#[test]
fn neither_send_now_nor_send_later_records_80001_fiat() {
    let recordings = each_way(50_000, 80_001).map(|sale| {
        let (recorded, lot) = record(the_worked_lot, sale);
        (recorded, prices(&lot))
    });
    assert_eq!(recordings, [(false, vec![]), (false, vec![])]);
}

#[test]
fn neither_send_now_nor_send_later_records_1066667_sats() {
    let recordings = each_way(1_066_667, 4_000).map(|sale| {
        let (recorded, lot) = record(the_worked_lot, sale);
        (recorded, prices(&lot))
    });
    assert_eq!(recordings, [(false, vec![]), (false, vec![])]);
}

#[test]
fn neither_send_now_nor_send_later_records_0_sats_for_4000_fiat() {
    let recordings = each_way(0, 4_000).map(|sale| {
        let (recorded, lot) = record(the_worked_lot, sale);
        (recorded, prices(&lot))
    });
    assert_eq!(recordings, [(false, vec![]), (false, vec![])]);
}

#[test]
fn with_the_open_p1_sale_reserving_46480_neither_way_records_50000_sats_for_50000_fiat_and_recovered_and_reserved_fiat_stay_0_and_46480()
 {
    let recordings = each_way(50_000, 50_000).map(|sale| {
        let (recorded, lot) = record(the_worked_lot_with_the_open_p1_sale, sale);
        let fiat = (lot.recovered_fiat().get(), lot.reserved_fiat().get());
        (recorded, prices(&lot), fiat)
    });
    let refused = (false, vec![], (0, 46_480));
    assert_eq!(recordings, [refused.clone(), refused]);
}

#[test]
fn with_that_open_p1_sale_each_way_records_419000_sats_for_33520_fiat_at_price_8000000_recovering_33520_and_reserved_fiat_stays_46480()
 {
    let recordings = each_way(419_000, 33_520).map(|sale| {
        let (recorded, lot) = record(the_worked_lot_with_the_open_p1_sale, sale);
        let fiat = (lot.recovered_fiat().get(), lot.reserved_fiat().get());
        (recorded, prices(&lot), fiat)
    });
    let recorded = (true, vec![Some(8_000_000)], (33_520, 46_480));
    assert_eq!(recordings, [recorded.clone(), recorded]);
}

#[test]
fn on_the_offered_lot_before_any_acceptance_each_way_records_50000_sats_for_4000_fiat_recovering_4000_and_the_lot_stays_offered()
 {
    let recordings = each_way(50_000, 4_000).map(|sale| {
        let (recorded, lot) = record(the_offered_lot, sale);
        (recorded, lot.recovered_fiat().get(), lot.state())
    });
    let recorded = (true, 4_000, LotState::Offered);
    assert_eq!(recordings, [recorded, recorded]);
}

#[test]
fn on_a_fresh_offered_lot_each_way_records_1000000_sats_for_80000_fiat_at_price_8000000_recovering_80000()
 {
    let recordings = each_way(1_000_000, 80_000).map(|sale| {
        let (recorded, lot) = record(the_offered_lot, sale);
        (recorded, prices(&lot), lot.recovered_fiat().get())
    });
    let recorded = (true, vec![Some(8_000_000)], 80_000);
    assert_eq!(recordings, [recorded.clone(), recorded]);
}

#[test]
fn on_a_fresh_offered_lot_each_way_1000000_sats_for_80000_fiat_makes_the_lot_settlement_pending_and_not_locked()
 {
    let recordings = each_way(1_000_000, 80_000).map(|sale| {
        let (recorded, lot) = record(the_offered_lot, sale);
        (recorded, lot.state())
    });
    assert_eq!(recordings, [(true, LotState::SettlementPending); 2]);
}

#[test]
fn on_the_offered_lot_after_the_p1_accepts_neither_way_records_50000_sats_for_50000_fiat_and_reserved_fiat_stays_46480()
 {
    let recordings = each_way(50_000, 50_000).map(|sale| {
        let (recorded, lot) = record(the_offered_lot_after_the_p1_accepts, sale);
        let (recovered, reserved) = (lot.recovered_fiat(), lot.reserved_fiat());
        (recorded, recovered.get(), reserved.get(), lot.state())
    });
    assert_eq!(recordings, [(false, 0, 46_480, LotState::Offered); 2]);
}

#[test]
fn on_the_offered_lot_after_the_p1_accepts_each_way_records_419000_sats_for_33520_fiat_at_price_8000000_and_the_lot_is_closing()
 {
    let recordings = each_way(419_000, 33_520).map(|sale| {
        let (recorded, lot) = record(the_offered_lot_after_the_p1_accepts, sale);
        (
            recorded,
            prices(&lot),
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get(),
            lot.state(),
        )
    });
    let recorded = (
        true,
        vec![Some(8_000_000)],
        33_520,
        46_480,
        LotState::Closing,
    );
    assert_eq!(recordings, [recorded.clone(), recorded]);
}

#[test]
fn an_external_sale_keeps_its_note_or_no_note_after_bb_stops_and_starts_again() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    the_worked_lot(&mut bb);
    let noted = ExternalSale {
        note: Some(NOTE.to_owned()),
        ..send_later(100_000, 8_000)
    };
    bb.record_external_sale(LotId(1), noted.clone(), Time(0))
        .unwrap();
    bb.record_external_sale(LotId(1), send_now(50_000, 4_000), Time(0))
        .unwrap();
    drop(bb);
    let bb = open(&folder);
    assert_eq!(external_sales(&bb), [noted, send_now(50_000, 4_000)]);
}

#[test]
fn external_sale_on_the_lots_screen_shows_its_screens_in_order_up_to_the_send_now_confirm() {
    let folder = Folder::fresh();
    let mut bb = on_the_worked_lots_screen(&folder);
    walk(
        &mut bb,
        &[
            ("1", SATS_PROMPT),
            ("50000", FIAT_PROMPT),
            ("4000", NOTE_MENU),
            ("2", SEND_MENU),
            ("1", RECIPIENT_PROMPT),
            (RECIPIENT, SEND_NOW_CONFIRM),
        ],
    );
}

#[test]
fn confirm_records_send_now_of_50000_sats_for_4000_fiat_with_no_note_to_that_recipient() {
    let (_folder, mut bb) = at(&TO_THE_SEND_NOW_CONFIRM);
    send(&mut bb, "1");
    assert_eq!(external_sales(&bb), [send_now(50_000, 4_000)]);
}

#[test]
fn confirm_replies_external_sale_recorded_above_the_lots_screen_with_1016666_sats_left_and_rs_76000_to_recover()
 {
    let (_folder, mut bb) = at(&TO_THE_SEND_NOW_CONFIRM);
    assert_eq!(send(&mut bb, "1").as_deref(), Some(EXTERNAL_SALE_RECORDED));
}

#[test]
fn send_later_shows_that_confirm_with_send_later_in_place_of_the_two_send_now_lines() {
    let (_folder, mut bb) = at(&TO_THE_SEND_LATER_CONFIRM[..4]);
    assert_eq!(send(&mut bb, "2"), Some(send_later_confirm()));
}

#[test]
fn confirm_records_send_later_of_100000_sats_for_8000_fiat_with_no_note() {
    let (_folder, mut bb) = at(&TO_THE_SEND_LATER_CONFIRM);
    send(&mut bb, "1");
    assert_eq!(external_sales(&bb), [send_later(100_000, 8_000)]);
}

#[test]
fn zero_on_the_send_later_confirm_returns_to_the_send_menu() {
    let (_folder, mut bb) = at(&TO_THE_SEND_LATER_CONFIRM);
    assert_eq!(send(&mut bb, "0").as_deref(), Some(SEND_MENU));
}

#[test]
fn the_confirm_of_100000_sats_for_7000_fiat_shows_price_rs_70_00_000_below_the_base_price_and_confirm_records_it()
 {
    let (_folder, mut bb) = at(&["1", "100000", "7000", "2"]);
    let confirm = send(&mut bb, "2");
    send(&mut bb, "1");
    assert_eq!(
        (
            line_starting(confirm.as_deref(), "Price"),
            external_sales(&bb)
        ),
        (
            Some("Price: Rs. 70,00,000 per bitcoin"),
            vec![send_later(100_000, 7_000)]
        )
    );
}

#[test]
fn the_confirm_of_7_sats_for_2_fiat_shows_the_price_as_the_nearest_whole_fiat_with_a_half_rounded_up()
 {
    let (_folder, mut bb) = at(&["1", "7", "2", "2"]);
    let confirm = send(&mut bb, "2");
    assert_eq!(
        line_starting(confirm.as_deref(), "Price"),
        Some("Price: Rs. 2,85,71,429 per bitcoin")
    );
}

#[test]
fn enter_on_the_note_menu_prompts_for_the_note_and_zero_returns_to_the_note_menu() {
    let (_folder, mut bb) = at(&TO_THE_NOTE_MENU);
    walk(&mut bb, &[("1", NOTE_PROMPT), ("0", NOTE_MENU)]);
}

#[test]
fn an_entered_note_shows_the_send_menu_and_is_on_the_confirm_in_place_of_no_note() {
    let (_folder, mut bb) = at(&TO_THE_NOTE_MENU);
    let confirm = SEND_NOW_CONFIRM.replace("No note", "Note: cash at the meetup");
    walk(
        &mut bb,
        &[
            ("1", NOTE_PROMPT),
            (NOTE, SEND_MENU),
            ("1", RECIPIENT_PROMPT),
            (RECIPIENT, &confirm),
        ],
    );
}

#[test]
fn confirm_records_that_note() {
    let (_folder, mut bb) = at(&["1", "50000", "4000", "1", NOTE, "1", RECIPIENT]);
    send(&mut bb, "1");
    let noted = ExternalSale {
        note: Some(NOTE.to_owned()),
        ..send_now(50_000, 4_000)
    };
    assert_eq!(external_sales(&bb), [noted]);
}

#[test]
fn sats_and_fiat_in_digits_with_commas_show_the_send_now_confirm() {
    let (_folder, mut bb) = at(&["1", "50,000", "4,000", "2", "1"]);
    assert_eq!(send(&mut bb, RECIPIENT).as_deref(), Some(SEND_NOW_CONFIRM));
}

#[test]
fn the_sats_prompt_repeats_on_a_sign_a_period_text_and_00_with_that_was_not_accepted_above_it() {
    let (_folder, mut bb) = at(&["1"]);
    let replies = ["-1", "+5", "abc", "1.5", "00"].map(|text| send(&mut bb, text));
    let prompt = not_accepted(SATS_PROMPT);
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(&*prompt); 5]
    );
}

#[test]
fn the_fiat_prompt_repeats_on_a_sign_a_period_text_and_00_with_that_was_not_accepted_above_it() {
    let (_folder, mut bb) = at(&["1", "50000"]);
    let replies = ["-1", "+5", "abc", "1.5", "00"].map(|text| send(&mut bb, text));
    let prompt = not_accepted(FIAT_PROMPT);
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(&*prompt); 5]
    );
}

#[test]
fn the_note_prompt_repeats_on_three_spaces_with_that_was_not_accepted_above_it() {
    let (_folder, mut bb) = at(&["1", "50000", "4000", "1"]);
    assert_eq!(send(&mut bb, "   "), Some(not_accepted(NOTE_PROMPT)));
}

#[test]
fn the_recipient_prompt_repeats_on_hello_and_three_spaces_so_send_now_with_no_recipient_does_not_record()
 {
    let (_folder, mut bb) = at(&["1", "50000", "4000", "2", "1"]);
    let replies = ["hello", "   "].map(|text| send(&mut bb, text));
    let prompt = not_accepted(RECIPIENT_PROMPT);
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            external_sales(&bb)
        ),
        ([Some(&*prompt); 2], vec![])
    );
}

#[test]
fn send_now_after_545_sats_repeats_the_send_menu_with_546_sats_or_more_above_it() {
    let (_folder, mut bb) = at(&["1", "545", "40", "2"]);
    assert_eq!(
        send(&mut bb, "1"),
        Some(format!("Send now takes 546 sats or more.\n{SEND_MENU}"))
    );
}

#[test]
fn send_later_after_that_refusal_shows_the_confirm_of_545_sats_with_send_later() {
    let (_folder, mut bb) = at(&["1", "545", "40", "2", "1"]);
    let confirm = send(&mut bb, "2");
    let confirm = confirm.as_deref();
    assert_eq!(
        (
            line_starting(confirm, "Sats"),
            line_starting(confirm, "Send")
        ),
        (Some("Sats: 545"), Some("Send later"))
    );
}

#[test]
fn send_now_after_546_sats_prompts_for_the_recipient() {
    let (_folder, mut bb) = at(&["1", "546", "40", "2"]);
    assert_eq!(send(&mut bb, "1").as_deref(), Some(RECIPIENT_PROMPT));
}

#[test]
fn after_50000_sats_80001_fiat_repeats_the_fiat_prompt_with_does_not_fit_and_the_lots_current_line()
{
    let (_folder, mut bb) = at(&["1", "50000"]);
    assert_eq!(
        send(&mut bb, "80001"),
        Some(does_not_fit(CURRENT_OF_THE_WORKED_LOT))
    );
}

#[test]
fn after_1066667_sats_4000_fiat_repeats_the_fiat_prompt_with_does_not_fit_and_the_lots_current_line()
 {
    let (_folder, mut bb) = at(&["1", "1066667"]);
    assert_eq!(
        send(&mut bb, "4000"),
        Some(does_not_fit(CURRENT_OF_THE_WORKED_LOT))
    );
}

#[test]
fn with_the_open_p1_sale_50000_fiat_after_50000_sats_does_not_fit_and_records_nothing() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    the_worked_lot_with_the_open_p1_sale(&mut bb);
    send_all(&mut bb, &["menu", "3", "2", "1", "50000"]);
    let reply = send(&mut bb, "50000");
    assert_eq!(
        (reply, external_sales(&bb), recovered_and_reserved(&bb)),
        (
            Some(does_not_fit(CURRENT_WITH_THE_OPEN_P1_SALE)),
            vec![],
            (0, 46_480)
        )
    );
}

#[test]
fn when_the_p1_sale_opens_at_the_send_now_confirm_for_40000_fiat_confirm_records_nothing_and_shows_does_not_fit_above_the_fiat_prompt()
 {
    let (_folder, mut bb) = at(&["1", "50000", "40000", "2", "1", RECIPIENT]);
    the_open_p1_sale(&mut bb);
    let reply = send(&mut bb, "1");
    assert_eq!(
        (reply, external_sales(&bb), recovered_and_reserved(&bb)),
        (
            Some(does_not_fit(CURRENT_WITH_THE_OPEN_P1_SALE)),
            vec![],
            (0, 46_480)
        )
    );
}

#[test]
fn nine_repeats_the_note_menu_the_send_menu_and_the_confirm() {
    let (_folder, mut bb) = at(&TO_THE_NOTE_MENU);
    walk(
        &mut bb,
        &[
            ("9", NOTE_MENU),
            ("2", SEND_MENU),
            ("9", SEND_MENU),
            ("1", RECIPIENT_PROMPT),
            (RECIPIENT, SEND_NOW_CONFIRM),
            ("9", SEND_NOW_CONFIRM),
        ],
    );
}

#[test]
fn zero_goes_back_one_screen_from_the_send_now_confirm_to_the_lots_screen() {
    let (_folder, mut bb) = at(&TO_THE_SEND_NOW_CONFIRM);
    walk(
        &mut bb,
        &[
            ("0", RECIPIENT_PROMPT),
            ("0", SEND_MENU),
            ("0", NOTE_MENU),
            ("0", FIAT_PROMPT),
            ("0", SATS_PROMPT),
            ("0", LOT_1_SCREEN),
        ],
    );
}

/// Each reply to `texts` from the worked lot's screen, BB stopping and starting again before each
/// one when `restart`, then the external sales recorded.
fn replies(texts: &[&str], restart: bool) -> (Vec<Option<String>>, Vec<ExternalSale>) {
    let folder = Folder::fresh();
    let mut bb = on_the_worked_lots_screen(&folder);
    let mut replies = vec![];
    for text in texts {
        if restart {
            drop(bb);
            bb = open(&folder);
        }
        replies.push(send(&mut bb, text));
    }
    (replies, external_sales(&bb))
}

#[test]
fn a_restart_before_every_message_of_external_sale_changes_no_reply_and_each_confirm_records_one_external_sale()
 {
    let with_the_note = ["1", "50000", "4000", "1", NOTE, "1", RECIPIENT, "1"];
    let with_the_note_skipped = ["1", "100000", "8000", "2", "2", "1"];
    let noted = ExternalSale {
        note: Some(NOTE.to_owned()),
        ..send_now(50_000, 4_000)
    };
    assert_eq!(
        [
            replies(&with_the_note, true),
            replies(&with_the_note_skipped, true)
        ],
        [
            (replies(&with_the_note, false).0, vec![noted]),
            (
                replies(&with_the_note_skipped, false).0,
                vec![send_later(100_000, 8_000)]
            ),
        ]
    );
}

#[test]
fn on_the_costliest_lot_neither_way_records_1_sat_for_184467440738_fiat() {
    let recordings = each_way(1, 184_467_440_738).map(|sale| {
        let (recorded, lot) = record(the_costliest_lot, sale);
        (recorded, lot.external_sales().count())
    });
    assert_eq!(recordings, [(false, 0), (false, 0)]);
}

#[test]
fn on_the_costliest_lot_184467440738_fiat_after_1_sat_does_not_fit_and_records_nothing() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    the_costliest_lot(&mut bb);
    send_all(&mut bb, &["menu", "3", "2", "1", "1"]);
    let reply = send(&mut bb, "184467440738");
    assert_eq!(
        (reply, external_sales(&bb)),
        (Some(does_not_fit(CURRENT_OF_THE_COSTLIEST_LOT)), vec![])
    );
}

#[test]
fn on_lot_2_30000_fiat_after_10000_sats_does_not_fit_with_lot_2s_current_line() {
    let folder = Folder::fresh();
    let mut bb = on_lot_2s_screen(&folder);
    send_all(&mut bb, &["1", "10000"]);
    assert_eq!(send(&mut bb, "30000"), Some(does_not_fit(CURRENT_OF_LOT_2)));
}

#[test]
fn on_lot_2_800_fiat_skip_and_send_later_show_the_confirm_on_lot_2() {
    let folder = Folder::fresh();
    let mut bb = on_lot_2s_screen(&folder);
    let reply = send_all(&mut bb, &TO_LOT_2S_CONFIRM);
    assert_eq!(reply.as_deref(), Some(LOT_2_CONFIRM));
}

#[test]
fn after_a_restart_confirm_on_lot_2_records_on_lot_2_above_lot_2s_screen_and_lot_1_has_none() {
    let folder = Folder::fresh();
    let mut bb = on_lot_2s_screen(&folder);
    send_all(&mut bb, &TO_LOT_2S_CONFIRM);
    drop(bb);
    let mut bb = open(&folder);
    let reply = send(&mut bb, "1");
    assert_eq!(
        (reply.as_deref(), external_sales_by_lot(&bb)),
        (
            Some(EXTERNAL_SALE_RECORDED_ON_LOT_2),
            vec![vec![], vec![send_later(10_000, 800)]]
        )
    );
}

#[test]
fn lot_sales_lists_wren_s_open_sale_then_the_send_now_external_sale() {
    let (_folder, mut bb, _) =
        on_the_lots_screen_after(the_open_p1_sale_then_a_send_now_external_sale);
    assert_eq!(send(&mut bb, "2").as_deref(), Some(LOT_SALES));
}

#[test]
fn a_digit_or_text_not_on_lot_sales_repeats_it() {
    let (_folder, mut bb) = on_lot_sales_after(the_open_p1_sale_then_a_send_now_external_sale);
    let replies = ["1", "9", "hello"].map(|text| send(&mut bb, text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(LOT_SALES); 3]
    );
}

#[test]
fn zero_on_lot_sales_shows_that_lots_screen() {
    let (_folder, mut bb, screen) =
        on_the_lots_screen_after(the_open_p1_sale_then_a_send_now_external_sale);
    send(&mut bb, "2");
    assert_eq!(send(&mut bb, "0"), Some(screen));
}

#[test]
fn menu_on_lot_sales_shows_the_p2_main_menu() {
    let (_folder, mut bb) = on_lot_sales_after(the_open_p1_sale_then_a_send_now_external_sale);
    assert_eq!(
        send(&mut bb, "Menu").as_deref(),
        Some(P2_MAIN_MENU_WITH_AN_OPEN_SALE)
    );
}

#[test]
fn an_external_sale_recorded_before_the_p1_sale_opens_is_listed_above_wren_s_sale() {
    let (_folder, mut bb, _) = on_the_lots_screen_after(|bb| {
        the_worked_lot(bb);
        let sale = send_now(50_000, 4_000);
        bb.record_external_sale(LotId(1), sale, Time(0))
            .unwrap()
            .unwrap();
        the_open_p1_sale(bb);
    });
    let external_sale_first = "\
Sales on lot 1:
External sale — Rs. 4,000, 50,000 sats, send now
Wren — Rs. 46,480, 560,000 sats, open
0. Go back";
    assert_eq!(send(&mut bb, "2").as_deref(), Some(external_sale_first));
}

#[test]
fn after_wren_s_i_ve_paid_wren_s_row_ends_in_i_ve_paid() {
    let (_folder, mut bb, _) = on_the_lots_screen_after(|bb| {
        the_open_p1_sale_then_a_send_now_external_sale(bb);
        bb.mark_paid(&WREN.parse().unwrap(), Time(0))
            .unwrap()
            .unwrap();
        answer_sends(bb);
    });
    let marked_paid = LOT_SALES.replace("560,000 sats, open", "560,000 sats, I've paid");
    assert_eq!(send(&mut bb, "2"), Some(marked_paid));
}

#[test]
fn after_p2_confirms_its_fiat_wren_s_row_ends_in_completed() {
    let (_folder, mut bb, _) = on_the_lots_screen_after(|bb| {
        the_open_p1_sale_then_a_send_now_external_sale(bb);
        let sale = open_sales(&bb.lots().unwrap()).next().unwrap().sale;
        bb.confirm_fiat(sale, Time(0)).unwrap();
        answer_sends(bb);
    });
    let completed = LOT_SALES.replace("560,000 sats, open", "560,000 sats, completed");
    assert_eq!(send(&mut bb, "2"), Some(completed));
}

#[test]
fn a_send_later_external_sale_has_the_row_send_later() {
    let (_folder, mut bb, _) = on_the_lots_screen_after(|bb| {
        the_worked_lot_with_the_open_p1_sale(bb);
        let sale = send_later(100_000, 8_000);
        bb.record_external_sale(LotId(1), sale, Time(0))
            .unwrap()
            .unwrap();
    });
    let send_later = LOT_SALES.replace(
        "External sale — Rs. 4,000, 50,000 sats, send now",
        "External sale — Rs. 8,000, 100,000 sats, send later",
    );
    assert_eq!(send(&mut bb, "2"), Some(send_later));
}

#[test]
fn p2_on_lot_sales_stays_on_it_after_a_restart() {
    let (folder, bb) = on_lot_sales_after(the_open_p1_sale_then_a_send_now_external_sale);
    drop(bb);
    let mut bb = open(&folder);
    assert_eq!(send(&mut bb, "9").as_deref(), Some(LOT_SALES));
}
