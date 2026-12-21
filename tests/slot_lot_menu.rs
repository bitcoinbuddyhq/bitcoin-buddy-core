mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot};
use bitcoin_buddy::domain::lot::{
    CustodyMode, LotSale, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::{File, Message, NewP1, Sender, SignalNumber};
use onboarded::add_onboarded;
use sends::{answer_sends_until, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const UPI2: FiatAccountId = FiatAccountId(1);

const HOW_PAID_MENU: &str = "\
4/7 How is this lot paid?
1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back";

const FIAT_ACCOUNT_PROMPT: &str = "4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.\n0. Go back";
const SLOT_PROMPT_80000_LEFT: &str = "4/7 Enter the exact amount one sale pays to this fiat account, like 5,000. Rs. 80,000 left to place.\n0. Go back";
const SLOT_PROMPT_33520_LEFT: &str = "4/7 Enter the exact amount one sale pays to this fiat account, like 5,000. Rs. 33,520 left to place.\n0. Go back";

const OFFERED_MENU: &str = "\
5/7 Offer this lot to your friends?
1. Yes
2. No
0. Go back";

const COMMENT_MENU: &str = "\
6/7 Add a comment? You can skip it.
1. Enter
2. Skip
0. Go back";

const CONFIRM: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Payment slots:
p2-upi1@fixture, Rs. 46,480
p2-upi2@fixture, Rs. 33,520
Not offered
No comment
1. Confirm
0. Go back";

const LOT_1_RECORDED: &str = "\
Lot 1 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const LOT_SCREEN: &str = "\
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Payment slots:
p2-upi1@fixture, Rs. 46,480: free
p2-upi2@fixture, Rs. 33,520: free

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const LOT_SCREEN_WITH_THE_P1_S_SALE_OF_46480: &str = "\
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 506,666 sats left, Rs. 33,520 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Payment slots:
p2-upi1@fixture, Rs. 46,480: taken
p2-upi2@fixture, Rs. 33,520: free

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const BUY: &str = "\
1. Rs. 2,500
2. Rs. 5,000
3. Rs. 10,000
4. Rs. 25,000
5. Other amount
0. Go back";

const NO_FREE_PAYMENT_SLOT: &str = "\
That amount is no free payment slot. The free ones are:
Rs. 46,480
Rs. 33,520
2. Change amount
0. Go back";

const PRICE_OF_46480: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Your premium: 3.75%
1. Confirm
2. Change amount
0. Go back";

const PAY_46480: &str = "Pay Rs. 46,480 to p2-upi1@fixture.\n1. I've paid\n2. Cancel";
const PAY_33520: &str = "Pay Rs. 33,520 to p2-upi2@fixture.\n1. I've paid\n2. Cancel";

const OFFER: &str = "\
Base price: Rs. 80,00,000 per bitcoin
1. Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
2. Rs. 33,520 — 403,855 sats at Rs. 83,00,000 per bitcoin
0. Back";

const ADDRESS_PROMPT: &str = "Enter your bitcoin address.\n0. Go back";

const SATS_PROMPT: &str = "Enter the sats sold.\n0. Go back";
const FIAT_PROMPT: &str = "Enter the fiat received, like 10,000.\n0. Go back";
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

const WHICH_PAYMENT_SLOT_MENU: &str = "\
Which payment slot?
1. p2-upi1@fixture, Rs. 46,480: free
2. p2-upi2@fixture, Rs. 33,520: free
0. Go back";

const EXTERNAL_SALE_CONFIRM_ON_UPI2: &str = "\
Confirm this external sale on lot 1.
Sats: 419,000
Fiat: Rs. 33,520
Price: Rs. 80,00,000 per bitcoin
No note
Send later
Payment slot: p2-upi2@fixture, Rs. 33,520
1. Confirm
0. Go back";

const SEND_NOW_CONFIRM_ON_UPI2: &str = "\
Confirm this external sale on lot 1.
Sats: 419,000
Fiat: Rs. 33,520
Price: Rs. 80,00,000 per bitcoin
No note
Send now
Recipient: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq
Payment slot: p2-upi2@fixture, Rs. 33,520
1. Confirm
0. Go back";

const TO_THE_BASE_PRICE_PROMPT: &str = "menu 3 1 1066666 7500000";
const TO_THE_HOW_PAID_MENU: &str = "menu 3 1 1066666 7500000 8000000";
const TO_THE_FIRST_SLOT_PROMPT: &str = "menu 3 1 1066666 7500000 8000000 4 p2-upi1@fixture";
const TO_THE_SECOND_SLOT_PROMPT: &str =
    "menu 3 1 1066666 7500000 8000000 4 p2-upi1@fixture 46480 p2-upi2@fixture";
const TO_THE_OFFERED_MENU: &str =
    "menu 3 1 1066666 7500000 8000000 4 p2-upi1@fixture 46480 p2-upi2@fixture 33520";
const TO_THE_LOTS_SCREEN: &str = "menu 3 2";
const TO_THE_PAYMENT_SLOT_MENU_SEND_LATER: &str = "menu 3 2 1 419000 33520 2 2";
const TO_THE_RECIPIENT_PROMPT: &str = "menu 3 2 1 419000 33520 2 1";

fn p1(signal_number: &str, nickname: &str, base_premium: &str) -> NewP1 {
    NewP1 {
        signal_number: signal_number.parse().unwrap(),
        display_name: nickname.to_owned(),
        nickname: nickname.to_owned(),
        base_premium: base_premium.parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn payment_slots(fiat: &[u64]) -> FiatAccounts {
    let slots = (1..).zip(fiat).map(|(nth, fiat)| PaymentSlot {
        name: format!("p2-upi{nth}@fixture"),
        fiat: (*fiat).into(),
    });
    FiatAccounts::PaymentSlots(OneOrMore::new(slots.collect()).unwrap())
}

fn slot_lot(payment_slots_of: &[u64]) -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: payment_slots(payment_slots_of),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered(lot: Recorded) -> Recorded {
    let rate_png = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png).unwrap()),
        ..lot
    }
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn number(text: &str) -> SignalNumber {
    text.parse().unwrap()
}

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn sends(bb: &mut Bb, from: &str, text: &str) -> Vec<(String, String)> {
    let sender = match from {
        P2 => Sender::P2(number(P2)),
        p1 => Sender::Other(number(p1)),
    };
    let message = Message {
        sender,
        text: Some(text.to_owned()),
        files: vec![],
    };
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    bb.receive(&message, &FakeClock::new(Time(0)), &oracle)
        .unwrap();
    answer_sends_with_recipients(bb)
}

fn reply(bb: &mut Bb, from: &str, text: &str) -> Option<String> {
    let sends = sends(bb, from, text).into_iter();
    sends
        .filter(|(to, _)| to == from)
        .map(|(_, b)| b)
        .next_back()
}

fn p2(bb: &mut Bb, text: &str) -> Option<String> {
    reply(bb, P2, text)
}

fn p2_sends_all(bb: &mut Bb, texts: &str) -> Option<String> {
    texts.split(' ').map(|text| p2(bb, text)).last().flatten()
}

fn p2_at(texts: &str) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    p2_sends_all(&mut bb, texts);
    (folder, bb)
}

fn walk(bb: &mut Bb, from: &str, steps: &[(&str, &str)]) {
    for (nth, (message, expected)) in steps.iter().enumerate() {
        let got = reply(bb, from, message);
        assert_eq!(got.as_deref(), Some(*expected), "step {nth}, `{message}`");
    }
}

fn walk_with_restarts(folder: &Folder, from: &str, steps: &[(&str, &str)]) {
    for step in steps {
        walk(&mut open(folder), from, &[*step]);
    }
}

fn not_accepted(prompt: &str) -> String {
    format!("That was not accepted.\n{prompt}")
}

fn with_lot(lot: Recorded) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(lot, Time(0)).unwrap().unwrap();
    (folder, bb)
}

