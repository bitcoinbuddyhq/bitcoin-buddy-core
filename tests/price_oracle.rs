mod exchanges;
mod sends;
mod support;

use std::time::{Duration, Instant};

use bitcoin_buddy::adapters::price_oracle::HttpPriceOracle;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use exchanges::Exchange;
use sends::answer_sends;
use support::Folder;

const WREN: &str = "+910000000005";

/// The worked self-custody P1.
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

/// The first line of BB's reply to Wren's `text`.
fn send(bb: &mut Bb, oracle: &HttpPriceOracle, text: &str) -> String {
    let message = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), oracle).unwrap();
    let reply = answer_sends(bb).pop().unwrap_or_default();
    reply.lines().next().unwrap_or_default().to_owned()
}

/// Wren added, her welcome sent, and the P1 main menu her screen.
fn wren_on_the_p1_main_menu(folder: &Folder, oracle: &HttpPriceOracle) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.add_p1(wren()).unwrap().unwrap();
    answer_sends(&mut bb);
    send(&mut bb, oracle, "trade");
    bb
}

/// P1 main `2` with the HTTP price oracle on `coindcx` and `zebpay`: the reply's first line.
fn check_price(coindcx: &Exchange, zebpay: &Exchange) -> String {
    let folder = Folder::fresh();
    let oracle = HttpPriceOracle::new(coindcx.origin(), zebpay.origin());
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    send(&mut bb, &oracle, "2")
}

#[test]
fn check_bitcoin_price_shows_coindcxs_latest_btcinr_trade_as_spot() {
    let shown = check_price(
        &Exchange::coindcx_trade_at("8000000.0"),
        &Exchange::zebpay_market_at("10000000.00"),
    );
    assert_eq!(shown, "Spot: Rs. 80,00,000 per bitcoin");
}

#[test]
fn when_coindcx_answers_with_an_error_spot_is_zebpays_market_price() {
    let shown = check_price(
        &Exchange::answering_status(503),
        &Exchange::zebpay_market_at("10000000.00"),
    );
    assert_eq!(shown, "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn when_coindcx_and_zebpay_both_answer_with_an_error_there_is_no_price() {
    let shown = check_price(
        &Exchange::answering_status(503),
        &Exchange::answering_status(403),
    );
    assert_eq!(shown, "There is no price now.");
}

#[test]
fn a_coindcx_that_has_not_answered_in_5_seconds_gives_none_and_zebpays_market_price_shows() {
    let (coindcx, zebpay) = (
        Exchange::not_answering(),
        Exchange::zebpay_market_at("10000000.00"),
    );
    let folder = Folder::fresh();
    let oracle = HttpPriceOracle::new(coindcx.origin(), zebpay.origin());
    let mut bb = wren_on_the_p1_main_menu(&folder, &oracle);
    let start = Instant::now();
    let shown = send(&mut bb, &oracle, "2");
    let waited = start.elapsed();
    assert_eq!(
        (
            shown.as_str(),
            waited >= Duration::from_secs(5),
            waited < Duration::from_secs(7)
        ),
        ("Spot: Rs. 1,00,00,000 per bitcoin", true, true),
        "waited {waited:?}"
    );
}

#[test]
fn a_coindcx_trade_price_that_is_not_whole_shows_as_the_nearest_whole_fiat_a_half_rounded_up() {
    let shown = check_price(
        &Exchange::coindcx_trade_at("8000049.5"),
        &Exchange::zebpay_market_at("10000000.00"),
    );
    assert_eq!(shown, "Spot: Rs. 80,00,050 per bitcoin");
}
