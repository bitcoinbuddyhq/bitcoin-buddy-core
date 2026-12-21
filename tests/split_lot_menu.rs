mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{CappedAccount, FiatAccountId, FiatAccounts, OneOrMore};
use bitcoin_buddy::domain::lot::{CustodyMode, LotSale, Offering, Recorded, Sending, Time};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::{Message, NewP1, Sender, SignalNumber};
use onboarded::add_onboarded;
use sends::answer_sends_with_recipients;
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const HOW_PAID_MENU: &str = "\
4/7 How is this lot paid?
1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back";

const BASE_PRICE_PROMPT: &str = "3/7 Enter the base price per bitcoin, like 95,00,000.\n0. Go back";
const FIAT_ACCOUNT_PROMPT: &str = "4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.\n0. Go back";
const CAP_PROMPT_80000_LEFT: &str = "4/7 Enter the most this fiat account takes, like 40,000. Rs. 80,000 left to place.\n0. Go back";
const CAP_PROMPT_40000_LEFT: &str = "4/7 Enter the most this fiat account takes, like 40,000. Rs. 40,000 left to place.\n0. Go back";

const ANOTHER_FIAT_ACCOUNT_MENU: &str = "\
4/7 Add another fiat account?
1. Yes
2. No
0. Go back";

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

const CONFIRM_WITH_NO_CAPS: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat accounts:
p2-upi1@fixture
p2-upi2@fixture
Not offered
No comment
1. Confirm
0. Go back";

const CONFIRM_WITH_CAPS: &str = "\
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat accounts:
p2-upi1@fixture, up to Rs. 40,000
p2-upi2@fixture, up to Rs. 40,000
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

const LOT_WITH_CAPS_SCREEN: &str = "\
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat accounts:
p2-upi1@fixture: Rs. 40,000 left of Rs. 40,000
p2-upi2@fixture: Rs. 40,000 left of Rs. 40,000

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

const LOT_WITH_CAPS_SCREEN_WITH_THE_P1_S_SALE_OF_40000: &str = "\
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 584,739 sats left, Rs. 40,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat accounts:
p2-upi1@fixture: Rs. 0 left of Rs. 40,000
p2-upi2@fixture: Rs. 40,000 left of Rs. 40,000

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back";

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

const WHICH_FIAT_ACCOUNT_MENU: &str = "\
Which fiat account?
1. p2-upi1@fixture
2. p2-upi2@fixture
0. Go back";

const EXTERNAL_SALE_CONFIRM_ON_UPI2: &str = "\
Confirm this external sale on lot 1.
Sats: 81,000
Fiat: Rs. 6,480
Price: Rs. 80,00,000 per bitcoin
No note
Send later
Fiat account: p2-upi2@fixture
1. Confirm
0. Go back";

const SEND_NOW_CONFIRM_ON_UPI2: &str = "\
Confirm this external sale on lot 1.
Sats: 81,000
Fiat: Rs. 6,480
Price: Rs. 80,00,000 per bitcoin
No note
Send now
Recipient: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq
Fiat account: p2-upi2@fixture
1. Confirm
0. Go back";

const TO_THE_BASE_PRICE_PROMPT: &str = "menu 3 1 1066666 7500000";
const TO_THE_HOW_PAID_MENU: &str = "menu 3 1 1066666 7500000 8000000";
const TO_THE_OFFERED_MENU_WITH_NO_CAPS: &str =
    "menu 3 1 1066666 7500000 8000000 2 p2-upi1@fixture 1 p2-upi2@fixture 2";
const TO_THE_FIRST_CAP_PROMPT: &str = "menu 3 1 1066666 7500000 8000000 3 p2-upi1@fixture";
const TO_THE_SECOND_CAP_PROMPT: &str =
    "menu 3 1 1066666 7500000 8000000 3 p2-upi1@fixture 40000 p2-upi2@fixture";
