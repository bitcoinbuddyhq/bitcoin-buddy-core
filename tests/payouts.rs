mod batches;
#[expect(dead_code, reason = "these cases read no figures and play no P1")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use batches::{Batch, batch, batches};
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FixtureDaemon;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    ExternalSale, LotEvent, LotId, LotState, Offering, Recorded, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, Sender};
use bitcoin_buddy::ports::ElectrumRpc;
use case_desk::{Desk, P2};
use sends::answer_sends;
use support::Folder;

const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const A_WEEK_LATER: Time = Time(168 * 60 * 60 * 1000);

const P2_MAIN: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const PAYOUTS: &str = "\
1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back";

const CLOSING_LOT: &str = "\
Lot 1: closing
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 186,666 sats left, Rs. 0 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
6. Acquisition fee
7. Pay now
0. Go back";

const PAY_NOW_ROW: &str = "7. Pay now\n";

const PAYOUT_BATCHES: &str = "\
Choose the payout batch to open.
1. Lot 1 — 560,000 sats
0. Go back";

const WREN_S_BATCH: &str = "\
Lot 1 — payout batch of 560,000 sats
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh — 560,000 sats
1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back";

const TWO_PAYOUT_BATCHES: &str = "\
Choose the payout batch to open.
1. Lot 1 — 50,000 sats
2. Lot 1 — 60,000 sats
0. Go back";

const BATCH_OF_BOTH_EXTERNAL_SALES: &str = "\
Lot 1 — payout batch of 110,000 sats
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 50,000 sats
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 60,000 sats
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

const PAYOUT_BATCHES_OF_TWO_LOTS: &str = "\
Choose the payout batch to open.
1. Lot 1 — 560,000 sats
2. Lot 2 — 50,000 sats
0. Go back";

const LOT_2_S_BATCH: &str = "\
Lot 2 — payout batch of 50,000 sats
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 50,000 sats
1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back";

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn the_worked_lot() -> Recorded {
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

fn records_an_external_sale(bb: &mut Bb, lot: u32, sats: u64, fiat: u64, send: Sending) {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send,
        note: None,
    };
    bb.record_external_sale(LotId(lot), sale, Time(0))
        .unwrap()
        .unwrap();
}

fn to_the_recipient() -> Sending {
    Sending::Now {
        recipient: RECIPIENT.parse().unwrap(),
    }
}

fn send(bb: &mut Bb<impl ElectrumRpc>, text: &str) -> String {
    send_at(bb, text, Time(0))
}

fn send_at(bb: &mut Bb<impl ElectrumRpc>, text: &str, now: Time) -> String {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, now, &NoSpot).unwrap();
    answer_sends(bb).pop().unwrap()
}

fn send_each(bb: &mut Bb<impl ElectrumRpc>, texts: &str) -> String {
    texts.split(' ').map(|text| send(bb, text)).last().unwrap()
}

/// Lot 1 closing, with Wren's sale and Cid's open, then each of `acts`.
fn closing_after(acts: &[&str]) -> Desk {
    let mut desk = Desk::at("both_sales_open");
    for act in acts {
        assert!(desk.records(act), "{act} did not record");
    }
    desk
}

/// P2 on the lot's screen with Wren's fiat confirmed, and that screen.
fn on_the_closing_lots_screen() -> (Desk, String) {
    let mut desk = closing_after(&["confirm_p1"]);
    let screen = send_each(&mut desk.bb, "menu 3 2");
    (desk, screen)
}

fn with_wren_s_batch_returned() -> Desk {
    let mut desk = closing_after(&["confirm_p1"]);
    desk.bb.pay_now(LotId(1), desk.now).unwrap().unwrap();
    desk
}

fn wren_s_batch() -> Batch {
    batch(LotId(1), &[(DESTINATION, 560_000)])
}

/// The worked lot open, with a send-now external sale of 50,000 sats for 4,000 fiat.
fn open_with_a_send_now_external_sale() -> Desk {
    let mut desk = Desk::at("recorded");
    records_an_external_sale(&mut desk.bb, 1, 50_000, 4_000, to_the_recipient());
    desk
}

fn without_its_pay_now_row(screen: &str) -> String {
    screen.replace(PAY_NOW_ROW, "")
}

fn to_be_implemented(screen: &str) -> String {
    format!("To be implemented.\n{screen}")
}

#[test]
fn p2_main_2_shows_payouts() {
    let mut desk = Desk::at("recorded");
    assert_eq!(send_each(&mut desk.bb, "menu 2"), PAYOUTS);
}