fn with_the_slot_lot() -> (Folder, Bb) {
    with_lot(slot_lot(&[46_480, 33_520]))
}

fn with_offers_sent(payment_slots_of: &[u64]) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, p1(WREN, "Wren", "4%"));
    add_onboarded(&mut bb, p1(CID, "West", "5%"));
    bb.record_lot(offered(slot_lot(payment_slots_of)), Time(0))
        .unwrap()
        .unwrap();
    answer_sends_until(&mut bb, None, Time(30_000));
    (folder, bb)
}

fn buys(bb: &mut Bb, signal_number: &str, nickname: &str, premium: &str, fiat: &str) -> String {
    add_onboarded(bb, p1(signal_number, nickname, premium));
    let texts = ["buy", "1", "5", fiat, "1", ADDRESS];
    let replies = texts.map(|text| reply(bb, signal_number, text));
    replies.into_iter().next_back().flatten().unwrap()
}

fn with_the_p1_s_open_sale_of_46480() -> (Folder, Bb) {
    let (folder, mut bb) = with_the_slot_lot();
    buys(&mut bb, WREN, "Wren", "4%", "46480");
    (folder, bb)
}

fn recorded_fiat_accounts(bb: &Bb) -> Vec<FiatAccounts> {
    let lots = bb.lots().unwrap();
    let accounts = lots
        .iter()
        .map(|(_, lot)| lot.recorded().fiat_accounts.clone());
    accounts.collect()
}

