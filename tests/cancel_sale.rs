#[expect(dead_code, reason = "these cases run with the Electrum plugin off")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::AcceptanceOutcome;
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    ExternalSale, LotEvent, LotEventId, LotId, LotState, SaleState, Sending, Time,
};
use case_desk::{Desk, P2, WREN, last_to, sent};
use sends::answer_sends_with_recipients;

const YOU_CANCELLED: &str = "\
You cancelled your sale of Rs. 46,480.
trade or buy opens the menu";

const I_CANCELLED: &str = "\
I cancelled your sale of Rs. 46,480. Do not pay it. If you already paid, message me.
trade or buy opens the menu";

const I_VE_PAID: &str = "\
⏳ Waiting for me to confirm your Rs. 46,480 to p2-lot@fixture.

This may take a few minutes to a few hours. You'll get a message when I confirm it.";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const WREN_S_SALE_CANCELLED_ON_P2_MAIN: &str = "\
Wren's sale of Rs. 46,480 cancelled.

1. Open sales (0)
2. Payouts (0)
3. Inventory (1)
4. Friends (1)
5. Reports
6. Desk";

const NO_OPEN_SALE_ON_P2_MAIN: &str = "\
There is no open sale.

1. Open sales (0)
2. Payouts (0)
3. Inventory (1)
4. Friends (1)
5. Reports
6. Desk";

const WREN_S_SALE_CANCELLED_ON_OPEN_SALES: &str = "\
Wren's sale of Rs. 46,480 cancelled.
Choose the sale to open.

1. Cid — Rs. 33,520
0. Go back";

const OPEN_SALES_WITH_CID_S: &str = "\
Choose the sale to open.

1. Cid — Rs. 33,520
0. Go back";

const WREN_S_SALE: &str = "\
Wren — Rs. 46,480
Fiat account: p2-lot@fixture

1. Confirm fiat
2. Cancel
0. Go back";

const CANCEL_WREN_S_SALE: &str = "\
Cancel Wren's sale of Rs. 46,480?

1. Confirm
0. Go back";

const CANCEL_CID_S_SALE: &str = "\
Cancel Cid's sale of Rs. 33,520?

1. Confirm
0. Go back";

const CID_S_SALE: &str = "\
Cid — Rs. 33,520
Fiat account: p2-lot@fixture

1. Confirm fiat
2. Cancel
0. Go back";

const LOT_SALES_WITHOUT_WREN_S: &str = "\
Sales on lot 1:
External sale — Rs. 4,000, 50,000 sats, send now

0. Go back";
impl Desk {
    fn with_p2_on_the_confirm_for_wren_s_sale_of(given: &str) -> Self {
        let mut desk = Self::with_p2_on_wren_s_sale_of(given);
        desk.p2("2");
        desk
    }

    fn state_and_reserved_fiat(&self) -> (LotState, u64) {
        (self.lot().state(), self.lot().reserved_fiat().get())
    }
}

fn cancellations(events: &[(LotEventId, Time, LotEvent)]) -> usize {
    let cancellations = events
        .iter()
        .filter(|(_, _, event)| matches!(event, LotEvent::Cancellation { .. }));
    cancellations.count()
}