const TO_THE_OFFERED_MENU_WITH_CAPS: &str =
    "menu 3 1 1066666 7500000 8000000 3 p2-upi1@fixture 40000 p2-upi2@fixture 40000";
const TO_THE_LOTS_SCREEN: &str = "menu 3 2";
const TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER: &str = "menu 3 2 1 81000 6480 2 2";
const TO_THE_RECIPIENT_PROMPT: &str = "menu 3 2 1 81000 6480 2 1";

fn p1(signal_number: &str, nickname: &str, base_premium: &str) -> NewP1 {
    NewP1 {
        signal_number: signal_number.parse().unwrap(),
        display_name: nickname.to_owned(),
        nickname: nickname.to_owned(),
        base_premium: base_premium.parse().unwrap(),
        introduction: None,
        default_trade_amount: 33_520.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn no_caps() -> FiatAccounts {
    let names = ["p2-upi1@fixture", "p2-upi2@fixture"];
    FiatAccounts::Uncapped(OneOrMore::new(names.map(str::to_owned).into()).unwrap())
}

fn caps(caps: &[(&str, u64)]) -> FiatAccounts {
    let accounts = caps.iter().map(|(name, cap)| CappedAccount {
        name: (*name).to_owned(),
        cap: (*cap).into(),
    });
    FiatAccounts::Capped(OneOrMore::new(accounts.collect()).unwrap())
}

fn caps_of_40000() -> FiatAccounts {
    caps(&[("p2-upi1@fixture", 40_000), ("p2-upi2@fixture", 40_000)])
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

fn walk(bb: &mut Bb, steps: &[(&str, &str)]) {
    for (nth, (message, expected)) in steps.iter().enumerate() {
        let got = p2(bb, message);
        assert_eq!(got.as_deref(), Some(*expected), "step {nth}, `{message}`");
    }
}

fn walk_with_restarts(folder: &Folder, steps: &[(&str, &str)]) {
    for step in steps {
        walk(&mut open(folder), &[*step]);
    }
}

fn not_accepted(prompt: &str) -> String {
    format!("That was not accepted.\n{prompt}")
}

fn with_lot(fiat_accounts: FiatAccounts) -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    record(&mut bb, fiat_accounts);
    (folder, bb)
}

fn record(bb: &mut Bb, fiat_accounts: FiatAccounts) {
    let recorded = Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts,
        offering: Offering::NotOffered,
        comment: None,
    };
    bb.record_lot(recorded, Time(0)).unwrap().unwrap();
}

fn buys(bb: &mut Bb, signal_number: &str, nickname: &str, premium: &str, fiat: &str) -> String {
    add_onboarded(bb, p1(signal_number, nickname, premium));
    let texts = ["buy", "1", "5", fiat, "1", ADDRESS];
    let replies = texts.map(|text| reply(bb, signal_number, text));
    replies.into_iter().next_back().flatten().unwrap()
}

fn with_the_p1_s_open_sale_of_40000() -> (Folder, Bb) {
    let (folder, mut bb) = with_lot(caps_of_40000());
    buys(&mut bb, WREN, "Wren", "4%", "40000");
    (folder, bb)
}

fn recorded_fiat_accounts(bb: &Bb) -> Vec<FiatAccounts> {
    let lots = bb.lots().unwrap();
    let accounts = lots
        .iter()
        .map(|(_, lot)| lot.recorded().fiat_accounts.clone());
    accounts.collect()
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
fn the_base_price_shows_the_how_paid_menu() {
    let (_folder, mut bb) = p2_at(TO_THE_BASE_PRICE_PROMPT);
    assert_eq!(p2(&mut bb, "8000000").as_deref(), Some(HOW_PAID_MENU));
}

#[test]
fn another_digit_repeats_the_how_paid_menu() {
    let (_folder, mut bb) = p2_at(TO_THE_HOW_PAID_MENU);
    assert_eq!(p2(&mut bb, "9").as_deref(), Some(HOW_PAID_MENU));
}

#[test]
fn split_asks_for_each_fiat_account_until_no_then_shows_the_offered_menu_and_the_confirm() {
    let (_folder, mut bb) = p2_at(TO_THE_HOW_PAID_MENU);
    walk(
        &mut bb,
        &[
            ("2", FIAT_ACCOUNT_PROMPT),
            ("p2-upi1@fixture", ANOTHER_FIAT_ACCOUNT_MENU),
            ("1", FIAT_ACCOUNT_PROMPT),
            ("p2-upi2@fixture", ANOTHER_FIAT_ACCOUNT_MENU),
            ("2", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM_WITH_NO_CAPS),
        ],
    );
}

#[test]
fn another_digit_repeats_the_add_another_menu() {
    let (_folder, mut bb) = p2_at("menu 3 1 1066666 7500000 8000000 2 p2-upi1@fixture");
    assert_eq!(p2(&mut bb, "9").as_deref(), Some(ANOTHER_FIAT_ACCOUNT_MENU));
}

#[test]
fn split_records_the_lot_with_its_fiat_accounts_and_no_caps() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU_WITH_NO_CAPS);
    p2_sends_all(&mut bb, "2 2 1");
    assert_eq!(recorded_fiat_accounts(&bb), [no_caps()]);
}