fn open_sales(bb: &Bb) -> Vec<(FiatAccountId, u64)> {
    let lots = bb.lots().unwrap();
    let sales = lots.iter().flat_map(|(_, lot)| lot.open_sales());
    sales
        .map(|(_, sale)| (sale.fiat_account, sale.fiat.get()))
        .collect()
}

fn external_sales(bb: &Bb) -> Vec<(FiatAccountId, Fiat, u128, bool)> {
    let lots = bb.lots().unwrap();
    let sales = lots.iter().flat_map(|(_, lot)| lot.lot_sales());
    let external = sales.filter_map(|sale| match sale {
        LotSale::ExternalSale(sale) => {
            let now = matches!(sale.send, Sending::Now { .. });
            Some((sale.fiat_account, sale.fiat, sale.sats.get(), now))
        }
        _ => None,
    });
    external.collect()
}

#[test]
fn payment_slots_ask_for_each_fiat_account_and_its_fiat_until_nothing_is_left_to_place() {
    let (_folder, mut bb) = p2_at(TO_THE_HOW_PAID_MENU);
    walk(
        &mut bb,
        P2,
        &[
            ("4", FIAT_ACCOUNT_PROMPT),
            ("p2-upi1@fixture", SLOT_PROMPT_80000_LEFT),
            ("46480", FIAT_ACCOUNT_PROMPT),
            ("p2-upi2@fixture", SLOT_PROMPT_33520_LEFT),
            ("33520", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM),
        ],
    );
}

#[test]
fn the_first_payment_slot_prompt_repeats_on_an_amount_it_refuses() {
    let (_folder, mut bb) = p2_at(TO_THE_FIRST_SLOT_PROMPT);
    let repeats = not_accepted(SLOT_PROMPT_80000_LEFT);
    for refused in ["50001", "999", "80001", "abc"] {
        assert_eq!(p2(&mut bb, refused).as_ref(), Some(&repeats), "{refused}");
    }
}

#[test]
fn the_second_payment_slot_prompt_repeats_on_an_amount_that_leaves_less_than_the_default_minimum_buy()
 {
    let (_folder, mut bb) = p2_at(TO_THE_SECOND_SLOT_PROMPT);
    assert_eq!(
        p2(&mut bb, "33000"),
        Some(not_accepted(SLOT_PROMPT_33520_LEFT))
    );
}

#[test]
fn an_empty_fiat_account_repeats_the_prompt_on_the_payment_slot_path() {
    let (_folder, mut bb) = p2_at(TO_THE_HOW_PAID_MENU);
    p2(&mut bb, "4");
    assert_eq!(p2(&mut bb, "   "), Some(not_accepted(FIAT_ACCOUNT_PROMPT)));
}

#[test]
fn payment_slots_record_the_slot_lot() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU);
    let reply = p2_sends_all(&mut bb, "2 2 1");
    assert_eq!(
        (reply.as_deref(), recorded_fiat_accounts(&bb)),
        (Some(LOT_1_RECORDED), vec![payment_slots(&[46_480, 33_520])])
    );
}