#[test]
fn p2_s_cancel_of_the_p1_sale_leaves_the_p1c_s_sale_open_the_lot_open_and_the_acquisition_fee_as_entered()
 {
    let mut desk = Desk::at("both_open_with_fee");
    let recorded = desk.records("cancel_p1_sale");
    let (reads, expected) = desk.reads("p1_cancelled_p1c_open");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_p1_s_cancel_before_i_ve_paid_releases_that_sale_s_reserved_fiat_and_sale_allocation() {
    let mut desk = Desk::at("p1_sale_open");
    let recorded = desk.records("p1_cancels_p1_sale");
    let (reads, expected) = desk.reads("p1_cancelled_by_p1");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_p1_s_cancel_after_i_ve_paid_leaves_the_sale_open() {
    let mut desk = Desk::at("p1_paid");
    let recorded = desk.records("p1_cancels_p1_sale");
    let (reads, expected) = desk.reads("p1_paid");
    assert_eq!((recorded, reads), (false, expected));
}

#[test]
fn a_cancellation_of_the_sale_that_holds_the_last_saleable_sats_leaves_the_lot_open() {
    let mut desk = Desk::at("p1c_holds_rest");
    let recorded = desk.records("cancel_p1c_rest_sale");
    let (reads, expected) = desk.reads("p1c_rest_cancelled");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_cancel_by_a_p1_with_no_open_sale_leaves_another_p1_s_sale_open() {
    let mut desk = Desk::at("p1c_holds_rest");
    let cancelled = desk.bb.cancel_own_sale(&WREN.parse().unwrap(), desk.now);
    assert_eq!(
        (cancelled.unwrap(), desk.state_of("p1c_opens_sale_for_rest")),
        (None, SaleState::Open { marked_paid: false })
    );
}

#[test]
fn p2_s_cancel_of_a_sale_that_is_not_open_records_nothing_and_tells_no_one() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("cancel_p1_sale");
    answer_sends_with_recipients(&mut desk.bb);
    let recorded = desk.records("cancel_p1_sale");
    let sends = answer_sends_with_recipients(&mut desk.bb);
    assert_eq!(
        (recorded, sends, cancellations(&desk.lot_events())),
        (false, vec![], 1)
    );
}

#[test]
fn a_cancellation_of_the_accepted_offer_in_the_first_24_hours_leaves_the_lot_offered_and_reserved_fiat_0()
 {
    let mut desk = Desk::at("p1_offer_accepted");
    desk.records("cancel_p1_offer_sale");
    assert_eq!(desk.state_and_reserved_fiat(), (LotState::Offered, 0));
}

#[test]
fn after_that_cancellation_the_p1c_s_acceptance_reserves_33520_and_the_lot_stays_offered() {
    let mut desk = Desk::at("p1_offer_accepted");
    desk.records("cancel_p1_offer_sale");
    desk.records("accept_p1c_offer");
    assert_eq!(desk.state_and_reserved_fiat(), (LotState::Offered, 33_520));
}

#[test]
fn with_both_offers_accepted_a_cancellation_in_the_first_24_hours_returns_the_closing_lot_to_offered_with_its_acquisition_fee()
 {
    let mut desk = Desk::at("both_offers_accepted_with_fee");
    let recorded = desk.records("cancel_p1_offer_sale");
    let (reads, expected) = desk.reads("offered_p1_cancelled");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn two_on_the_pay_screen_cancels_wren_s_sale_and_replies_that_it_is_cancelled() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let reply = desk.wren("2");
    assert_eq!(
        (reply.as_deref(), desk.state_of("p1_opens_sale")),
        (Some(YOU_CANCELLED), SaleState::Cancelled)
    );
}

#[test]
fn after_wren_s_2_there_is_no_open_sale_and_reserved_fiat_is_0() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("2");
    let lot = desk.lot();
    assert_eq!(
        (lot.open_sales().count(), lot.reserved_fiat().get()),
        (0, 0)
    );
}

#[test]
fn wren_s_2_sends_p2_nothing() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    assert_eq!(last_to(P2, desk.sends(WREN, "2")), None);
}

#[test]
fn after_wren_s_2_1_gets_no_reply_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("2");
    let replies = ["1", "buy"].map(|text| desk.wren(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [None, Some(P1_MENU)]
    );
}

#[test]
fn two_on_a_pay_screen_shown_before_the_i_ve_paid_command_cancels_nothing_and_shows_the_screen_i_ve_paid_replied()
 {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("p1_marks_paid");
    let reply = desk.wren("2");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(I_VE_PAID), 46_480)
    );
}

#[test]
fn after_i_ve_paid_2_repeats_the_screen_i_ve_paid_replied_and_the_sale_stays_open() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    let reply = desk.wren("2");
    assert_eq!(
        (
            reply.as_deref(),
            desk.state_of("p1_opens_sale"),
            desk.lot().reserved_fiat().get()
        ),
        (
            Some(I_VE_PAID),
            SaleState::Open { marked_paid: true },
            46_480
        )
    );
}