#[test]
fn the_screen_of_a_lot_with_several_uncapped_fiat_accounts_lists_them() {
    let (_folder, mut bb) = with_lot(no_caps());
    let two = "Fiat accounts:\np2-upi1@fixture\np2-upi2@fixture\n";
    let caps = "Fiat accounts:\np2-upi1@fixture: Rs. 40,000 left of Rs. 40,000\np2-upi2@fixture: Rs. 40,000 left of Rs. 40,000\n";
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_LOTS_SCREEN),
        Some(LOT_WITH_CAPS_SCREEN.replace(caps, two))
    );
}

#[test]
fn split_with_one_fiat_account_shows_it_on_the_confirm_as_one_fiat_account() {
    let (_folder, mut bb) = p2_at("menu 3 1 1066666 7500000 8000000 2 p2-upi1@fixture 2");
    let two = "Fiat accounts:\np2-upi1@fixture\np2-upi2@fixture\n";
    assert_eq!(
        p2_sends_all(&mut bb, "2 2"),
        Some(CONFIRM_WITH_NO_CAPS.replace(two, "Fiat account: p2-upi1@fixture\n"))
    );
}

#[test]
fn caps_ask_for_each_fiat_account_and_its_cap_until_nothing_is_left_to_place() {
    let (_folder, mut bb) = p2_at(TO_THE_HOW_PAID_MENU);
    walk(
        &mut bb,
        &[
            ("3", FIAT_ACCOUNT_PROMPT),
            ("p2-upi1@fixture", CAP_PROMPT_80000_LEFT),
            ("40000", FIAT_ACCOUNT_PROMPT),
            ("p2-upi2@fixture", CAP_PROMPT_40000_LEFT),
            ("40000", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM_WITH_CAPS),
        ],
    );
}

#[test]
fn the_first_cap_prompt_repeats_on_a_cap_it_refuses() {
    let (_folder, mut bb) = p2_at(TO_THE_FIRST_CAP_PROMPT);
    let repeats = not_accepted(CAP_PROMPT_80000_LEFT);
    for refused in ["999", "79500", "80001", "abc"] {
        assert_eq!(p2(&mut bb, refused).as_ref(), Some(&repeats), "{refused}");
    }
}

#[test]
fn the_second_cap_prompt_repeats_on_a_cap_it_refuses() {
    let (_folder, mut bb) = p2_at(TO_THE_SECOND_CAP_PROMPT);
    let repeats = not_accepted(CAP_PROMPT_40000_LEFT);
    for refused in ["39999", "40001"] {
        assert_eq!(p2(&mut bb, refused).as_ref(), Some(&repeats), "{refused}");
    }
}