#[test]
fn zero_goes_back_along_the_payment_slot_path() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU);
    walk(
        &mut bb,
        P2,
        &[
            ("0", SLOT_PROMPT_33520_LEFT),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", SLOT_PROMPT_80000_LEFT),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", HOW_PAID_MENU),
        ],
    );
}

#[test]
fn back_on_the_payment_slot_path_keeps_the_payment_slots_entered_before() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU);
    let confirm = p2_sends_all(&mut bb, "0 33520 2 2");
    assert_eq!(confirm.as_deref(), Some(CONFIRM));
}

#[test]
fn the_slot_lot_s_screen_shows_each_payment_slot_free() {
    let (_folder, mut bb) = with_the_slot_lot();
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_LOTS_SCREEN).as_deref(),
        Some(LOT_SCREEN)
    );
}

#[test]
fn the_slot_lot_s_screen_shows_the_payment_slot_of_an_open_sale_taken() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_46480();
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_LOTS_SCREEN).as_deref(),
        Some(LOT_SCREEN_WITH_THE_P1_S_SALE_OF_46480)
    );
}

#[test]
fn buy_shows_its_six_rows_with_no_row_for_a_payment_slot() {
    let (_folder, mut bb) = with_the_slot_lot();
    add_onboarded(&mut bb, p1(WREN, "Wren", "4%"));
    reply(&mut bb, WREN, "buy");
    assert_eq!(reply(&mut bb, WREN, "1").as_deref(), Some(BUY));
}

#[test]
fn an_amount_that_is_no_free_payment_slot_opens_no_sale_and_lists_the_free_ones() {
    let (_folder, mut bb) = with_the_slot_lot();
    add_onboarded(&mut bb, p1(WREN, "Wren", "4%"));
    reply(&mut bb, WREN, "buy");
    reply(&mut bb, WREN, "1");
    assert_eq!(
        (reply(&mut bb, WREN, "1").as_deref(), open_sales(&bb)),
        (Some(NO_FREE_PAYMENT_SLOT), vec![])
    );
}

#[test]
fn change_amount_below_the_free_payment_slots_prompts_for_another_amount() {
    let (_folder, mut bb) = with_the_slot_lot();
    add_onboarded(&mut bb, p1(WREN, "Wren", "4%"));
    for text in ["buy", "1", "1"] {
        reply(&mut bb, WREN, text);
    }
    assert_eq!(
        reply(&mut bb, WREN, "2").as_deref(),
        Some("Enter the amount, like 10,000.\n0. Go back")
    );
}

#[test]
fn the_fiat_of_a_free_payment_slot_shows_its_price_and_confirm() {
    let (_folder, mut bb) = with_the_slot_lot();
    add_onboarded(&mut bb, p1(WREN, "Wren", "4%"));
    for text in ["buy", "1", "5"] {
        reply(&mut bb, WREN, text);
    }
    assert_eq!(
        reply(&mut bb, WREN, "46480").as_deref(),
        Some(PRICE_OF_46480)
    );
}

#[test]
fn the_pay_screen_shows_the_payment_slot_s_fiat_account_and_fiat() {
    let (_folder, mut bb) = with_the_slot_lot();
    assert_eq!(buys(&mut bb, WREN, "Wren", "4%", "46480"), PAY_46480);
}

#[test]
fn the_i_ve_paid_notice_names_the_payment_slot_s_fiat_account() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_46480();
    p2(&mut bb, "menu");
    let mut sends = sends(&mut bb, WREN, "1").into_iter();
    let notice = sends.find(|(to, _)| to == P2).map(|(_, notice)| notice);
    assert_eq!(
        notice.as_deref(),
        Some(
            "Wren marked I've paid on a sale of Rs. 46,480. Check p2-upi1@fixture, then confirm the fiat in Open sales."
        )
    );
}

#[test]
fn open_sales_shows_the_payment_slot_s_fiat_account_above_confirm_fiat() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_46480();
    let sale = p2_sends_all(&mut bb, "menu 1 1").unwrap();
    let above_confirm_fiat = sale.split("\n1. Confirm fiat").next().unwrap();
    assert_eq!(
        above_confirm_fiat.lines().last(),
        Some("Fiat account: p2-upi1@fixture")
    );
}

