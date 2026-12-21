mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::{Answer, Reason};
use bitcoin_buddy::application::{Bb, Due, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{CustodyMode, Offering, Recorded, Screenshot, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{File, Message, NewIntroduction, NewP1, SendFile, Sender};
use bitcoin_buddy::ports::PriceOracle;
use onboarded::add_onboarded;
use sends::{answer_sends, answer_sends_until, answer_sends_with_files};
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const BEA: &str = "+910000000002";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const OFFER_TO_WREN: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const OFFER_TO_CID: &str = "\
Rs. 33,520 — 400,000 sats at Rs. 83,80,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const OFFER_OF_10000: &str = "\
Rs. 10,000 — 119,047 sats at Rs. 84,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const OFFERED_LOT_1_RECORDED: &str = "\
Lot 1 recorded.
Lot 1: offered
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

const PAY_46480: &str = "\
Pay Rs. 46,480 to p2-lot@fixture.
1. I've paid
2. Cancel";

type Send = (Time, String, String, Option<SendFile>);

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

fn cid() -> NewP1 {
    NewP1 {
        signal_number: CID.parse().unwrap(),
        display_name: "Cid".to_owned(),
        nickname: "West".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: Some(NewIntroduction {
            referring_p1: WREN.parse().unwrap(),
            referral_share: Some("50%".parse().unwrap()),
        }),
        default_trade_amount: 33_520.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn a_p1_at_5_percent_with_default_trade_amount_10000() -> NewP1 {
    NewP1 {
        introduction: None,
        default_trade_amount: 10_000.into(),
        ..cid()
    }
}

fn bea() -> NewP1 {
    NewP1 {
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn rate_png() -> File {
    File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn held_rate_png() -> SendFile {
    SendFile::Held(rate_png())
}

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered_lot() -> Recorded {
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png()).unwrap()),
        ..worked_lot()
    }
}

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn send(to: &str, body: &str, file: Option<SendFile>, at: i64) -> Send {
    (Time(at), to.to_owned(), body.to_owned(), file)
}

fn sends(bb: &mut Bb) -> Vec<Send> {
    answer_sends_until(bb, None, Time(15_000))
}

fn reserved_fiat(bb: &Bb) -> Vec<u64> {
    let lots = bb.lots().unwrap();
    let reserved = lots.iter().map(|(_, lot)| lot.reserved_fiat().get());
    reserved.collect()
}

fn opens_a_sale_of_46480(bb: &mut Bb, p1: &str) {
    opens_a_sale_of(bb, p1, 46_480);
}

fn opens_a_sale_of(bb: &mut Bb, p1: &str, fiat: u64) -> SaleRef {
    let request = Request::Fiat(fiat.into());
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let destination = Some(ADDRESS.parse().unwrap());
    let outcome = bb.open_sale(&p1.parse().unwrap(), request, destination, Time(0), &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = outcome.unwrap() else {
        panic!("no sale of {fiat} opened");
    };
    sale
}

fn reply_to(bb: &mut Bb, p1: &str, text: &str) -> Option<(String, Option<SendFile>)> {
    let message = Message {
        sender: Sender::Other(p1.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    let sent = answer_sends_with_files(bb, None).into_iter();
    let to_p1 = sent.filter(|(to, ..)| to == p1);
    to_p1.map(|(_, body, file)| (body, file)).next_back()
}

fn p2_message(text: Option<&str>, files: Vec<File>) -> Message {
    Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: text.map(str::to_owned),
        files,
    }
}

fn p2_at_the_confirm_of_the_offered_lot(bb: &mut Bb, oracle: &impl PriceOracle) {
    let steps = [
        "menu",
        "3",
        "1",
        "1066666",
        "7500000",
        "8000000",
        "1",
        "p2-lot@fixture",
        "1",
    ];
    let mut messages: Vec<_> = steps.map(|text| p2_message(Some(text), vec![])).into();
    messages.push(p2_message(None, vec![rate_png()]));
    messages.push(p2_message(Some("2"), vec![]));
    for message in messages {
        bb.receive(&message, &FakeClock::new(Time(0)), oracle)
            .unwrap();
        answer_sends(bb);
    }
}

fn p2_confirms(bb: &mut Bb, oracle: &impl PriceOracle) {
    bb.receive(
        &p2_message(Some("1"), vec![]),
        &FakeClock::new(Time(0)),
        oracle,
    )
    .unwrap();
}

fn reject_the_next_send(bb: &mut Bb, to: &str) {
    let Due::Send(send) = bb.due(Time(0)).unwrap() else {
        panic!("a send is queued");
    };
    assert_eq!(send.to(), &to.parse().unwrap(), "the next send is to {to}");
    let rejected = Answer::Rejected {
        code: -1,
        message: "Failed to send message".to_owned(),
        reason: Reason::Other,
    };
    bb.answered(send, &rejected, Time(0)).unwrap();
}

fn wren_on_her_offer(folder: &Folder) -> Bb {
    let mut bb = open(folder);
    add_onboarded(&mut bb, wren());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends(&mut bb);
    bb
}

#[test]
fn confirming_the_worked_lot_not_offered_sends_no_offer() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    assert_eq!(sends(&mut bb), []);
}

#[test]
fn p2_s_confirm_of_the_offered_lot_at_spot_10000000_sends_wren_and_cid_their_offers_15_seconds_apart_with_rate_png_and_none_to_deactivated_bea()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, bea());
    bb.deactivate_p1(&BEA.parse().unwrap()).unwrap().unwrap();
    add_onboarded(&mut bb, cid());
    let oracle = FixedSpot::new(Some(spot(10_000_000)));
    p2_at_the_confirm_of_the_offered_lot(&mut bb, &oracle);
    p2_confirms(&mut bb, &oracle);
    assert_eq!(
        (sends(&mut bb), reserved_fiat(&bb)),
        (
            vec![
                send(WREN, OFFER_TO_WREN, Some(held_rate_png()), 0),
                send(P2, OFFERED_LOT_1_RECORDED, None, 0),
                send(CID, OFFER_TO_CID, Some(held_rate_png()), 15_000),
            ],
            vec![0]
        )
    );
}

#[test]
fn a_p1_who_has_not_finished_onboarding_gets_no_offer() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.add_p1(wren()).unwrap().unwrap();
    answer_sends(&mut bb);
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    assert_eq!(sends(&mut bb), []);
}

#[test]
fn with_wren_s_open_sale_of_46480_on_another_lot_her_offer_is_not_sent_and_cid_s_is_and_reserved_fiat_stays_46480()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    opens_a_sale_of_46480(&mut bb, WREN);
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    assert_eq!(
        (sends(&mut bb), reserved_fiat(&bb)),
        (
            vec![send(CID, OFFER_TO_CID, Some(held_rate_png()), 0)],
            vec![46_480, 0]
        )
    );
}

#[test]
fn wren_s_queued_offer_is_removed_when_she_opens_a_sale_of_46480_on_the_open_lot_and_reserved_fiat_stays_46480()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    opens_a_sale_of_46480(&mut bb, WREN);
    assert_eq!(
        (
            sends(&mut bb),
            reserved_fiat(&bb),
            reply_to(&mut bb, WREN, "5"),
            reply_to(&mut bb, WREN, "buy"),
        ),
        (
            vec![send(CID, OFFER_TO_CID, Some(held_rate_png()), 15_000)],
            vec![46_480, 0],
            None,
            Some((PAY_46480.to_owned(), None)),
        )
    );
}