#[test]
fn p2_s_2_on_wren_s_sale_shows_a_confirm_cancels_nothing_and_sends_wren_nothing() {
    let mut desk = Desk::with_p2_on_wren_s_sale_of("p1_sale_open");
    let sends = desk.sends(P2, "2");
    assert_eq!(
        (
            sends,
            desk.state_of("p1_opens_sale"),
            desk.lot().reserved_fiat().get()
        ),
        (
            vec![sent(P2, CANCEL_WREN_S_SALE)],
            SaleState::Open { marked_paid: false },
            46_480
        )
    );
}

#[test]
fn two_sent_twice_on_open_sales_shows_cid_s_sale_and_then_its_confirm_and_cancels_nothing() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    let replies = ["2", "2"].map(|text| desk.p2(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            desk.lot().reserved_fiat().get()
        ),
        ([Some(CID_S_SALE), Some(CANCEL_CID_S_SALE)], 80_000)
    );
}

#[test]
fn two_9_and_abc_on_that_confirm_each_repeat_it_and_cancel_nothing() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let replies = ["2", "9", "abc"].map(|text| desk.p2(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            desk.lot().reserved_fiat().get()
        ),
        ([Some(CANCEL_WREN_S_SALE); 3], 46_480)
    );
}

#[test]
fn zero_on_that_confirm_shows_wren_s_sale_and_cancels_nothing() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let reply = desk.p2("0");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(WREN_S_SALE), 46_480)
    );
}

#[test]
fn p2_s_1_on_that_confirm_cancels_wren_s_sale_and_replies_that_above_the_p2_main_menu() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(WREN_S_SALE_CANCELLED_ON_P2_MAIN), 0)
    );
}

#[test]
fn p2_s_1_on_that_confirm_tells_wren_not_to_pay_the_sale() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let sends = desk.sends(P2, "1");
    assert_eq!(last_to(WREN, sends).as_deref(), Some(I_CANCELLED));
}

#[test]
fn after_p2_cancels_wren_s_1_gets_no_reply_and_tells_p2_nothing_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    desk.p2("1");
    let sends = ["1", "buy"].map(|text| desk.sends(WREN, text));
    assert_eq!(sends, [vec![], vec![sent(WREN, P1_MENU)]]);
}

#[test]
fn p2_s_2_on_the_i_ve_paid_alert_shows_that_confirm() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    assert_eq!(desk.p2("2").as_deref(), Some(CANCEL_WREN_S_SALE));
}

#[test]
fn after_i_ve_paid_p2_s_1_on_that_confirm_cancels_wren_s_sale_and_tells_wren_the_same() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    desk.p2("2");
    let sends = desk.sends(P2, "1");
    assert_eq!(
        (sends, desk.lot().reserved_fiat().get()),
        (
            vec![
                sent(WREN, I_CANCELLED),
                sent(P2, WREN_S_SALE_CANCELLED_ON_P2_MAIN)
            ],
            0
        )
    );
}

#[test]
fn with_cid_s_sale_open_too_p2_s_1_on_that_confirm_replies_above_open_sales_with_cid_s_and_sends_cid_nothing()
 {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("both_sales_open");
    assert_eq!(
        desk.sends(P2, "1"),
        [
            sent(WREN, I_CANCELLED),
            sent(P2, WREN_S_SALE_CANCELLED_ON_OPEN_SALES)
        ]
    );
}

fn after_wren_cancels_under(p2_on: impl Fn() -> Desk) -> [(Option<String>, bool); 4] {
    ["1", "2", "0", "9"].map(|text| {
        let mut desk = p2_on();
        desk.wren("2");
        let before = desk.lot_events();
        let reply = desk.p2(text);
        (reply, desk.lot_events() == before)
    })
}