#[test]
fn a_digit_that_is_no_row_repeats_the_slot_lot_s_offer_and_any_other_text_gets_no_reply() {
    let (_folder, mut bb) = with_offers_sent(&[46_480, 33_520]);
    assert_eq!(
        (
            reply(&mut bb, WREN, "3").as_deref(),
            reply(&mut bb, WREN, "hello")
        ),
        (Some(OFFER), None)
    );
}

#[test]
fn zero_on_the_address_prompt_of_a_payment_slot_returns_to_the_offer() {
    let (_folder, mut bb) = with_offers_sent(&[46_480, 33_520]);
    walk(&mut bb, WREN, &[("2", ADDRESS_PROMPT), ("0", OFFER)]);
}

#[test]
fn the_address_opens_a_sale_on_the_payment_slot_whose_row_the_p1_sent() {
    let (_folder, mut bb) = with_offers_sent(&[46_480, 33_520]);
    walk(
        &mut bb,
        WREN,
        &[("2", ADDRESS_PROMPT), (ADDRESS, PAY_33520)],
    );
    assert_eq!(open_sales(&bb), [(UPI2, 33_520)]);
}

#[test]
fn ten_accepts_the_tenth_payment_slot() {
    let (_folder, mut bb) = with_offers_sent(&[8_000; 10]);
    reply(&mut bb, WREN, "10");
    reply(&mut bb, WREN, ADDRESS);
    assert_eq!(open_sales(&bb), [(FiatAccountId(9), 8_000)]);
}

#[test]
fn one_on_the_offer_whose_payment_slot_is_taken_says_so_asks_for_no_address_and_leaves_the_offer() {
    let (_folder, mut bb) = with_offers_sent(&[46_480, 33_520]);
    reply(&mut bb, CID, "1");
    reply(&mut bb, CID, ADDRESS);
    let taken = format!("That payment slot is taken.\n{OFFER}");
    walk(&mut bb, WREN, &[("1", &taken), ("3", OFFER)]);
    assert_eq!(open_sales(&bb), [(FiatAccountId(0), 46_480)]);
}

#[test]
fn the_address_for_a_payment_slot_taken_meanwhile_gets_that_reply_and_opens_no_sale() {
    let (_folder, mut bb) = with_offers_sent(&[46_480, 33_520]);
    reply(&mut bb, WREN, "1");
    reply(&mut bb, CID, "1");
    reply(&mut bb, CID, ADDRESS);
    assert_eq!(
        (reply(&mut bb, WREN, ADDRESS), open_sales(&bb)),
        (
            Some(format!("That payment slot is taken.\n{OFFER}")),
            vec![(FiatAccountId(0), 46_480)]
        )
    );
}

#[test]
fn an_external_sale_asks_which_payment_slot_after_send_later() {
    let (_folder, mut bb) = with_the_slot_lot();
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER).as_deref(),
        Some(WHICH_PAYMENT_SLOT_MENU)
    );
}

#[test]
fn an_external_sale_asks_which_payment_slot_after_the_recipient() {
    let (_folder, mut bb) = with_the_slot_lot();
    p2_sends_all(&mut bb, TO_THE_RECIPIENT_PROMPT);
    assert_eq!(
        p2(&mut bb, RECIPIENT).as_deref(),
        Some(WHICH_PAYMENT_SLOT_MENU)
    );
}

#[test]
fn bank_details_on_two_lines_take_one_row_of_the_payment_slot_menu_and_show_as_typed_on_the_confirm()
 {
    let slots = [
        ("1. A/C: 000000000001\n2. IFSC: FIXT0000001", 33_520),
        ("p2-upi2@fixture", 46_480),
    ];
    let slots = slots.map(|(name, fiat)| PaymentSlot {
        name: name.to_owned(),
        fiat: fiat.into(),
    });
    let (_folder, mut bb) = with_lot(Recorded {
        fiat_accounts: FiatAccounts::PaymentSlots(OneOrMore::new(slots.into()).unwrap()),
        ..slot_lot(&[33_520, 46_480])
    });
    p2_sends_all(&mut bb, "menu 3 2 1 419000 33520 2");
    walk(
        &mut bb,
        P2,
        &[
            (
                "2",
                "\
Which payment slot?
1. 1. A/C: 000000000001 2. IFSC: FIXT0000001, Rs. 33,520: free
2. p2-upi2@fixture, Rs. 46,480: free
0. Go back",
            ),
            (
                "1",
                "\
Confirm this external sale on lot 1.
Sats: 419,000
Fiat: Rs. 33,520
Price: Rs. 80,00,000 per bitcoin
No note
Send later
Payment slot: 1. A/C: 000000000001
2. IFSC: FIXT0000001, Rs. 33,520
1. Confirm
0. Go back",
            ),
        ],
    );
}

