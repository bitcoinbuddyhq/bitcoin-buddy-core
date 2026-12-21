mod sends;
mod support;

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use bitcoin_buddy::adapters::price_oracle::HttpPriceOracle;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FakeClock;
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::lot::{CustodyMode, Time};
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use sends::answer_sends;
use support::Folder;

const WREN: &str = "+910000000005";
const ASKED: Time = Time(1_797_361_747_000);

const COINDCX_TAKES: &str = "/market_data/trade_history?pair=I-BTC_INR&limit=1";
const ZEBPAY_TAKES: &str = "/pro/v1/market/BTC-INR/ticker";
const COINBASE_TAKES: &str = "/products/BTC-USD/ticker";
const KRAKEN_TAKES: &str = "/0/public/Ticker?pair=XBTUSD";
/// `ASKED`, as Coinbase gives a ticker time.
const ASKED_ON_COINBASE: &str = "2026-12-15T19:09:07.000000000Z";

enum Answer {
    Whole { status: String, body: String },
    OneByteOfBodyEveryHalfSecond { body: String },
    Never,
}

impl Answer {
    fn ok(body: impl Into<String>) -> Self {
        Self::Whole {
            status: "200 OK".to_owned(),
            body: body.into(),
        }
    }

    fn status_503(body_with_a_price: String) -> Self {
        Self::Whole {
            status: "503 Service Unavailable".to_owned(),
            body: body_with_a_price,
        }
    }

    fn redirect_to(coindcx: &Fake, body_with_a_price: String) -> Self {
        let origin = &coindcx.origin;
        Self::Whole {
            status: format!("302 Found\r\nLocation: {origin}{COINDCX_TAKES}"),
            body: body_with_a_price,
        }
    }

    fn write_to(&self, stream: &mut TcpStream) -> io::Result<()> {
        match self {
            Self::Whole { status, body } => {
                write_head(stream, status, body)?;
                stream.write_all(body.as_bytes())
            }
            Self::OneByteOfBodyEveryHalfSecond { body } => {
                write_head(stream, "200 OK", body)?;
                for byte in body.bytes() {
                    thread::sleep(Duration::from_millis(500));
                    stream.write_all(&[byte])?;
                }
                Ok(())
            }
            Self::Never => wait_until_the_oracle_hangs_up(stream),
        }
    }
}

fn wait_until_the_oracle_hangs_up(stream: &mut TcpStream) -> io::Result<()> {
    stream.read(&mut [0]).map(drop)
}

fn write_head(stream: &mut TcpStream, status: &str, body: &str) -> io::Result<()> {
    let length = body.len();
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
    )
}

struct Fake {
    origin: String,
    requests: Arc<AtomicU32>,
}

impl Fake {
    fn start(takes: &str, answer: Answer) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let takes = format!("GET {takes} HTTP/1.1");
        let requests = Arc::new(AtomicU32::new(0));
        let counted = Arc::clone(&requests);
        let not_found = Answer::Whole {
            status: "404 Not Found".to_owned(),
            body: String::new(),
        };
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let Some(request_line) = read_request(&stream) else {
                    continue;
                };
                counted.fetch_add(1, Ordering::Relaxed);
                let answer = if request_line == takes {
                    &answer
                } else {
                    &not_found
                };
                let _ = answer.write_to(&mut stream);
            }
        });
        Self { origin, requests }
    }
}

fn read_request(stream: &TcpStream) -> Option<String> {
    let lines = BufReader::new(stream).lines().map_while(Result::ok);
    let head: Vec<_> = lines.take_while(|line| !line.is_empty()).collect();
    head.into_iter().next()
}

fn coindcx(answer: Answer) -> Fake {
    Fake::start(COINDCX_TAKES, answer)
}

fn zebpay(answer: Answer) -> Fake {
    Fake::start(ZEBPAY_TAKES, answer)
}

fn zebpay_at_10_000_000() -> Fake {
    zebpay(Answer::ok(zebpay_ticker_at("10000000.00")))
}