#[test]
fn an_offer_to_a_p1_at_5_percent_with_default_trade_amount_10000_is_119047_sats_at_8400000_and_reserves_nothing()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, a_p1_at_5_percent_with_default_trade_amount_10000());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    assert_eq!(
        (sends(&mut bb), reserved_fiat(&bb)),
        (
            vec![send(CID, OFFER_OF_10000, Some(held_rate_png()), 0)],
            vec![0]
        )
    );
}

fn offers_after_a_completed_purchase(p1: &str, fiat: u64, now: i64) -> Vec<(String, i64)> {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let sale = opens_a_sale_of(&mut bb, p1, fiat);
    bb.confirm_fiat(sale, Time(0)).unwrap();
    answer_sends(&mut bb);
    bb.record_lot(offered_lot(), Time(now)).unwrap();
    let sent = answer_sends_until(&mut bb, None, Time(now + 15_000)).into_iter();
    let first_line = |body: String| body.lines().next().unwrap().to_owned();
    sent.map(|(at, _, body, _)| (first_line(body), at.0 - now))
        .collect()
}

#[test]
fn with_a_completed_purchase_of_10000_in_the_30_days_wren_s_offer_of_46480_is_561352_sats_at_8280000()
 {
    let offers = offers_after_a_completed_purchase(WREN, 10_000, 0);
    assert_eq!(
        offers[0].0,
        "Rs. 46,480 — 561,352 sats at Rs. 82,80,000 per bitcoin"
    );
}

#[test]
fn a_completed_purchase_of_20000_confirmed_719_hours_59_minutes_50_seconds_before_the_lot_is_outside_the_30_days_of_cid_s_offer_due_15_seconds_after_it()
 {
    let now = ((719 * 60 + 59) * 60 + 50) * 1_000;
    let offers = offers_after_a_completed_purchase(CID, 20_000, now);
    let first_line = "Rs. 33,520 — 400,000 sats at Rs. 83,80,000 per bitcoin";
    assert_eq!(offers[1], (first_line.to_owned(), 15_000));
}