#[test]
fn text_that_is_no_row_s_number_repeats_the_which_payment_slot_menu() {
    let (_folder, mut bb) = with_the_slot_lot();
    p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER);
    for text in ["3", "abc", "2,"] {
        let reply = p2(&mut bb, text);
        assert_eq!(reply.as_deref(), Some(WHICH_PAYMENT_SLOT_MENU), "{text}");
    }
}

#[test]
fn the_payment_slot_p2_picks_is_on_the_external_sale_s_confirm() {
    let (_folder, mut bb) = with_the_slot_lot();
    p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER);
    assert_eq!(
        p2(&mut bb, "2").as_deref(),
        Some(EXTERNAL_SALE_CONFIRM_ON_UPI2)
    );
}

#[test]
fn zero_goes_back_from_the_confirm_through_the_which_payment_slot_menu() {
    for (to_the_menu, before) in [
        (TO_THE_PAYMENT_SLOT_MENU_SEND_LATER.to_owned(), SEND_MENU),
        (
            format!("{TO_THE_RECIPIENT_PROMPT} {RECIPIENT}"),
            RECIPIENT_PROMPT,
        ),
    ] {
        let (_folder, mut bb) = with_the_slot_lot();
        p2_sends_all(&mut bb, &to_the_menu);
        p2(&mut bb, "2");
        walk(
            &mut bb,
            P2,
            &[("0", WHICH_PAYMENT_SLOT_MENU), ("0", before)],
        );
    }
}

#[test]
fn confirm_records_the_external_sale_on_the_payment_slot_p2_picked() {
    let (_folder, mut bb) = with_the_slot_lot();
    p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER);
    p2_sends_all(&mut bb, "2 1");
    assert_eq!(external_sales(&bb), [(UPI2, 33_520.into(), 419_000, false)]);
}

#[test]
fn a_payment_slot_of_another_fiat_repeats_the_menu_with_its_line() {
    let (_folder, mut bb) = with_the_slot_lot();
    p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER);
    assert_eq!(
        p2(&mut bb, "1"),
        Some(format!(
            "The fiat or the sats do not fit.\n\
             p2-upi1@fixture, Rs. 46,480: free\n\
             {WHICH_PAYMENT_SLOT_MENU}"
        ))
    );
}

#[test]
fn a_taken_payment_slot_keeps_its_row_and_repeats_the_menu_with_its_line() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_46480();
    let menu = WHICH_PAYMENT_SLOT_MENU.replace("46,480: free", "46,480: taken");
    assert_eq!(
        (
            p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER),
            p2(&mut bb, "1")
        ),
        (
            Some(menu.clone()),
            Some(format!(
                "The fiat or the sats do not fit.\n\
                 p2-upi1@fixture, Rs. 46,480: taken\n\
                 {menu}"
            ))
        )
    );
}

#[test]
fn the_fiat_prompt_repeats_on_fiat_that_no_payment_slot_takes_and_lists_them() {
    let (_folder, mut bb) = with_the_slot_lot();
    assert_eq!(
        p2_sends_all(&mut bb, "menu 3 2 1 412500 33000"),
        Some(format!(
            "The fiat or the sats do not fit.\n\
             Current: 1,066,666 sats left, Rs. 80,000 to recover\n\
             Payment slots:\n\
             p2-upi1@fixture, Rs. 46,480: free\n\
             p2-upi2@fixture, Rs. 33,520: free\n\
             {FIAT_PROMPT}"
        ))
    );
}

