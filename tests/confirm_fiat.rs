#[expect(dead_code, reason = "these cases run with the Electrum plugin off")]
mod case_desk;
mod electrum_on;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::dev::FixtureDaemon;
use bitcoin_buddy::domain::lot::{LotEvent, LotState};
use case_desk::{Desk, P2, WREN, last_to, sent};
use electrum_on::electrum_on;
use sends::answer_sends_with_recipients;

const CID: &str = "+910000000012";

const RECEIVED_FROM_WREN: &str = "\
✅ I received your Rs. 46,480.

Your 560,000 sats go out in my next payout, to:
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

You'll get a message when they are sent.";

const CID_S_PURCHASE_COMPLETE: &str = "\
✅ Purchase complete.

Amount: Rs. 33,520
Bitcoin: 320,000 sats
Held by: me, until you ask for it

30-day volume: Rs. 33,520
Rs. 16,481 more now drops your premium to 4.5%.

“The more bitcoin we buy, the less politicians matter.”";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const DID_WREN_S_FIAT_ARRIVE: &str = "\
Did Rs. 46,480 from Wren arrive?

2. Confirm
0. Go back";

const WREN_S_SALE: &str = "\
Wren — Rs. 46,480
Fiat account: p2-lot@fixture

1. Confirm fiat
2. Cancel
0. Go back";

const WREN_S_SALE_CONFIRMED_ON_P2_MAIN: &str = "\
Wren's sale of Rs. 46,480 confirmed.

1. Open sales (0)
2. Payouts (0)
3. Inventory (1)
4. Friends (1)
5. Reports
6. Desk";

const WREN_S_SALE_CONFIRMED_ON_OPEN_SALES: &str = "\
Wren's sale of Rs. 46,480 confirmed.
Choose the sale to open.

1. Cid — Rs. 33,520
0. Go back";

const OPEN_SALES_WITH_CID_S: &str = "\
Choose the sale to open.

1. Cid — Rs. 33,520
0. Go back";

const BOTH_SALES: [&str; 2] = ["p1_opens_sale", "p1c_opens_sale"];
const BOTH_ACCEPTED_OFFERS: [&str; 2] = ["accept_p1_offer", "accept_p1c_offer"];

impl Desk {
    fn with_p2_asked_whether_wren_s_fiat_arrived(given: &str) -> Self {
        let mut desk = Self::with_p2_on_wren_s_sale_of(given);
        desk.p2("1");
        desk
    }

    fn recovered_and_reserved_fiat(&self) -> (u64, u64) {
        let lot = self.lot();
        (lot.recovered_fiat().get(), lot.reserved_fiat().get())
    }
}

#[test]
fn confirming_the_p1_receipt_releases_its_reserved_fiat_into_recovered_fiat_and_the_lot_stays_closing()
 {
    let mut desk = Desk::at("both_open_with_fee");
    let recorded = desk.records("confirm_p1");
    let (reads, expected) = desk.reads("p1_confirmed");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn confirming_the_p1c_receipt_too_leaves_the_lot_settlement_pending_with_the_custody_p1c_s_custodial_sats()
 {
    let mut desk = Desk::at("p1_confirmed");
    let recorded = desk.records("confirm_p1c");
    let (reads, expected) = desk.reads("settlement_pending");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn confirming_each_receipt_returns_its_sale_and_no_payout_and_appends_only_its_fiat_confirmation() {
    let mut desk = Desk::at("both_open_with_fee");
    let before = desk.lot_events().len();
    let returned = BOTH_SALES.map(|sale| desk.confirms(sale));
    let appended = desk.lot_events().split_off(before).into_iter();
    let sales = BOTH_SALES.map(|sale| desk.sale(sale));
    let confirmations = sales.map(|sale| LotEvent::FiatConfirmation { sale: sale.sale });
    assert_eq!(
        (returned, appended.map(|(_, _, event)| event).collect()),
        (sales.map(Some), Vec::from(confirmations))
    );
}

#[test]
fn with_the_electrum_plugin_on_confirming_both_receipts_does_not_call_the_daemon() {
    let desk = Desk::at("both_open_with_fee");
    let sales = BOTH_SALES.map(|sale| desk.sale(sale));
    let daemon = FixtureDaemon::new(None);
    let mut bb = electrum_on(desk.bb, daemon.clone());
    let confirmed = sales.map(|sale| bb.confirm_fiat(sale, desk.now).unwrap());
    assert_eq!((confirmed, daemon.asks()), (sales.map(Some), 0));
}

#[test]
fn with_both_worked_offers_accepted_confirming_both_receipts_returns_no_payout_and_leaves_the_lot_settlement_pending_with_recovered_fiat_80000()
 {
    let mut desk = Desk::at("both_offers_accepted");
    let returned = BOTH_ACCEPTED_OFFERS.map(|sale| desk.confirms(sale));
    let sales = BOTH_ACCEPTED_OFFERS.map(|sale| desk.sale(sale));
    assert_eq!(
        (
            returned,
            desk.lot().recovered_fiat().get(),
            desk.lot().state()
        ),
        (sales.map(Some), 80_000, LotState::SettlementPending)
    );
}

#[test]
fn a_second_confirm_fiat_of_a_sale_records_nothing_and_tells_no_one() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("confirm_p1");
    answer_sends_with_recipients(&mut desk.bb);
    let recorded = desk.records("confirm_p1");
    let sends = answer_sends_with_recipients(&mut desk.bb);
    assert_eq!(
        (recorded, sends, desk.recovered_and_reserved_fiat()),
        (false, vec![], (46_480, 0))
    );
}

#[test]
fn p2_s_1_on_wren_s_sale_asks_whether_the_fiat_arrived_confirms_nothing_and_sends_wren_nothing() {
    let mut desk = Desk::with_p2_on_wren_s_sale_of("p1_sale_open");
    let sends = desk.sends(P2, "1");
    assert_eq!(
        (sends, desk.recovered_and_reserved_fiat()),
        (vec![sent(P2, DID_WREN_S_FIAT_ARRIVE)], (0, 46_480))
    );
}

#[test]
fn asked_whether_wren_s_fiat_arrived_1_9_and_abc_each_ask_again_and_confirm_nothing() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    let replies = ["1", "9", "abc"].map(|text| desk.p2(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            desk.recovered_and_reserved_fiat()
        ),
        ([Some(DID_WREN_S_FIAT_ARRIVE); 3], (0, 46_480))
    );
}