#[test]
fn once_wren_cancels_the_sale_p2_is_on_1_2_0_and_9_each_record_nothing_and_say_there_is_no_open_sale()
 {
    let after_each = after_wren_cancels_under(|| Desk::with_p2_on_wren_s_sale_of("p1_sale_open"));
    assert_eq!(
        after_each
            .each_ref()
            .map(|(reply, same)| (reply.as_deref(), *same)),
        [(Some(NO_OPEN_SALE_ON_P2_MAIN), true); 4]
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_asked_to_confirm_1_2_0_and_9_each_record_nothing_and_say_there_is_no_open_sale()
 {
    let after_each = after_wren_cancels_under(|| {
        Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open")
    });
    assert_eq!(
        after_each
            .each_ref()
            .map(|(reply, same)| (reply.as_deref(), *same)),
        [(Some(NO_OPEN_SALE_ON_P2_MAIN), true); 4]
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_on_with_cid_s_open_2_cancels_nothing_and_shows_open_sales_with_cid_s()
 {
    let mut desk = Desk::with_p2_on_wren_s_sale_of("both_sales_open");
    desk.wren("2");
    let reply = desk.p2("2");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 33_520)
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_asked_to_confirm_with_cid_s_open_1_cancels_nothing_and_shows_open_sales_with_cid_s()
 {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("both_sales_open");
    desk.wren("2");
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 33_520)
    );
}

#[test]
fn once_wren_s_sale_is_cancelled_there_is_no_offer_to_show_from_a_lot_offered_during_it() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("record_offered_lot");
    desk.wren("2");
    let outcome = desk
        .bb
        .accept_offer(&WREN.parse().unwrap(), None, None, desk.now);
    assert_eq!(
        (outcome.unwrap(), desk.wren("buy").as_deref()),
        (Some(AcceptanceOutcome::NoOffer), Some(P1_MENU))
    );
}

#[test]
fn after_p2_cancels_wren_s_sale_lot_sales_lists_the_external_sale_and_not_wren_s() {
    let mut desk = Desk::at("p1_sale_open");
    let recipient = desk.cases["address"]["ar0s"].as_str().unwrap();
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: recipient.parse().unwrap(),
        },
        note: None,
    };
    desk.bb
        .record_external_sale(LotId(1), sale, desk.now)
        .unwrap();
    desk.records("cancel_p1_sale");
    let replies = ["menu", "3", "2", "2"].map(|text| desk.p2(text));
    assert_eq!(replies[3].as_deref(), Some(LOT_SALES_WITHOUT_WREN_S));
}

#[test]
fn a_p1_s_cancel_command_drops_each_unsent_pay_screen_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::at("p1_sale_open");
    desk.receive(WREN, "buy");
    desk.receive(WREN, "buy");
    desk.records("p1_cancels_p1_sale");
    assert_eq!(desk.sends(WREN, "buy"), [sent(WREN, P1_MENU)]);
}

#[test]
fn p2_s_cancel_leaves_wren_s_unsent_i_ve_paid_reply_and_announcement_to_go_before_its_message() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.receive(WREN, "1");
    desk.bb.announce("Desk note", None, desk.now).unwrap();
    desk.records("cancel_p1_sale");
    let mut sends = answer_sends_with_recipients(&mut desk.bb);
    sends.retain(|(to, _)| to == WREN);
    assert_eq!(
        sends,
        [I_VE_PAID, "Desk note", I_CANCELLED].map(|body| sent(WREN, body))
    );
}

#[test]
fn after_a_restart_2_on_the_pay_screen_cancels_wren_s_sale_with_the_same_reply() {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut desk = desk.restart();
    let reply = desk.wren("2");
    assert_eq!(
        (reply.as_deref(), desk.state_of("p1_opens_sale")),
        (Some(YOU_CANCELLED), SaleState::Cancelled)
    );
}

#[test]
fn after_p2_cancels_wren_s_sale_and_a_restart_wren_s_1_gets_no_reply() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    desk.p2("1");
    let mut desk = desk.restart();
    assert_eq!(desk.wren("1"), None);
}

#[test]
fn after_a_restart_on_cancel_s_confirm_1_cancels_wren_s_sale() {
    let desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let mut desk = desk.restart();
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.state_of("p1_opens_sale")),
        (Some(WREN_S_SALE_CANCELLED_ON_P2_MAIN), SaleState::Cancelled)
    );
}

#[test]
fn after_a_restart_on_open_sales_with_wren_s_sale_on_row_1_cancelled_2_opens_cid_s() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    desk.wren("2");
    let mut desk = desk.restart();
    assert_eq!(desk.p2("2").as_deref(), Some(CID_S_SALE));
}

#[test]
fn after_a_restart_on_open_sales_with_wren_s_sale_on_row_1_cancelled_1_records_nothing_and_shows_only_cid_s()
 {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    desk.wren("2");
    let mut desk = desk.restart();
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 33_520)
    );
}
