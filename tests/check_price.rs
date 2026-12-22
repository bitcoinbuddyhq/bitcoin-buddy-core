mod onboarded;
mod per_bitcoin;
mod sends;
mod support;
mod worked_lot;
mod wren;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::lot::Time;
use bitcoin_buddy::domain::money::Fiat;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use bitcoin_buddy::ports::PriceOracle;
use onboarded::add_onboarded;
use per_bitcoin::per_bitcoin as spot;
use sends::answer_sends;
use support::Folder;
use worked_lot::worked_lot;
use wren::{WREN, wren};
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;

const CHECK_BITCOIN_PRICE: &str = "\
Spot: Rs. 80,00,000 per bitcoin
Your price: Rs. 83,20,000 per bitcoin, at your base premium
Base premium: 4%
Premium now: 7%, on a 30-day volume of Rs. 0

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const FAQ_1_AFTER_A_PURCHASE_OF_46480: [&str; 2] =
    ["Your 30-day volume: Rs. 46,480", "Your premium now: 3.75%"];

const NO_PRICE: &str = "\
There is no price now.

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn send(bb: &mut Bb, oracle: &impl PriceOracle, now: Time, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(now), oracle).unwrap();
    answer_sends(bb).pop()
}

/// Wren has finished onboarding, and the P1 main menu is her screen.
fn wren_on_the_p1_main_menu(folder: &Folder, oracle: &impl PriceOracle) -> Bb {
    let mut bb = open(folder);
    add_onboarded(&mut bb, wren());
    send(&mut bb, oracle, Time(0), "trade");
    bb
}

/// Wren on the P1 main menu, with the worked lot and that purchase.
fn wren_after_a_completed_purchase_of_46480(folder: &Folder) -> (Bb, FixedSpot) {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(folder, &oracle);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    wren_completes_a_purchase_of_46480(&mut bb, &oracle);
    send(&mut bb, &oracle, Time(0), "trade");
    (bb, oracle)
}

fn wren_completes_a_purchase_of_46480(bb: &mut Bb, oracle: &FixedSpot) {
    let wren = WREN.parse().unwrap();
    let request = Request::Fiat(46_480.into());
    let destination = Some(ADDRESS.parse().unwrap());
    let opened = bb.open_sale(&wren, request, destination, Time(0), oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("no sale of 46,480 opened");
    };
    bb.confirm_fiat(sale, Time(0)).unwrap();
    answer_sends(bb);
}

/// P1 main `2` at `now`: the reply's first line, and the fetches the oracle has counted.
fn check_price(bb: &mut Bb, oracle: &FixedSpot, now: Time) -> (String, u32) {
    let reply = send(bb, oracle, now, "2").unwrap_or_default();
    let first = reply.lines().next().unwrap_or_default().to_owned();
    (first, oracle.fetches())
}

#[test]
fn check_bitcoin_price_shows_spot_the_p1s_price_and_premium_then_the_p1_main_menu() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    assert_eq!(
        send(&mut bb, &oracle, Time(0), "2").as_deref(),
        Some(CHECK_BITCOIN_PRICE)
    );
}

#[test]
fn check_bitcoin_price_with_no_spot_says_there_is_no_price_then_the_p1_main_menu() {
    let folder = Folder::fresh();
    let mut bb = wren_on_the_p1_main_menu(&folder, &NoSpot);
    assert_eq!(
        send(&mut bb, &NoSpot, Time(0), "2").as_deref(),
        Some(NO_PRICE)
    );
}

#[test]
fn check_bitcoin_price_shows_a_price_that_is_not_whole_as_the_nearest_whole_fiat_a_half_rounded_up()
{
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_010)));
    let mut bb = open(&folder);
    let at_5_percent = NewP1 {
        base_premium: "5%".parse().unwrap(),
        ..wren()
    };
    add_onboarded(&mut bb, at_5_percent);
    send(&mut bb, &oracle, Time(0), "trade");
    let reply = send(&mut bb, &oracle, Time(0), "2").unwrap_or_default();
    assert_eq!(
        reply.lines().take(2).collect::<Vec<_>>(),
        [
            "Spot: Rs. 80,00,010 per bitcoin",
            "Your price: Rs. 84,00,011 per bitcoin, at your base premium"
        ]
    );
}