#[test]
fn confirm_after_a_sale_took_the_payment_slot_records_nothing_and_repeats_the_fiat_prompt() {
    let (_folder, mut bb) = with_the_slot_lot();
    p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER);
    p2(&mut bb, "2");
    buys(&mut bb, CID, "West", "5%", "33520");
    let reply = p2(&mut bb, "1");
    assert_eq!(
        (reply, external_sales(&bb)),
        (
            Some(format!(
                "The fiat or the sats do not fit.\n\
                 Current: 666,666 sats left, Rs. 46,480 to recover\n\
                 Payment slots:\n\
                 p2-upi1@fixture, Rs. 46,480: free\n\
                 p2-upi2@fixture, Rs. 33,520: taken\n\
                 {FIAT_PROMPT}"
            )),
            vec![]
        )
    );
}

#[test]
fn an_external_sale_on_a_lot_with_one_payment_slot_shows_the_confirm_without_it() {
    let one_payment_slot = Recorded {
        net_sats: 446_933.into(),
        purchase_cost: 33_520.into(),
        ..slot_lot(&[33_520])
    };
    let (_folder, mut bb) = with_lot(one_payment_slot);
    let payment_slot = "Payment slot: p2-upi2@fixture, Rs. 33,520\n";
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_PAYMENT_SLOT_MENU_SEND_LATER),
        Some(EXTERNAL_SALE_CONFIRM_ON_UPI2.replace(payment_slot, ""))
    );
}

#[test]
fn a_restart_before_every_message_of_record_a_slot_lot_and_open_a_lot_changes_no_reply() {
    let folder = Folder::fresh();
    p2_sends_all(&mut open(&folder), TO_THE_BASE_PRICE_PROMPT);
    walk_with_restarts(
        &folder,
        P2,
        &[
            ("8000000", HOW_PAID_MENU),
            ("4", FIAT_ACCOUNT_PROMPT),
            ("p2-upi1@fixture", SLOT_PROMPT_80000_LEFT),
            ("46480", FIAT_ACCOUNT_PROMPT),
            ("p2-upi2@fixture", SLOT_PROMPT_33520_LEFT),
            ("33520", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM),
            ("1", LOT_1_RECORDED),
            ("2", LOT_SCREEN),
        ],
    );
}

#[test]
fn a_restart_before_every_message_of_an_external_sale_on_a_payment_slot_changes_no_reply() {
    let send_later = [
        ("2", WHICH_PAYMENT_SLOT_MENU),
        ("2", EXTERNAL_SALE_CONFIRM_ON_UPI2),
    ];
    let send_now = [
        ("1", RECIPIENT_PROMPT),
        (RECIPIENT, WHICH_PAYMENT_SLOT_MENU),
        ("2", SEND_NOW_CONFIRM_ON_UPI2),
    ];
    for (to_the_confirm, now) in [(&send_later[..], false), (&send_now[..], true)] {
        let (folder, mut bb) = with_the_slot_lot();
        p2_sends_all(&mut bb, TO_THE_LOTS_SCREEN);
        drop(bb);
        walk_with_restarts(
            &folder,
            P2,
            &[
                ("1", SATS_PROMPT),
                ("419000", FIAT_PROMPT),
                ("33520", NOTE_MENU),
                ("2", SEND_MENU),
            ],
        );
        walk_with_restarts(&folder, P2, to_the_confirm);
        let mut bb = open(&folder);
        p2(&mut bb, "1");
        assert_eq!(external_sales(&bb), [(UPI2, 33_520.into(), 419_000, now)]);
    }
}

#[test]
fn a_restart_before_every_message_from_the_slot_lot_s_offer_to_the_pay_screen_changes_no_reply() {
    let (folder, bb) = with_offers_sent(&[46_480, 33_520]);
    drop(bb);
    walk_with_restarts(
        &folder,
        WREN,
        &[("2", ADDRESS_PROMPT), (ADDRESS, PAY_33520)],
    );
}

#[test]
fn a_restart_at_the_reply_that_the_amount_is_no_free_payment_slot_keeps_it() {
    let (folder, mut bb) = with_the_slot_lot();
    add_onboarded(&mut bb, p1(WREN, "Wren", "4%"));
    for text in ["buy", "1", "1"] {
        reply(&mut bb, WREN, text);
    }
    drop(bb);
    walk_with_restarts(&folder, WREN, &[("9", NO_FREE_PAYMENT_SLOT)]);
}