#[test]
fn a_cap_that_leaves_exactly_the_default_minimum_buy_prompts_for_the_next_fiat_account() {
    let (_folder, mut bb) = p2_at(TO_THE_FIRST_CAP_PROMPT);
    assert_eq!(p2(&mut bb, "79000").as_deref(), Some(FIAT_ACCOUNT_PROMPT));
}

#[test]
fn one_cap_of_the_whole_purchase_cost_shows_the_offered_menu() {
    let (_folder, mut bb) = p2_at(TO_THE_FIRST_CAP_PROMPT);
    assert_eq!(p2(&mut bb, "80000").as_deref(), Some(OFFERED_MENU));
}

#[test]
fn an_empty_fiat_account_repeats_the_prompt_on_each_path() {
    for path in ["2", "3"] {
        let (_folder, mut bb) = p2_at(TO_THE_HOW_PAID_MENU);
        p2(&mut bb, path);
        let repeats = not_accepted(FIAT_ACCOUNT_PROMPT);
        assert_eq!(p2(&mut bb, "   "), Some(repeats), "{path}");
    }
}

#[test]
fn caps_record_the_lot_with_its_caps() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU_WITH_CAPS);
    let reply = p2_sends_all(&mut bb, "2 2 1");
    assert_eq!(
        (reply.as_deref(), recorded_fiat_accounts(&bb)),
        (Some(LOT_1_RECORDED), vec![caps_of_40000()])
    );
}

#[test]
fn zero_goes_back_along_the_split_path() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU_WITH_NO_CAPS);
    walk(
        &mut bb,
        &[
            ("0", ANOTHER_FIAT_ACCOUNT_MENU),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", ANOTHER_FIAT_ACCOUNT_MENU),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", HOW_PAID_MENU),
            ("0", BASE_PRICE_PROMPT),
        ],
    );
}

#[test]
fn zero_goes_back_along_the_split_path_of_one_fiat_account() {
    let (_folder, mut bb) = p2_at("menu 3 1 1066666 7500000 8000000 2 p2-upi1@fixture 2");
    assert_eq!(p2(&mut bb, "0").as_deref(), Some(ANOTHER_FIAT_ACCOUNT_MENU));
}

#[test]
fn zero_goes_back_along_the_path_with_caps() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU_WITH_CAPS);
    walk(
        &mut bb,
        &[
            ("0", CAP_PROMPT_40000_LEFT),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", CAP_PROMPT_80000_LEFT),
            ("0", FIAT_ACCOUNT_PROMPT),
            ("0", HOW_PAID_MENU),
        ],
    );
}

#[test]
fn back_on_the_split_path_keeps_the_fiat_accounts_entered_before() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU_WITH_NO_CAPS);
    let confirm = p2_sends_all(&mut bb, "0 0 p2-upi3@fixture 2 2 2");
    assert_eq!(
        confirm,
        Some(CONFIRM_WITH_NO_CAPS.replace("p2-upi2@fixture", "p2-upi3@fixture"))
    );
}

#[test]
fn back_on_the_path_with_caps_keeps_the_fiat_accounts_and_the_caps_entered_before() {
    let (_folder, mut bb) = p2_at(TO_THE_OFFERED_MENU_WITH_CAPS);
    let confirm = p2_sends_all(&mut bb, "0 40000 2 2");
    assert_eq!(confirm.as_deref(), Some(CONFIRM_WITH_CAPS));
}

#[test]
fn the_screen_of_the_lot_with_caps_shows_the_cap_left_on_each_fiat_account() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_LOTS_SCREEN).as_deref(),
        Some(LOT_WITH_CAPS_SCREEN_WITH_THE_P1_S_SALE_OF_40000)
    );
}