#[test]
fn check_bitcoin_price_with_a_completed_purchase_of_46480_in_the_30_days_shows_that_volume_and_premium_now_3_75_percent()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = wren_after_a_completed_purchase_of_46480(&folder);
    let reply = send(&mut bb, &oracle, Time(0), "2").unwrap_or_default();
    assert_eq!(
        reply.lines().skip(1).take(3).collect::<Vec<_>>(),
        [
            "Your price: Rs. 83,20,000 per bitcoin, at your base premium",
            "Base premium: 4%",
            "Premium now: 3.75%, on a 30-day volume of Rs. 46,480"
        ]
    );
}

#[test]
fn faq_1_with_a_completed_purchase_of_46480_in_the_30_days_shows_that_volume_and_premium_now_3_75_percent()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = wren_after_a_completed_purchase_of_46480(&folder);
    send(&mut bb, &oracle, Time(0), "4");
    let reply = send(&mut bb, &oracle, Time(0), "1").unwrap_or_default();
    let now = reply.lines().skip(12).take(2).collect::<Vec<_>>();
    assert_eq!(now, FAQ_1_AFTER_A_PURCHASE_OF_46480);
}

#[test]
fn check_bitcoin_price_shows_spot_and_opens_no_sale_so_reserved_fiat_stays_0() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let (shown, _) = check_price(&mut bb, &oracle, Time(0));
    let reserved: Vec<_> = bb
        .lots()
        .unwrap()
        .iter()
        .map(|(_, lot)| lot.reserved_fiat())
        .collect();
    assert_eq!(
        (shown.as_str(), reserved),
        ("Spot: Rs. 80,00,000 per bitcoin", vec![Fiat::from(0)])
    );
}

#[test]
fn check_bitcoin_price_with_no_spot_kept_fetches_spot_once() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    assert_eq!(
        check_price(&mut bb, &oracle, Time(0)),
        ("Spot: Rs. 80,00,000 per bitcoin".to_owned(), 1)
    );
}

#[test]
fn a_kept_spot_stands_until_it_is_5_minutes_old_and_then_spot_is_fetched_again() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    check_price(&mut bb, &oracle, Time(0));
    oracle.set(Some(spot(10_000_000)));
    let shown = [
        4 * MINUTE + 59 * SECOND,
        5 * MINUTE,
        9 * MINUTE + 59 * SECOND,
    ]
    .map(|at| check_price(&mut bb, &oracle, Time(at)));
    assert_eq!(
        shown,
        [
            ("Spot: Rs. 80,00,000 per bitcoin".to_owned(), 1),
            ("Spot: Rs. 1,00,00,000 per bitcoin".to_owned(), 2),
            ("Spot: Rs. 1,00,00,000 per bitcoin".to_owned(), 2)
        ]
    );
}

#[test]
fn when_a_fetch_gives_no_spot_the_kept_spot_stands_until_65_minutes_after_it_was_fetched() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    check_price(&mut bb, &oracle, Time(0));
    oracle.set(None);
    let (shown, _) = check_price(&mut bb, &oracle, Time(65 * MINUTE));
    assert_eq!(shown, "Spot: Rs. 80,00,000 per bitcoin");
}

#[test]
fn when_a_fetch_gives_no_spot_a_kept_spot_older_than_65_minutes_leaves_no_price() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    check_price(&mut bb, &oracle, Time(0));
    oracle.set(None);
    let (shown, _) = check_price(&mut bb, &oracle, Time(65 * MINUTE + SECOND));
    assert_eq!(shown, "There is no price now.");
}

#[test]
fn the_kept_spot_stands_after_bb_stops_and_starts_again() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    check_price(&mut bb, &oracle, Time(0));
    drop(bb);
    let mut bb = open(&folder);
    assert_eq!(
        check_price(&mut bb, &oracle, Time(MINUTE)),
        ("Spot: Rs. 80,00,000 per bitcoin".to_owned(), 1)
    );
}