#[test]
fn payouts_repeats_on_9_and_hello() {
    let mut desk = Desk::at("recorded");
    send_each(&mut desk.bb, "menu 2");
    let replies = ["9", "hello"].map(|text| send(&mut desk.bb, text));
    assert_eq!(replies, [PAYOUTS; 2]);
}

#[test]
fn zero_on_payouts_shows_the_p2_main_menu() {
    let mut desk = Desk::at("recorded");
    assert_eq!(send_each(&mut desk.bb, "menu 2 0"), P2_MAIN);
}

#[test]
fn payouts_1_with_no_payout_batch_says_so_above_payouts_and_stays_on_it() {
    let mut desk = Desk::at("recorded");
    send_each(&mut desk.bb, "menu 2");
    let replies = ["1", "9"].map(|text| send(&mut desk.bb, text));
    assert_eq!(
        replies,
        [
            format!("There is no payout batch.\n{PAYOUTS}"),
            PAYOUTS.to_owned()
        ]
    );
}

#[test]
fn payouts_2_3_and_4_each_reply_to_be_implemented_above_payouts() {
    let mut desk = Desk::at("recorded");
    send_each(&mut desk.bb, "menu 2");
    let replies = ["2", "3", "4"].map(|text| send(&mut desk.bb, text));
    assert_eq!(replies, [(); 3].map(|()| to_be_implemented(PAYOUTS)));
}

#[test]
fn once_p2_confirms_wren_s_fiat_the_closing_lots_screen_has_the_pay_now_row() {
    let (_desk, screen) = on_the_closing_lots_screen();
    assert_eq!(screen, CLOSING_LOT);
}

#[test]
fn pay_now_replies_with_the_batch_s_560000_sats_above_the_lots_screen_without_its_pay_now_row() {
    let (mut desk, _) = on_the_closing_lots_screen();
    let shown = without_its_pay_now_row(CLOSING_LOT);
    let returned = format!("Payout batch of 560,000 sats returned. It is in Payouts.\n{shown}");
    assert_eq!(send(&mut desk.bb, "7"), returned);
}

#[test]
fn pay_now_returns_one_payout_batch_of_wren_s_560000_sats_and_the_lot_stays_closing() {
    let (mut desk, _) = on_the_closing_lots_screen();
    send(&mut desk.bb, "7");
    assert_eq!(
        (batches(&desk.bb), desk.lot().state()),
        (vec![wren_s_batch()], LotState::Closing)
    );
}

#[test]
fn a_second_7_repeats_the_lots_screen_without_its_pay_now_row_and_returns_no_payout_batch() {
    let (mut desk, _) = on_the_closing_lots_screen();
    send(&mut desk.bb, "7");
    let second = send(&mut desk.bb, "7");
    assert_eq!(
        (second, batches(&desk.bb)),
        (without_its_pay_now_row(CLOSING_LOT), vec![wren_s_batch()])
    );
}

#[test]
fn after_pay_now_the_p2_main_menu_counts_1_payout() {
    let (mut desk, _) = on_the_closing_lots_screen();
    let menu = send_each(&mut desk.bb, "7 menu");
    assert_eq!(menu.lines().nth(1), Some("2. Payouts (1)"));
}

#[test]
fn payouts_1_lists_the_payout_batch_and_repeats_on_2_and_hello() {
    let mut desk = with_wren_s_batch_returned();
    send_each(&mut desk.bb, "menu 2");
    let replies = ["1", "2", "hello"].map(|text| send(&mut desk.bb, text));
    assert_eq!(replies, [PAYOUT_BATCHES; 3]);
}

#[test]
fn zero_on_payout_batches_shows_payouts() {
    let mut desk = with_wren_s_batch_returned();
    assert_eq!(send_each(&mut desk.bb, "menu 2 1 0"), PAYOUTS);
}

#[test]
fn payout_batches_1_shows_that_batch_and_9_repeats_it() {
    let mut desk = with_wren_s_batch_returned();
    send_each(&mut desk.bb, "menu 2 1");
    let replies = ["1", "9"].map(|text| send(&mut desk.bb, text));
    assert_eq!(replies, [WREN_S_BATCH; 2]);
}

#[test]
fn zero_on_a_payout_batch_shows_payout_batches() {
    let mut desk = with_wren_s_batch_returned();
    assert_eq!(send_each(&mut desk.bb, "menu 2 1 1 0"), PAYOUT_BATCHES);
}

#[test]
fn on_a_payout_batch_1_2_and_3_each_reply_to_be_implemented_above_that_batch() {
    let mut desk = with_wren_s_batch_returned();
    send_each(&mut desk.bb, "menu 2 1 1");
    let replies = ["1", "2", "3"].map(|text| send(&mut desk.bb, text));
    assert_eq!(replies, [(); 3].map(|()| to_be_implemented(WREN_S_BATCH)));
}

