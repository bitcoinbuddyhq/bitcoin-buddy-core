mod onboarded;
mod per_bitcoin;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{CustodyMode, LotId, LotState, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::{Fiat, Sats};
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use bitcoin_buddy::ports::{OffsetFromUtc, PriceOracle};
use onboarded::add_onboarded;
use per_bitcoin::per_bitcoin;
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const AT_045959_UTC_ON_1_JANUARY_2027: i64 = 1_798_779_599_000;
const SECOND: i64 = 1_000;

const MINIMUM_BUY_PROMPT: &str = "\
Enter the default minimum buy, like 50.

0. Go back";

const MINIMUM_BUY_SET: &str = "\
Default minimum buy set.

1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
0. Go back";

const SIGNAL_NUMBER_PROMPT: &str =
    "1/8 Enter the Signal number, with the country code, like +1 202 555 0123.\n\n0. Go back";

const NET_SATS_PROMPT: &str = "1/7 Enter the sats to sell.\n\n0. Go back";
const ACQUISITION_PRICE_PROMPT: &str =
    "2/7 Enter the acquisition price per bitcoin, like 92,000.\n\n0. Go back";
const OUTSIDE_THE_PRICE_RANGE: &str = "\
A price is from $1,000 to $10,000,000 per bitcoin.
2/7 Enter the acquisition price per bitcoin, like 92,000.

0. Go back";
const BASE_PRICE_PROMPT: &str = "3/7 Enter the base price per bitcoin, like 95,000.\n\n0. Go back";
const HOW_PAID_MENU: &str = "\
4/7 How is this lot paid?

1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back";
const FIAT_ACCOUNT_PROMPT: &str = "4/7 Enter the fiat account that receives payment, such as a Zelle email or ACH bank details.\n\n0. Go back";

const CONFIRM: &str = "\
7/7 Confirm this lot.
Net sats: 2,000,000
Acquisition price: $75,000 per bitcoin
Purchase cost: $1,500
Base price: $80,000 per bitcoin
Fiat account: p2-bank@fixture
Not offered
No comment

1. Confirm
0. Go back";

const TO_THE_CONFIRM: &str = "menu 3 1 2000000 75000 80000 1 p2-bank@fixture 2 2";

const CHECK_BITCOIN_PRICE: &str = "\
Spot: $80,000 per bitcoin
Your price: $83,200 per bitcoin, at your base premium
Base premium: 4%
Premium now: 7%, on a 30-day volume of $0

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const BUY: &str = "\
1. $50
2. $100
3. $200
4. $500
5. Other amount
0. Go back";

const OTHER_AMOUNT: &str = "Enter the amount, like 200.\n\n0. Go back";

const ABOVE_THE_MAXIMUM_BUY: &str = "\
That is above the maximum buy of $1,000.

2. Change amount
0. Go back";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

/// A fresh dollar desk.
fn dollar_desk() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.set_desk_currency(Currency::Dollars).unwrap();
    (folder, bb)
}

fn receive(bb: &mut Bb, sender: Sender, text: &str, oracle: &impl PriceOracle) -> Option<String> {
    let message = Message {
        sender,
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), oracle)
        .unwrap();
    answer_sends(bb).pop()
}

fn send(bb: &mut Bb, text: &str) -> Option<String> {
    receive(bb, Sender::P2(P2.parse().unwrap()), text, &NoSpot)
}

fn send_all(bb: &mut Bb, texts: &str) {
    for text in texts.split(' ') {
        send(bb, text);
    }
}

fn walk(bb: &mut Bb, steps: &[(&str, &str)]) {
    for (nth, (message, reply)) in steps.iter().enumerate() {
        let got = send(bb, message);
        assert_eq!(got.as_deref(), Some(*reply), "step {nth}, `{message}`");
    }
}

fn above(line: &str, screen: &str) -> String {
    format!("{line}\n{screen}")
}