#[test]
fn the_p1_s_pay_screen_shows_upi1_and_the_p1c_s_then_shows_upi2() {
    let (_folder, mut bb) = with_lot(caps_of_40000());
    let pay_screens = [
        buys(&mut bb, WREN, "Wren", "4%", "40000"),
        buys(&mut bb, CID, "West", "5%", "33520"),
    ];
    assert_eq!(
        pay_screens,
        [
            "Pay Rs. 40,000 to p2-upi1@fixture.\n1. I've paid\n2. Cancel",
            "Pay Rs. 33,520 to p2-upi2@fixture.\n1. I've paid\n2. Cancel",
        ]
    );
}

#[test]
fn the_i_ve_paid_notice_names_the_sale_s_fiat_account() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    buys(&mut bb, CID, "West", "5%", "33520");
    p2(&mut bb, "menu");
    let notices = [WREN, CID].map(|p1| {
        let sends = sends(&mut bb, p1, "1").into_iter();
        let mut to_p2 = sends.filter(|(to, _)| to == P2);
        to_p2.next().map(|(_, notice)| notice)
    });
    assert_eq!(
        notices.each_ref().map(Option::as_deref),
        [
            Some(
                "Wren marked I've paid on a sale of Rs. 40,000. Check p2-upi1@fixture, then confirm the fiat in Open sales."
            ),
            Some(
                "West marked I've paid on a sale of Rs. 33,520. Check p2-upi2@fixture, then confirm the fiat in Open sales."
            ),
        ]
    );
}

#[test]
fn open_sales_shows_each_sale_s_fiat_account_above_confirm_fiat() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    buys(&mut bb, CID, "West", "5%", "33520");
    let sales = ["menu 1 1", "menu 1 2"].map(|texts| p2_sends_all(&mut bb, texts).unwrap());
    let fiat_accounts = sales.each_ref().map(|sale| {
        let above_confirm_fiat = sale.split("\n1. Confirm fiat").next().unwrap();
        above_confirm_fiat.lines().last().unwrap()
    });
    assert_eq!(
        fiat_accounts,
        [
            "Fiat account: p2-upi1@fixture",
            "Fiat account: p2-upi2@fixture"
        ]
    );
}

#[test]
fn an_external_sale_asks_which_fiat_account_after_send_later() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER).as_deref(),
        Some(WHICH_FIAT_ACCOUNT_MENU)
    );
}

#[test]
fn an_external_sale_asks_which_fiat_account_after_the_recipient() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_RECIPIENT_PROMPT);
    assert_eq!(
        p2(&mut bb, RECIPIENT).as_deref(),
        Some(WHICH_FIAT_ACCOUNT_MENU)
    );
}

#[test]
fn an_external_sale_on_a_lot_with_no_caps_asks_which_fiat_account() {
    let (_folder, mut bb) = with_lot(no_caps());
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER).as_deref(),
        Some(WHICH_FIAT_ACCOUNT_MENU)
    );
}

#[test]
fn an_external_sale_on_a_lot_with_one_capped_fiat_account_shows_the_confirm_without_it() {
    let (_folder, mut bb) = with_lot(caps(&[("p2-upi1@fixture", 80_000)]));
    let fiat_account = "Fiat account: p2-upi2@fixture\n";
    assert_eq!(
        p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER),
        Some(EXTERNAL_SALE_CONFIRM_ON_UPI2.replace(fiat_account, ""))
    );
}

#[test]
fn the_fiat_account_p2_picks_is_on_the_external_sale_s_confirm() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER);
    assert_eq!(
        p2(&mut bb, "2").as_deref(),
        Some(EXTERNAL_SALE_CONFIRM_ON_UPI2)
    );
}

#[test]
fn confirm_records_the_external_sale_on_the_fiat_account_p2_picked() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER);
    p2_sends_all(&mut bb, "2 1");
    assert_eq!(
        external_sales(&bb),
        [(FiatAccountId(1), 6_480.into(), 81_000, false)]
    );
}