#[test]
fn with_no_confirmation_the_closing_lots_screen_has_no_pay_now_row_and_7_repeats_it() {
    let mut desk = closing_after(&[]);
    let shown = send_each(&mut desk.bb, "menu 3 2");
    let after_7 = send(&mut desk.bb, "7");
    let without_row = without_its_pay_now_row(CLOSING_LOT);
    assert_eq!([shown, after_7], [without_row.clone(), without_row]);
}

#[test]
fn when_wren_s_fiat_is_confirmed_under_a_screen_with_no_pay_now_row_7_shows_the_row_and_the_next_7_pays()
 {
    let mut desk = closing_after(&[]);
    send_each(&mut desk.bb, "menu 3 2");
    desk.records("confirm_p1");
    let first = send(&mut desk.bb, "7");
    let returned_at_first = batches(&desk.bb);
    send(&mut desk.bb, "7");
    assert_eq!(
        (first.as_str(), returned_at_first, batches(&desk.bb)),
        (CLOSING_LOT, vec![], vec![wren_s_batch()])
    );
}

#[test]
fn when_the_clock_returns_the_batch_under_a_screen_with_its_pay_now_row_7_says_there_is_nothing_to_pay()
 {
    let (mut desk, _) = on_the_closing_lots_screen();
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let reply = send(&mut desk.bb, "7");
    let shown = without_its_pay_now_row(CLOSING_LOT);
    assert_eq!(
        (reply, batches(&desk.bb)),
        (
            format!("There is nothing to pay on this lot.\n{shown}"),
            vec![wren_s_batch()]
        )
    );
}

#[test]
fn once_wren_s_sale_allocation_has_fallen_due_the_lots_screen_has_no_pay_now_row() {
    let mut desk = closing_after(&["confirm_p1"]);
    send_each(&mut desk.bb, "menu 3");
    let shown = send_at(&mut desk.bb, "2", A_WEEK_LATER);
    assert_eq!(shown, without_its_pay_now_row(CLOSING_LOT));
}

#[test]
fn with_only_cid_s_custody_purchase_confirmed_the_lots_screen_has_no_pay_now_row() {
    let mut desk = closing_after(&["confirm_p1c"]);
    let shown = send_each(&mut desk.bb, "menu 3 2");
    assert_eq!(shown, without_its_pay_now_row(CLOSING_LOT));
}

#[test]
fn with_only_a_send_later_external_sale_the_open_lots_screen_has_no_pay_now_row() {
    let mut desk = Desk::at("recorded");
    records_an_external_sale(&mut desk.bb, 1, 100_000, 8_000, Sending::Later);
    let shown = send_each(&mut desk.bb, "menu 3 2");
    assert!(shown.ends_with("\n5. Remove lot\n0. Go back"), "{shown}");
}

#[test]
fn with_a_send_now_external_sale_the_open_lots_screen_has_the_pay_now_row_and_no_row_6_and_6_repeats_it()
 {
    let mut desk = open_with_a_send_now_external_sale();
    let shown = send_each(&mut desk.bb, "menu 3 2");
    let rows = shown.ends_with("\n5. Remove lot\n7. Pay now\n0. Go back");
    assert_eq!((rows, send(&mut desk.bb, "6")), (true, shown));
}

#[test]
fn pay_now_after_each_of_two_send_now_external_sales_lists_two_payout_batches() {
    let mut desk = open_with_a_send_now_external_sale();
    send_each(&mut desk.bb, "menu 3 2 7");
    records_an_external_sale(&mut desk.bb, 1, 60_000, 4_800, to_the_recipient());
    let menu = send_each(&mut desk.bb, "menu 3 2 7 menu");
    assert_eq!(
        (menu.lines().nth(1), send_each(&mut desk.bb, "2 1").as_str()),
        (Some("2. Payouts (2)"), TWO_PAYOUT_BATCHES)
    );
}

#[test]
fn pay_now_after_both_send_now_external_sales_returns_one_payout_batch_with_an_output_for_each() {
    let mut desk = open_with_a_send_now_external_sale();
    records_an_external_sale(&mut desk.bb, 1, 60_000, 4_800, to_the_recipient());
    let shown = send_each(&mut desk.bb, "menu 3 2 7 menu 2 1 1");
    assert_eq!(shown, BATCH_OF_BOTH_EXTERNAL_SALES);
}