fn the_dollar_lot() -> Recorded {
    Recorded {
        net_sats: 2_000_000.into(),
        acquisition_price: per_bitcoin(75_000),
        purchase_cost: 1_500.into(),
        base_price: per_bitcoin(80_000),
        fiat_accounts: FiatAccounts::one("p2-bank@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn wren() -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 200.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

/// The dollar lot open, spot 80,000 per bitcoin, and Wren on the P1 main menu.
fn wren_on_the_p1_main_menu() -> (Folder, Bb, FixedSpot) {
    let (folder, mut bb) = dollar_desk();
    bb.record_lot(the_dollar_lot(), Time(0)).unwrap().unwrap();
    add_onboarded(&mut bb, wren());
    let oracle = FixedSpot::new(Some(per_bitcoin(80_000)));
    wren_sends(&mut bb, &oracle, "trade");
    (folder, bb, oracle)
}

fn wren_sends(bb: &mut Bb, oracle: &FixedSpot, text: &str) -> Option<String> {
    receive(bb, Sender::Other(WREN.parse().unwrap()), text, oracle)
}

/// The lines above the rows of the price screen Wren's Buy `row` shows.
fn figures_on_buy(row: &str) -> Vec<String> {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    wren_sends(&mut bb, &oracle, "1");
    let shown = wren_sends(&mut bb, &oracle, row).unwrap();
    shown.lines().take(5).map(str::to_owned).collect()
}

fn lots(bb: &Bb) -> Vec<(LotId, LotState, Fiat, Sats)> {
    let figures = |(id, lot): &(LotId, _)| {
        let lot: &bitcoin_buddy::domain::lot::Lot = lot;
        (
            *id,
            lot.state(),
            lot.recorded().purchase_cost,
            lot.net_sats(),
        )
    };
    bb.lots().unwrap().iter().map(figures).collect()
}

#[test]
fn desk_2_prompts_for_the_default_minimum_buy_like_50() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, "menu 6");
    assert_eq!(send(&mut bb, "2").as_deref(), Some(MINIMUM_BUY_PROMPT));
}

#[test]
fn a_default_minimum_buy_of_19_is_below_the_lowest_of_20_dollars() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, "menu 6 2");
    let below = above(
        "That is below the lowest default minimum buy of $20.",
        MINIMUM_BUY_PROMPT,
    );
    assert_eq!(send(&mut bb, "19"), Some(below));
}

#[test]
fn a_default_minimum_buy_of_1001_is_above_the_maximum_buy_of_1000_dollars() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, "menu 6 2");
    let above_it = above(
        "That is above the maximum buy of $1,000.",
        MINIMUM_BUY_PROMPT,
    );
    assert_eq!(send(&mut bb, "1001"), Some(above_it));
}

#[test]
fn a_default_minimum_buy_of_50_replaces_it_and_shows_desk() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, "menu 6 2");
    let reply = send(&mut bb, "50");
    let minimum = bb.default_minimum_buy().unwrap().get();
    assert_eq!(
        (reply.as_deref(), minimum),
        (Some(MINIMUM_BUY_SET), 50.into())
    );
}

#[test]
fn friends_1_prompts_for_a_signal_number_like_a_us_one() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, "menu 4");
    assert_eq!(send(&mut bb, "1").as_deref(), Some(SIGNAL_NUMBER_PROMPT));
}

#[test]
fn record_a_lot_prompts_with_dollar_examples() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, "menu 3");
    walk(
        &mut bb,
        &[
            ("1", NET_SATS_PROMPT),
            ("2000000", ACQUISITION_PRICE_PROMPT),
            ("999", OUTSIDE_THE_PRICE_RANGE),
            ("10000001", OUTSIDE_THE_PRICE_RANGE),
            ("75000", BASE_PRICE_PROMPT),
            ("80000", HOW_PAID_MENU),
            ("1", FIAT_ACCOUNT_PROMPT),
        ],
    );
}