fn coindcx_trade_at(price: &str) -> String {
    format!(r#"[{{"p":{price},"q":0.00054,"s":"BTCINR","T":1797361747000,"m":false}}]"#)
}

fn zebpay_ticker_at(price: &str) -> String {
    format!(
        r#"{{"buy":"4634977.92","sell":"4574747.31","market":"{price}","volumeEx":0.62036031,"pair":"BTC-INR","virtualCurrency":"BTC","currency":"INR"}}"#
    )
}

fn coinbase(answer: Answer) -> Fake {
    Fake::start(COINBASE_TAKES, answer)
}

fn kraken(answer: Answer) -> Fake {
    Fake::start(KRAKEN_TAKES, answer)
}

fn kraken_at_100_000() -> Fake {
    kraken(Answer::ok(kraken_ticker_at("100000.00000")))
}

fn coinbase_ticker_at(price: &str) -> String {
    format!(
        r#"{{"ask":"{price}","bid":"{price}","volume":"7296.83763784","trade_id":1195848958,"price":"{price}","size":"0.00000009","time":"{ASKED_ON_COINBASE}","rfq_volume":"48.180971"}}"#
    )
}

fn kraken_ticker_at(price: &str) -> String {
    format!(
        r#"{{"error":[],"result":{{"XXBTZUSD":{{"a":["{price}","1","1.000"],"b":["{price}","1","1.000"],"c":["{price}","0.14100113"],"v":["1000.0","2000.0"],"p":["{price}","{price}"],"t":[1000,2000],"l":["{price}","{price}"],"h":["{price}","{price}"],"o":"{price}"}}}}}}"#
    )
}

struct Reply {
    lines: Vec<String>,
    after: Duration,
}

/// Check bitcoin price on a rupee desk, with a fake Coinbase and a fake Kraken that each give a
/// price if asked.
fn check_price(coindcx: &Fake, zebpay: &Fake) -> Reply {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("80000")));
    let exchanges = [coindcx, zebpay, &coinbase, &kraken_at_100_000()];
    check_price_on(Currency::Rupees, exchanges)
}

/// Check bitcoin price on a dollar desk, with a fake `CoinDCX` and a fake Zebpay that each give
/// a price if asked.
fn check_dollar_price(coinbase: &Fake, kraken: &Fake) -> Reply {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000000")));
    check_price_on(
        Currency::Dollars,
        [&coindcx, &zebpay_at_10_000_000(), coinbase, kraken],
    )
}

/// `exchanges` are `CoinDCX`, Zebpay, Coinbase, and Kraken.
fn check_price_on(currency: Currency, exchanges: [&Fake; 4]) -> Reply {
    let folder = Folder::fresh();
    let [coindcx, zebpay, coinbase, kraken] = exchanges.map(|fake| fake.origin.as_str());
    let oracle = HttpPriceOracle::new(coindcx, zebpay, coinbase, kraken);
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(currency, Time(0)).unwrap();
    let default_trade_amount = match currency {
        Currency::Rupees => 46_480,
        Currency::Dollars => 200,
    };
    bb.add_p1(NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: default_trade_amount.into(),
        custody_mode: CustodyMode::SelfCustody,
    })
    .unwrap()
    .unwrap();
    answer_sends(&mut bb);
    send(&mut bb, &oracle, "trade");
    let sent = Instant::now();
    let reply = send(&mut bb, &oracle, "2");
    Reply {
        lines: reply.lines().map(str::to_owned).collect(),
        after: sent.elapsed(),
    }
}

fn requests(fake: &Fake) -> u32 {
    fake.requests.load(Ordering::Relaxed)
}

fn send(bb: &mut Bb, oracle: &HttpPriceOracle, text: &str) -> String {
    let message = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(ASKED), oracle)
        .unwrap();
    answer_sends(bb).pop().unwrap()
}

fn assert_5_to_7_seconds(after: Duration) {
    let allowed = Duration::from_secs(5)..=Duration::from_secs(7);
    assert!(allowed.contains(&after), "the reply came after {after:?}");
}

#[test]
fn spot_is_the_price_of_coindcxs_latest_trade_and_zebpay_gets_no_request() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000000")));
    let zebpay = zebpay_at_10_000_000();
    let reply = check_price(&coindcx, &zebpay);
    assert_eq!(
        (
            reply.lines[0].as_str(),
            zebpay.requests.load(Ordering::Relaxed)
        ),
        ("Spot: Rs. 80,00,000 per bitcoin", 0)
    );
}

#[test]
fn spot_is_coindcxs_price_to_the_nearest_whole_fiat_a_half_rounded_up_and_prices_a_sale() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000049.5")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(
        reply.lines[..2],
        [
            "Spot: Rs. 80,00,050 per bitcoin",
            "Your price: Rs. 85,60,054 per bitcoin"
        ]
    );
}

#[test]
fn spot_is_coindcxs_price_rounded_down_when_it_is_just_under_a_half() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000049.4999999999999999")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 80,00,049 per bitcoin");
}

#[test]
fn spot_is_coindcxs_price_at_100_000_per_bitcoin() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("100000")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,000 per bitcoin");
}

#[test]
fn spot_is_coindcxs_price_at_100_000_000_per_bitcoin() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("100000000")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 10,00,00,000 per bitcoin");
}