#[test]
fn asked_whether_wren_s_fiat_arrived_0_shows_that_sale_and_confirms_nothing() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    let reply = desk.p2("0");
    assert_eq!(
        (reply.as_deref(), desk.recovered_and_reserved_fiat()),
        (Some(WREN_S_SALE), (0, 46_480))
    );
}

#[test]
fn p2_s_1_sent_twice_on_the_alert_asks_whether_the_fiat_arrived_and_confirms_nothing() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    let replies = ["1", "1"].map(|text| desk.p2(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            desk.recovered_and_reserved_fiat()
        ),
        ([Some(DID_WREN_S_FIAT_ARRIVE); 2], (0, 46_480))
    );
}

#[test]
fn p2_s_2_on_the_confirm_confirms_wren_s_fiat_and_replies_that_above_the_p2_main_menu() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    let reply = desk.p2("2");
    assert_eq!(
        (reply.as_deref(), desk.recovered_and_reserved_fiat()),
        (Some(WREN_S_SALE_CONFIRMED_ON_P2_MAIN), (46_480, 0))
    );
}

#[test]
fn p2_s_2_on_the_confirm_tells_wren_the_fiat_arrived_and_where_the_sats_go() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    let sends = desk.sends(P2, "2");
    assert_eq!(last_to(WREN, sends).as_deref(), Some(RECEIVED_FROM_WREN));
}

#[test]
fn after_p2_confirms_wren_s_1_gets_no_reply_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    desk.p2("2");
    let sends = ["1", "buy"].map(|text| desk.sends(WREN, text));
    assert_eq!(sends, [vec![], vec![sent(WREN, P1_MENU)]]);
}

#[test]
fn p2_s_1_then_2_on_the_alert_confirm_wren_s_fiat_and_tell_wren_the_same() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    desk.p2("1");
    let sends = desk.sends(P2, "2");
    assert_eq!(
        (sends, desk.recovered_and_reserved_fiat()),
        (
            vec![
                sent(WREN, RECEIVED_FROM_WREN),
                sent(P2, WREN_S_SALE_CONFIRMED_ON_P2_MAIN)
            ],
            (46_480, 0)
        )
    );
}

#[test]
fn with_cid_s_sale_open_too_p2_s_2_on_the_confirm_replies_above_open_sales_with_cid_s_and_sends_cid_nothing()
 {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("both_sales_open");
    assert_eq!(
        desk.sends(P2, "2"),
        [
            sent(WREN, RECEIVED_FROM_WREN),
            sent(P2, WREN_S_SALE_CONFIRMED_ON_OPEN_SALES)
        ]
    );
}

#[test]
fn p2_s_2_on_the_confirm_for_cid_s_sale_then_sends_cid_in_custody_the_purchase_complete_message() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("both_sales_open");
    for text in ["2", "1", "1"] {
        desk.p2(text);
    }
    let sends = desk.sends(P2, "2");
    assert_eq!(
        last_to(CID, sends).as_deref(),
        Some(CID_S_PURCHASE_COMPLETE)
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_on_with_cid_s_open_1_confirms_nothing_and_shows_open_sales_with_cid_s()
 {
    let mut desk = Desk::with_p2_on_wren_s_sale_of("both_sales_open");
    desk.wren("2");
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().recovered_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 0)
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_asked_to_confirm_with_cid_s_open_2_confirms_nothing_and_shows_open_sales_with_cid_s()
 {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("both_sales_open");
    desk.wren("2");
    let reply = desk.p2("2");
    assert_eq!(
        (reply.as_deref(), desk.lot().recovered_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 0)
    );
}

#[test]
fn p2_s_2_on_the_confirm_drops_the_pay_screen_wren_s_buy_queued_again() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    desk.receive(WREN, "buy");
    assert_eq!(
        desk.sends(P2, "2"),
        [
            sent(WREN, RECEIVED_FROM_WREN),
            sent(P2, WREN_S_SALE_CONFIRMED_ON_P2_MAIN)
        ]
    );
}

#[test]
fn after_a_restart_p2_s_2_on_the_confirm_confirms_wren_s_fiat_with_the_same_replies() {
    let desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    let mut desk = desk.restart();
    let sends = desk.sends(P2, "2");
    assert_eq!(
        (sends, desk.recovered_and_reserved_fiat()),
        (
            vec![
                sent(WREN, RECEIVED_FROM_WREN),
                sent(P2, WREN_S_SALE_CONFIRMED_ON_P2_MAIN)
            ],
            (46_480, 0)
        )
    );
}

#[test]
fn after_p2_confirms_wren_s_sale_and_a_restart_wren_s_1_gets_no_reply() {
    let mut desk = Desk::with_p2_asked_whether_wren_s_fiat_arrived("p1_sale_open");
    desk.p2("2");
    let mut desk = desk.restart();
    assert_eq!(desk.wren("1"), None);
}