#[test]
fn the_confirm_of_the_dollar_lot_shows_dollar_figures() {
    let (_folder, mut bb) = dollar_desk();
    let (to_the_comment_menu, skip) = TO_THE_CONFIRM.rsplit_once(' ').unwrap();
    send_all(&mut bb, to_the_comment_menu);
    assert_eq!(send(&mut bb, skip).as_deref(), Some(CONFIRM));
}

#[test]
fn confirm_records_the_dollar_lot_open() {
    let (_folder, mut bb) = dollar_desk();
    send_all(&mut bb, TO_THE_CONFIRM);
    send(&mut bb, "1");
    let (cost, sats) = (1_500.into(), 2_000_000.into());
    assert_eq!(lots(&bb), [(LotId(1), LotState::Open, cost, sats)]);
}

#[test]
fn check_bitcoin_price_shows_dollar_spot_price_and_premium() {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    let shown = wren_sends(&mut bb, &oracle, "2");
    assert_eq!(shown.as_deref(), Some(CHECK_BITCOIN_PRICE));
}

#[test]
fn faq_1_shows_each_volume_adjustment_with_its_dollar_volumes_and_a_30_day_volume_of_0() {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    wren_sends(&mut bb, &oracle, "4");
    let shown = wren_sends(&mut bb, &oracle, "1").unwrap_or_default();
    let lines: Vec<_> = shown.lines().collect();
    assert_eq!(
        (&lines[4..9], lines[12]),
        (
            &[
                "Under $100: +3%, so 7%",
                "$100 to under $200: +1%, so 5%",
                "$200 to under $500: no change, so 4%",
                "$500 to $1,000: −0.25%, so 3.75%",
                "Above $1,000: −0.5%, so 3.5%"
            ][..],
            "Your 30-day volume: $0"
        )
    );
}

#[test]
fn p1_main_1_shows_the_dollar_buy_amounts() {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    assert_eq!(wren_sends(&mut bb, &oracle, "1").as_deref(), Some(BUY));
}

#[test]
fn buy_1_prices_50_dollars_at_a_premium_of_7_percent() {
    let expected = [
        "Amount: $50",
        "You receive: 58,411 sats",
        "Spot: $80,000 per bitcoin",
        "Your price: $85,600 per bitcoin",
        "Your premium: 7%",
    ];
    assert_eq!(figures_on_buy("1"), expected);
}

#[test]
fn buy_2_prices_100_dollars_at_a_premium_of_5_percent() {
    let expected = [
        "Amount: $100",
        "You receive: 119,047 sats",
        "Spot: $80,000 per bitcoin",
        "Your price: $84,000 per bitcoin",
        "Your premium: 5%",
    ];
    assert_eq!(figures_on_buy("2"), expected);
}

#[test]
fn buy_3_prices_200_dollars_at_a_premium_of_4_percent() {
    let expected = [
        "Amount: $200",
        "You receive: 240,384 sats",
        "Spot: $80,000 per bitcoin",
        "Your price: $83,200 per bitcoin",
        "Your premium: 4%",
    ];
    assert_eq!(figures_on_buy("3"), expected);
}

#[test]
fn buy_4_prices_500_dollars_at_a_premium_of_3_75_percent() {
    let expected = [
        "Amount: $500",
        "You receive: 602,409 sats",
        "Spot: $80,000 per bitcoin",
        "Your price: $83,000 per bitcoin",
        "Your premium: 3.75%",
    ];
    assert_eq!(figures_on_buy("4"), expected);
}

#[test]
fn other_amount_prompts_like_200() {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    wren_sends(&mut bb, &oracle, "1");
    assert_eq!(
        wren_sends(&mut bb, &oracle, "5").as_deref(),
        Some(OTHER_AMOUNT)
    );
}

