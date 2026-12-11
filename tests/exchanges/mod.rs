//! Fake CoinDCX and Zebpay on loopback, so the HTTP price oracle runs real.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

/// CoinDCX's latest BTCINR trade.
pub const COINDCX_TRADE: &str = "/market_data/trade_history?pair=I-BTC_INR&limit=1";
/// Zebpay's BTC-INR ticker.
pub const ZEBPAY_TICKER: &str = "/pro/v1/market/BTC-INR/ticker";

#[derive(Debug)]
pub struct Exchange {
    origin: String,
}

#[derive(Debug)]
enum Answer {
    /// Status 200 and this body for `target`, and status 404 for any other request.
    Body {
        target: &'static str,
        body: String,
    },
    Status(u16),
    Nothing,
}

impl Exchange {
    /// CoinDCX with its latest BTCINR trade at `price`, as CoinDCX writes it.
    pub fn coindcx_trade_at(price: &str) -> Self {
        let body =
            format!(r#"[{{"p":{price},"q":0.000209,"s":"BTCINR","T":1797023773000,"m":false}}]"#);
        Self::serve(Answer::Body {
            target: COINDCX_TRADE,
            body,
        })
    }

    /// Zebpay with market price `market`, buy price 10,050,000, and sell price 9,950,000.
    pub fn zebpay_market_at(market: &str) -> Self {
        let body = format!(
            r#"{{"buy":"10050000.00","sell":"9950000.00","market":"{market}","volumeEx":0.20842866,"volumeQt":0.79918566,"pricechange":"-1.02","24hoursHigh":"10100000.00","24hoursLow":"9900000","quickTradePrice":"10010000.00","pair":"BTC-INR","virtualCurrency":"BTC","currency":"INR","volume":1.00761432,"quickTradePriceChange":"-0.39"}}"#
        );
        Self::serve(Answer::Body {
            target: ZEBPAY_TICKER,
            body,
        })
    }

    /// Answers every request with `status` and no body.
    pub fn answering_status(status: u16) -> Self {
        Self::serve(Answer::Status(status))
    }

    /// Takes each connection and never answers.
    pub fn not_answering() -> Self {
        Self::serve(Answer::Nothing)
    }

    /// `http://127.0.0.1:` and its port.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    fn serve(answer: Answer) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            let mut held = vec![];
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let target = request_target(&stream);
                match &answer {
                    Answer::Body { target: at, body } if target == *at => {
                        respond(&mut stream, 200, body);
                    }
                    Answer::Body { .. } => respond(&mut stream, 404, ""),
                    Answer::Status(status) => respond(&mut stream, *status, ""),
                    Answer::Nothing => held.push(stream),
                }
            }
        });
        Self { origin }
    }
}

/// The request line's target, read up to the blank line that ends the request's head.
fn request_target(stream: &TcpStream) -> String {
    let mut lines = BufReader::new(stream).lines().map_while(Result::ok);
    let first = lines.next().unwrap_or_default();
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    first.split(' ').nth(1).unwrap_or_default().to_owned()
}

fn respond(stream: &mut TcpStream, status: u16, body: &str) {
    let response = format!(
        "HTTP/1.1 {status} Fake\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}