#[test]
fn with_wren_s_open_sale_of_46480_buy_shows_that_sale_and_her_offer_is_dropped_while_cid_s_is_sent()
{
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    opens_a_sale_of_46480(&mut bb, WREN);
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    assert_eq!(
        (
            sends(&mut bb),
            reply_to(&mut bb, WREN, "buy"),
            reserved_fiat(&bb)
        ),
        (
            vec![send(CID, OFFER_TO_CID, Some(held_rate_png()), 0)],
            Some((PAY_46480.to_owned(), None)),
            vec![46_480, 0]
        )
    );
}

#[test]
fn p2_s_confirm_sends_wren_her_offer_with_rate_png_without_a_wake_word() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    p2_at_the_confirm_of_the_offered_lot(&mut bb, &NoSpot);
    p2_confirms(&mut bb, &NoSpot);
    assert_eq!(
        sends(&mut bb),
        [
            send(WREN, OFFER_TO_WREN, Some(held_rate_png()), 0),
            send(P2, OFFERED_LOT_1_RECORDED, None, 0),
        ]
    );
}

#[test]
fn zero_on_the_offer_replies_trade_or_buy_opens_the_menu_and_reserves_nothing() {
    let folder = Folder::fresh();
    let mut bb = wren_on_her_offer(&folder);
    assert_eq!(
        (reply_to(&mut bb, WREN, "0"), reserved_fiat(&bb)),
        (
            Some(("trade or buy opens the menu".to_owned(), None)),
            vec![0]
        )
    );
}

#[test]
fn a_digit_not_on_the_offer_repeats_it_with_rate_png() {
    let folder = Folder::fresh();
    let mut bb = wren_on_her_offer(&folder);
    assert_eq!(
        reply_to(&mut bb, WREN, "9"),
        Some((OFFER_TO_WREN.to_owned(), Some(held_rate_png())))
    );
}

#[test]
fn other_text_on_the_offer_gets_no_reply_and_the_offer_stays() {
    let folder = Folder::fresh();
    let mut bb = wren_on_her_offer(&folder);
    assert_eq!(
        (
            reply_to(&mut bb, WREN, "hello"),
            reply_to(&mut bb, WREN, "9")
        ),
        (
            None,
            Some((OFFER_TO_WREN.to_owned(), Some(held_rate_png())))
        )
    );
}

#[test]
fn one_on_the_offer_prompts_for_one_bitcoin_address_and_reserves_nothing() {
    let folder = Folder::fresh();
    let mut bb = wren_on_her_offer(&folder);
    assert_eq!(
        (reply_to(&mut bb, WREN, "1"), reserved_fiat(&bb)),
        (Some((ADDRESS_PROMPT.to_owned(), None)), vec![0])
    );
}

#[test]
fn when_signal_cli_rejects_wren_s_offer_bb_drops_it_and_her_trade_shows_the_p1_menu() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    reject_the_next_send(&mut bb, WREN);
    assert_eq!(
        reply_to(&mut bb, WREN, "trade"),
        Some((P1_MENU.to_owned(), None))
    );
}

#[test]
fn when_signal_cli_rejects_the_offer_s_address_prompt_the_offer_stays_and_wren_s_trade_shows_the_prompt_again()
 {
    let folder = Folder::fresh();
    let mut bb = wren_on_her_offer(&folder);
    let one = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some("1".to_owned()),
        files: vec![],
    };
    bb.receive(&one, &FakeClock::new(Time(0)), &NoSpot).unwrap();
    reject_the_next_send(&mut bb, WREN);
    assert_eq!(
        (
            reply_to(&mut bb, WREN, "trade"),
            reply_to(&mut bb, WREN, "0")
        ),
        (
            Some((ADDRESS_PROMPT.to_owned(), None)),
            Some((OFFER_TO_WREN.to_owned(), Some(held_rate_png())))
        )
    );
}

#[test]
fn when_signal_cli_rejects_an_announcement_to_wren_on_her_offer_the_offer_stays() {
    let folder = Folder::fresh();
    let mut bb = wren_on_her_offer(&folder);
    for text in ["menu", "4", "3", "Desk note", "2"] {
        bb.receive(
            &p2_message(Some(text), vec![]),
            &FakeClock::new(Time(0)),
            &NoSpot,
        )
        .unwrap();
        answer_sends(&mut bb);
    }
    bb.receive(
        &p2_message(Some("1"), vec![]),
        &FakeClock::new(Time(0)),
        &NoSpot,
    )
    .unwrap();
    reject_the_next_send(&mut bb, WREN);
    answer_sends(&mut bb);
    assert_eq!(
        reply_to(&mut bb, WREN, "0"),
        Some(("trade or buy opens the menu".to_owned(), None))
    );
}