#[test]
fn other_amount_1000_prices_1000_dollars() {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    for text in ["1", "5"] {
        wren_sends(&mut bb, &oracle, text);
    }
    let shown = wren_sends(&mut bb, &oracle, "1000").unwrap_or_default();
    assert_eq!(
        shown.lines().take(4).collect::<Vec<_>>(),
        [
            "Amount: $1,000",
            "You receive: 1,204,819 sats",
            "Spot: $80,000 per bitcoin",
            "Your price: $83,000 per bitcoin"
        ]
    );
}

#[test]
fn other_amount_1001_is_above_the_maximum_buy_of_1000_dollars() {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    for text in ["1", "5"] {
        wren_sends(&mut bb, &oracle, text);
    }
    let shown = wren_sends(&mut bb, &oracle, "1001");
    assert_eq!(shown.as_deref(), Some(ABOVE_THE_MAXIMUM_BUY));
}

/// Wren's purchase of $100 at $84,000 per bitcoin, its fiat confirmed at `confirmed`, then her
/// Purchases row with the phone's clock 5 hours behind UTC.
#[test]
fn a_purchase_complete_message_on_500_dollars_says_501_dollars_more_drops_the_premium_to_3_5_percent()
 {
    let (_folder, mut bb) = dollar_desk();
    bb.record_lot(the_dollar_lot(), Time(0)).unwrap().unwrap();
    let in_custody = NewP1 {
        custody_mode: CustodyMode::Custody,
        ..wren()
    };
    add_onboarded(&mut bb, in_custody);
    let oracle = FixedSpot::new(Some(per_bitcoin(80_000)));
    let (wren, request) = (WREN.parse().unwrap(), Request::Fiat(500.into()));
    let opened = bb.open_sale(&wren, request, None, Time(0), &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("no sale of $500 opened");
    };
    bb.confirm_fiat(sale, Time(0)).unwrap();
    let told = answer_sends(&mut bb).pop().unwrap();
    let dollars: Vec<_> = told.lines().filter(|line| line.contains('$')).collect();
    assert_eq!(
        dollars,
        [
            "Amount: $500",
            "30-day volume: $500",
            "$501 more in the next 30 days drops your premium to 3.5%."
        ]
    );
}

fn purchases_row_of_100_confirmed_at(confirmed: i64) -> Option<String> {
    let (_folder, mut bb, oracle) = wren_on_the_p1_main_menu();
    let wren = WREN.parse().unwrap();
    let (request, destination) = (Request::Fiat(100.into()), Some(ADDRESS.parse().unwrap()));
    let opened = bb.open_sale(&wren, request, destination, Time(confirmed), &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("no sale of $100 opened");
    };
    bb.confirm_fiat(sale, Time(confirmed)).unwrap();
    answer_sends(&mut bb);
    let five_hours_behind = OffsetFromUtc::from_seconds(-5 * 60 * 60);
    let clock = FakeClock::new(Time(confirmed)).with_offset_from_utc(five_hours_behind);
    let mut shown = None;
    for text in ["trade", "3"] {
        let message = Message {
            sender: Sender::Other(wren.clone()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        bb.receive(&message, &clock, &oracle).unwrap();
        shown = answer_sends(&mut bb).pop();
    }
    shown.and_then(|shown| shown.lines().next().map(str::to_owned))
}

#[test]
fn a_purchase_confirmed_at_045959_utc_on_1_january_2027_is_on_31_december_2026_5_hours_behind() {
    assert_eq!(
        purchases_row_of_100_confirmed_at(AT_045959_UTC_ON_1_JANUARY_2027).as_deref(),
        Some("$100 — 119,047 sats at $84,000 per bitcoin, 31 Dec 2026")
    );
}

#[test]
fn a_purchase_confirmed_1_second_later_is_on_1_january_2027_5_hours_behind() {
    let row = purchases_row_of_100_confirmed_at(AT_045959_UTC_ON_1_JANUARY_2027 + SECOND);
    let date = row.as_deref().and_then(|row| row.rsplit(", ").next());
    assert_eq!(date, Some("1 Jan 2027"));
}