#[test]
fn spot_is_coindcxs_price_when_its_latest_trade_is_1_millisecond_under_5_minutes_old() {
    let trade = coindcx_trade_at("8000000").replace("1797361747000", "1797361447001");
    let coindcx = coindcx(Answer::ok(trade));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 80,00,000 per bitcoin");
}

#[test]
fn spot_is_coindcxs_price_when_its_latest_trade_is_made_while_bb_fetches() {
    let trade = coindcx_trade_at("8000000").replace("1797361747000", "1797361748000");
    let coindcx = coindcx(Answer::ok(trade));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 80,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcx_answers_status_503() {
    let coindcx = coindcx(Answer::status_503(coindcx_trade_at("8000000")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcx_answers_with_no_trades() {
    let coindcx = coindcx(Answer::ok("[]"));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcx_answers_with_an_html_page() {
    let coindcx = coindcx(Answer::ok("<!DOCTYPE html><title>CoinDCX</title>"));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_answer_is_longer_than_64_kib() {
    let spaces = " ".repeat(1024 * 1024);
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000000") + &spaces));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_latest_trade_is_in_another_market() {
    let trade_in_ethinr = coindcx_trade_at("300000").replace("BTCINR", "ETHINR");
    let coindcx = coindcx(Answer::ok(trade_in_ethinr));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_latest_trade_is_5_minutes_old() {
    let trade = coindcx_trade_at("8000000").replace("1797361747000", "1797361447000");
    let coindcx = coindcx(Answer::ok(trade));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_latest_trade_has_no_time() {
    let trade = coindcx_trade_at("8000000").replace(r#""T":1797361747000,"#, "");
    let coindcx = coindcx(Answer::ok(trade));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcx_redirects_to_a_server_with_a_price() {
    let elsewhere = coindcx(Answer::ok(coindcx_trade_at("8000000")));
    let coindcx = coindcx(Answer::redirect_to(&elsewhere, coindcx_trade_at("8000000")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_is_99_999_per_bitcoin() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("99999")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_is_100_000_001_per_bitcoin() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("100000001")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_when_coindcxs_is_10_000_000_000_000_000_per_bitcoin() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("10000000000000000")));
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
}

#[test]
fn spot_is_zebpays_price_after_5_seconds_when_coindcx_never_answers() {
    let coindcx = coindcx(Answer::Never);
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
    assert_5_to_7_seconds(reply.after);
}

#[test]
fn spot_is_zebpays_price_after_5_seconds_when_coindcxs_whole_answer_has_not_arrived() {
    let coindcx = coindcx(Answer::OneByteOfBodyEveryHalfSecond {
        body: coindcx_trade_at("8000000"),
    });
    let reply = check_price(&coindcx, &zebpay_at_10_000_000());
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,000 per bitcoin");
    assert_5_to_7_seconds(reply.after);
}

#[test]
fn spot_is_zebpays_market_price_to_the_nearest_whole_fiat_a_half_rounded_up() {
    let coindcx = coindcx(Answer::status_503(coindcx_trade_at("8000000")));
    let zebpay = zebpay(Answer::ok(zebpay_ticker_at("10000049.50")));
    let reply = check_price(&coindcx, &zebpay);
    assert_eq!(reply.lines[0], "Spot: Rs. 1,00,00,050 per bitcoin");
}

#[test]
fn there_is_no_price_when_coindcx_and_zebpay_both_answer_status_503() {
    let coindcx = coindcx(Answer::status_503(coindcx_trade_at("8000000")));
    let zebpay = zebpay(Answer::status_503(zebpay_ticker_at("10000000.00")));
    let reply = check_price(&coindcx, &zebpay);
    assert_eq!(reply.lines[0], "There is no price now.");
}

#[test]
fn there_is_no_price_when_coindcx_gives_none_and_zebpays_ticker_is_for_another_market() {
    let coindcx = coindcx(Answer::status_503(coindcx_trade_at("8000000")));
    let ticker_for_eth_inr = zebpay_ticker_at("300000.00").replace("BTC-INR", "ETH-INR");
    let reply = check_price(&coindcx, &zebpay(Answer::ok(ticker_for_eth_inr)));
    assert_eq!(reply.lines[0], "There is no price now.");
}

#[test]
fn on_a_dollar_desk_spot_is_coinbases_price_and_kraken_coindcx_and_zebpay_get_no_request() {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("80000")));
    let kraken = kraken_at_100_000();
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000000")));
    let zebpay = zebpay_at_10_000_000();
    let reply = check_price_on(Currency::Dollars, [&coindcx, &zebpay, &coinbase, &kraken]);
    let asked = [requests(&kraken), requests(&coindcx), requests(&zebpay)];
    assert_eq!(
        (reply.lines[0].as_str(), asked),
        ("Spot: $80,000 per bitcoin", [0, 0, 0])
    );
}

#[test]
fn spot_is_coinbases_price_to_the_nearest_whole_dollar_a_half_rounded_up_and_prices_a_sale() {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("80000.5")));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(
        reply.lines[..2],
        [
            "Spot: $80,001 per bitcoin",
            "Your price: $85,601 per bitcoin"
        ]
    );
}

#[test]
fn spot_is_coinbases_price_at_1_000_per_bitcoin() {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("1000")));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $1,000 per bitcoin");
}

#[test]
fn spot_is_coinbases_price_at_10_000_000_per_bitcoin() {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("10000000")));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $10,000,000 per bitcoin");
}

#[test]
fn spot_is_coinbases_price_when_its_ticker_is_1_millisecond_under_5_minutes_old() {
    let ticker = coinbase_ticker_at("80000").replace(ASKED_ON_COINBASE, "2026-12-15T19:04:07.001Z");
    let reply = check_dollar_price(&coinbase(Answer::ok(ticker)), &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $80,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbase_answers_status_503() {
    let coinbase = coinbase(Answer::status_503(coinbase_ticker_at("80000")));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbase_answers_with_an_html_page() {
    let coinbase = coinbase(Answer::ok("<!DOCTYPE html><title>Coinbase</title>"));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbases_is_999_per_bitcoin() {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("999")));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbases_is_10_000_001_per_bitcoin() {
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("10000001")));
    let reply = check_dollar_price(&coinbase, &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbases_ticker_is_5_minutes_old() {
    let ticker = coinbase_ticker_at("80000").replace(ASKED_ON_COINBASE, "2026-12-15T19:04:07Z");
    let reply = check_dollar_price(&coinbase(Answer::ok(ticker)), &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbases_ticker_has_no_time() {
    let time = format!(r#","time":"{ASKED_ON_COINBASE}""#);
    let ticker = coinbase_ticker_at("80000").replace(&time, "");
    let reply = check_dollar_price(&coinbase(Answer::ok(ticker)), &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_price_when_coinbases_ticker_has_no_price() {
    let ticker = coinbase_ticker_at("80000").replace(r#""price":"80000","#, "");
    let reply = check_dollar_price(&coinbase(Answer::ok(ticker)), &kraken_at_100_000());
    assert_eq!(reply.lines[0], "Spot: $100,000 per bitcoin");
}

#[test]
fn spot_is_krakens_latest_trade_price_to_the_nearest_whole_dollar_a_half_rounded_up() {
    let coinbase = coinbase(Answer::status_503(coinbase_ticker_at("80000")));
    let kraken = kraken(Answer::ok(kraken_ticker_at("100000.50000")));
    let reply = check_dollar_price(&coinbase, &kraken);
    assert_eq!(reply.lines[0], "Spot: $100,001 per bitcoin");
}

#[test]
fn there_is_no_price_when_coinbase_and_kraken_both_answer_status_503() {
    let coinbase = coinbase(Answer::status_503(coinbase_ticker_at("80000")));
    let kraken = kraken(Answer::status_503(kraken_ticker_at("100000.00000")));
    let reply = check_dollar_price(&coinbase, &kraken);
    assert_eq!(reply.lines[0], "There is no price now.");
}

#[test]
fn there_is_no_price_when_coinbase_gives_none_and_krakens_ticker_is_for_another_market() {
    let coinbase = coinbase(Answer::status_503(coinbase_ticker_at("80000")));
    let ticker_for_eth_usd = kraken_ticker_at("3000.00000").replace("XXBTZUSD", "XETHZUSD");
    let reply = check_dollar_price(&coinbase, &kraken(Answer::ok(ticker_for_eth_usd)));
    assert_eq!(reply.lines[0], "There is no price now.");
}

#[test]
fn on_a_rupee_desk_spot_is_coindcxs_price_and_coinbase_and_kraken_get_no_request() {
    let coindcx = coindcx(Answer::ok(coindcx_trade_at("8000000")));
    let coinbase = coinbase(Answer::ok(coinbase_ticker_at("80000")));
    let kraken = kraken_at_100_000();
    let zebpay = zebpay_at_10_000_000();
    let reply = check_price_on(Currency::Rupees, [&coindcx, &zebpay, &coinbase, &kraken]);
    let asked = [requests(&coinbase), requests(&kraken)];
    assert_eq!(
        (reply.lines[0].as_str(), asked),
        ("Spot: Rs. 80,00,000 per bitcoin", [0, 0])
    );
}