#[test]
fn an_acknowledged_payout_batch_is_neither_counted_nor_listed() {
    let folder = Folder::fresh();
    let path = folder.path().join("bitcoin-buddy.db");
    let mut bb = Bb::open(&path).unwrap();
    bb.record_lot(the_worked_lot(), Time(0)).unwrap().unwrap();
    let batches = [(50_000, 4_000), (60_000, 4_800)].map(|(sats, fiat)| {
        records_an_external_sale(&mut bb, 1, sats, fiat, to_the_recipient());
        bb.pay_now(LotId(1), Time(0)).unwrap().unwrap()
    });
    let acknowledged = LotEvent::PayoutAcknowledgement {
        payout: batches[0],
        onchain_fee: Some(2_000.into()),
    };
    let mut database = Database::open(&path).unwrap();
    database.append(LotId(1), Time(0), acknowledged).unwrap();
    let main = send(&mut bb, "menu");
    assert_eq!(
        (main, send_each(&mut bb, "2 1")),
        (
            P2_MAIN.replace("Payouts (0)", "Payouts (1)"),
            "Choose the payout batch to open.\n1. Lot 1 — 60,000 sats\n0. Go back".to_owned()
        )
    );
}

#[test]
fn a_restored_lots_payout_batch_says_to_check_the_inventory_wallet_before_paying() {
    let folder = Folder::fresh();
    let path = folder.path().join("bitcoin-buddy.db");
    let mut bb = Bb::open(&path).unwrap();
    bb.record_lot(the_worked_lot(), Time(0)).unwrap().unwrap();
    let mut database = Database::open(&path).unwrap();
    database
        .append(LotId(1), Time(0), LotEvent::Restored)
        .unwrap();
    records_an_external_sale(&mut bb, 1, 50_000, 4_000, to_the_recipient());
    bb.pay_now(LotId(1), Time(0)).unwrap().unwrap();
    assert_eq!(send_each(&mut bb, "menu 2 1 1"), RESTORED_LOT_S_BATCH);
}

#[test]
fn when_the_clock_returns_a_second_lots_batch_under_payout_batches_2_repeats_the_list_and_the_next_2_opens_it()
 {
    let mut desk = with_wren_s_batch_returned();
    send_each(&mut desk.bb, "menu 2 1");
    desk.bb.record_lot(the_worked_lot(), Time(0)).unwrap();
    records_an_external_sale(&mut desk.bb, 2, 50_000, 4_000, to_the_recipient());
    desk.bb.payouts_due(A_WEEK_LATER).unwrap();
    let replies = ["2", "2"].map(|text| send(&mut desk.bb, text));
    assert_eq!(replies, [PAYOUT_BATCHES_OF_TWO_LOTS, LOT_2_S_BATCH]);
}

#[test]
fn payout_batches_lists_a_batch_of_lot_2_above_a_batch_lot_1_returned_after_it() {
    let mut desk = closing_after(&["confirm_p1"]);
    desk.bb.record_lot(the_worked_lot(), Time(0)).unwrap();
    records_an_external_sale(&mut desk.bb, 2, 50_000, 4_000, to_the_recipient());
    for lot in [2, 1] {
        desk.bb.pay_now(LotId(lot), desk.now).unwrap().unwrap();
    }
    let in_the_order_returned = "\
Choose the payout batch to open.
1. Lot 2 — 50,000 sats
2. Lot 1 — 560,000 sats
0. Go back";
    assert_eq!(send_each(&mut desk.bb, "menu 2 1"), in_the_order_returned);
}

#[test]
fn a_restart_before_every_message_from_the_lots_screen_to_the_payout_batch_s_0_changes_no_reply() {
    let (mut desk, _) = on_the_closing_lots_screen();
    let mut replies = vec![];
    for text in ["7", "menu", "2", "1", "1", "0"] {
        desk = desk.restart();
        replies.push(send(&mut desk.bb, text));
    }
    let shown = without_its_pay_now_row(CLOSING_LOT);
    let expected = [
        &format!("Payout batch of 560,000 sats returned. It is in Payouts.\n{shown}"),
        "1. Open sales (1)\n2. Payouts (1)\n3. Inventory\n4. Friends\n5. Reports\n6. Desk",
        PAYOUTS,
        PAYOUT_BATCHES,
        WREN_S_BATCH,
        PAYOUT_BATCHES,
    ];
    assert_eq!(replies, expected);
    assert_eq!(batches(&desk.bb), [wren_s_batch()]);
}

#[test]
fn with_the_electrum_plugin_on_7_on_a_screen_with_its_pay_now_row_shows_it_without_the_row_and_returns_no_payout_batch()
 {
    let (desk, _) = on_the_closing_lots_screen();
    let mut bb = desk.bb.with_electrum_plugin(FixtureDaemon::new(None));
    let reply = send(&mut bb, "7");
    assert_eq!(
        (reply, batches(&bb)),
        (without_its_pay_now_row(CLOSING_LOT), vec![])
    );
}