#[test]
fn a_fiat_account_with_less_cap_left_than_the_fiat_repeats_the_menu_with_its_line() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER);
    assert_eq!(
        p2(&mut bb, "1"),
        Some(format!(
            "The fiat or the sats do not fit.\n\
             p2-upi1@fixture: Rs. 0 left of Rs. 40,000\n\
             {WHICH_FIAT_ACCOUNT_MENU}"
        ))
    );
}

#[test]
fn bank_details_on_two_lines_take_one_row_of_the_fiat_account_menu_and_show_as_typed_on_the_confirm()
 {
    let names = [
        "1. A/C: 000000000001\n2. IFSC: FIXT0000001",
        "p2-upi2@fixture",
    ];
    let names = OneOrMore::new(names.map(str::to_owned).into()).unwrap();
    let (_folder, mut bb) = with_lot(FiatAccounts::Uncapped(names));
    p2_sends_all(&mut bb, "menu 3 2 1 81000 6480 2");
    walk(
        &mut bb,
        &[
            (
                "2",
                "\
Which fiat account?
1. 1. A/C: 000000000001 2. IFSC: FIXT0000001
2. p2-upi2@fixture
0. Go back",
            ),
            (
                "1",
                "\
Confirm this external sale on lot 1.
Sats: 81,000
Fiat: Rs. 6,480
Price: Rs. 80,00,000 per bitcoin
No note
Send later
Fiat account: 1. A/C: 000000000001
2. IFSC: FIXT0000001
1. Confirm
0. Go back",
            ),
        ],
    );
}

#[test]
fn bank_details_with_any_line_break_take_one_row_of_the_fiat_account_menu() {
    for line_break in [
        "\r\n", "\r", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        let names = vec![
            format!("1. A/C: 000000000001{line_break}2. IFSC: FIXT0000001"),
            "p2-upi2@fixture".to_owned(),
        ];
        let (_folder, mut bb) = with_lot(FiatAccounts::Uncapped(OneOrMore::new(names).unwrap()));
        assert_eq!(
            p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER).as_deref(),
            Some(
                "\
Which fiat account?
1. 1. A/C: 000000000001 2. IFSC: FIXT0000001
2. p2-upi2@fixture
0. Go back"
            ),
            "{line_break:?}"
        );
    }
}

#[test]
fn text_that_is_no_row_s_number_repeats_the_which_fiat_account_menu() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER);
    for text in ["3", "abc", "2,"] {
        let reply = p2(&mut bb, text);
        assert_eq!(reply.as_deref(), Some(WHICH_FIAT_ACCOUNT_MENU), "{text}");
    }
}

#[test]
fn zero_goes_back_from_the_confirm_of_a_send_later_external_sale_through_the_fiat_account_menu() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER);
    p2(&mut bb, "2");
    walk(&mut bb, &[("0", WHICH_FIAT_ACCOUNT_MENU), ("0", SEND_MENU)]);
}

#[test]
fn zero_goes_back_from_the_confirm_of_a_send_now_external_sale_through_the_fiat_account_menu() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    p2_sends_all(&mut bb, TO_THE_RECIPIENT_PROMPT);
    p2(&mut bb, RECIPIENT);
    p2(&mut bb, "2");
    walk(
        &mut bb,
        &[("0", WHICH_FIAT_ACCOUNT_MENU), ("0", RECIPIENT_PROMPT)],
    );
}

#[test]
fn the_fiat_prompt_takes_fiat_that_one_fiat_account_takes() {
    let (_folder, mut bb) = with_the_p1_s_open_sale_of_40000();
    assert_eq!(
        p2_sends_all(&mut bb, "menu 3 2 1 500000 40000").as_deref(),
        Some(NOTE_MENU)
    );
}

#[test]
fn the_fiat_prompt_repeats_on_fiat_above_every_cap_left() {
    let (_folder, mut bb) = with_lot(caps_of_40000());
    assert_eq!(
        p2_sends_all(&mut bb, "menu 3 2 1 500013 40001"),
        Some(format!(
            "The fiat or the sats do not fit.\n\
             Current: 1,066,666 sats left, Rs. 80,000 to recover\n\
             {FIAT_PROMPT}"
        ))
    );
}

#[test]
fn confirm_after_a_sale_took_the_fiat_account_s_cap_left_repeats_the_fiat_prompt() {
    let (_folder, mut bb) = with_lot(caps_of_40000());
    p2_sends_all(&mut bb, TO_THE_FIAT_ACCOUNT_MENU_SEND_LATER);
    p2(&mut bb, "1");
    buys(&mut bb, WREN, "Wren", "4%", "40000");
    let reply = p2(&mut bb, "1");
    assert_eq!(
        (reply, external_sales(&bb)),
        (
            Some(format!(
                "The fiat or the sats do not fit.\n\
                 Current: 584,739 sats left, Rs. 40,000 to recover\n\
                 {FIAT_PROMPT}"
            )),
            vec![]
        )
    );
}

#[test]
fn a_restart_before_every_message_of_record_a_lot_with_caps_and_open_a_lot_changes_no_reply() {
    let folder = Folder::fresh();
    p2_sends_all(&mut open(&folder), TO_THE_BASE_PRICE_PROMPT);
    walk_with_restarts(
        &folder,
        &[
            ("8000000", HOW_PAID_MENU),
            ("3", FIAT_ACCOUNT_PROMPT),
            ("p2-upi1@fixture", CAP_PROMPT_80000_LEFT),
            ("40000", FIAT_ACCOUNT_PROMPT),
            ("p2-upi2@fixture", CAP_PROMPT_40000_LEFT),
            ("40000", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM_WITH_CAPS),
            ("1", LOT_1_RECORDED),
            ("2", LOT_WITH_CAPS_SCREEN),
        ],
    );
}

#[test]
fn a_restart_before_every_message_of_record_a_split_lot_with_no_caps_changes_no_reply() {
    let folder = Folder::fresh();
    p2_sends_all(&mut open(&folder), TO_THE_BASE_PRICE_PROMPT);
    walk_with_restarts(
        &folder,
        &[
            ("8000000", HOW_PAID_MENU),
            ("2", FIAT_ACCOUNT_PROMPT),
            ("p2-upi1@fixture", ANOTHER_FIAT_ACCOUNT_MENU),
            ("1", FIAT_ACCOUNT_PROMPT),
            ("p2-upi2@fixture", ANOTHER_FIAT_ACCOUNT_MENU),
            ("2", OFFERED_MENU),
            ("2", COMMENT_MENU),
            ("2", CONFIRM_WITH_NO_CAPS),
            ("1", LOT_1_RECORDED),
        ],
    );
}

#[test]
fn a_restart_before_every_message_of_an_external_sale_on_a_fiat_account_changes_no_reply() {
    let send_later = [
        ("2", WHICH_FIAT_ACCOUNT_MENU),
        ("2", EXTERNAL_SALE_CONFIRM_ON_UPI2),
    ];
    let send_now = [
        ("1", RECIPIENT_PROMPT),
        (RECIPIENT, WHICH_FIAT_ACCOUNT_MENU),
        ("2", SEND_NOW_CONFIRM_ON_UPI2),
    ];
    for (to_the_confirm, now) in [(&send_later[..], false), (&send_now[..], true)] {
        let (folder, mut bb) = with_the_p1_s_open_sale_of_40000();
        p2_sends_all(&mut bb, TO_THE_LOTS_SCREEN);
        drop(bb);
        walk_with_restarts(
            &folder,
            &[
                ("1", SATS_PROMPT),
                ("81000", FIAT_PROMPT),
                ("6480", NOTE_MENU),
                ("2", SEND_MENU),
            ],
        );
        walk_with_restarts(&folder, to_the_confirm);
        let mut bb = open(&folder);
        p2(&mut bb, "1");
        assert_eq!(
            external_sales(&bb),
            [(FiatAccountId(1), 6_480.into(), 81_000, now)]
        );
    }
}
