mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::pricing::NoSale;
use bitcoin_buddy::domain::{File, Message, NewP1, P1Id, Sender};
use bitcoin_buddy::ports::PriceOracle;
use onboarded::add_onboarded;
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";
const CID: &str = "+910000000003";
const WREN: &str = "+910000000005";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const TWENTY_FOUR_HOURS: Time = Time(24 * 60 * 60 * 1_000);

const TO_THE_PROMPT: &str = "menu 6 2";
const TO_ADD_S_DEFAULT_TRADE_AMOUNT_PROMPT: &str = "menu 4 1 +910000000001 Ada North 3 2";
const TO_ADA_S_DEFAULT_TRADE_AMOUNT_PROMPT: &str = "menu 4 2 1 1";

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
0. Go back";

const PROMPT: &str = "\
Enter the default minimum buy, like 2,500.
0. Go back";

const SET: &str = "\
Default minimum buy set.
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
0. Go back";

const BELOW_THE_LOWEST: &str = "\
That is below the lowest default minimum buy of Rs. 1,000.
Enter the default minimum buy, like 2,500.
0. Go back";

const ABOVE_THE_MAXIMUM_BUY: &str = "\
That is above the maximum buy of Rs. 50,000.
Enter the default minimum buy, like 2,500.
0. Go back";

const NOT_ACCEPTED: &str = "\
That was not accepted.
Enter the default minimum buy, like 2,500.
0. Go back";

const AN_OPEN_SALE: &str = "\
There is an open sale.
Enter the default minimum buy, like 2,500.
0. Go back";

const AN_OFFER_AND_AN_OFFERED_LOT: &str = "\
An offer has not been accepted and has not expired.
A lot is offered.
Enter the default minimum buy, like 2,500.
0. Go back";

const AN_OFFERED_LOT: &str = "\
A lot is offered.
Enter the default minimum buy, like 2,500.
0. Go back";

const AN_OPEN_LOT: &str = "\
A lot is open.
Enter the default minimum buy, like 2,500.
0. Go back";

const OFFER_TO_WREN: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const BUY_BELOW_2500: &str = "\
That is below the default minimum buy of Rs. 2,500.
2. Change amount
0. Go back";

const SATS_NOT_AVAILABLE: &str = "\
Sats are not available for sale now.
0. Go back";

const ADD_LIQUIDITY: &str =
    "Sats are not available for sale now. Add liquidity by recording an open lot.";

const ADD_BELOW_2500: &str = "\
That is below the default minimum buy of Rs. 2,500.
6/8 Enter the default trade amount, like 10,000.
0. Go back";

const ADA_BELOW_2500: &str = "\
That is below the default minimum buy of Rs. 2,500.
Enter the default trade amount, like 10,000.
0. Go back";

fn ada() -> NewP1 {
    NewP1 {
        signal_number: ADA.parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn bea() -> NewP1 {
    NewP1 {
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
        ..ada()
    }
}

fn cid() -> NewP1 {
    NewP1 {
        signal_number: CID.parse().unwrap(),
        display_name: "Cid".to_owned(),
        nickname: "West".to_owned(),
        ..ada()
    }
}

/// The worked self-custody P1.
fn wren() -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
        ..ada()
    }
}

fn with_default_trade_amount(p1: NewP1, fiat: u64) -> NewP1 {
    NewP1 {
        default_trade_amount: fiat.into(),
        ..p1
    }
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn at_8000000() -> FixedSpot {
    FixedSpot::new(Some(per_bitcoin(8_000_000)))
}

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered_lot() -> Recorded {
    let rate_png = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png).unwrap()),
        ..worked_lot()
    }
}

/// A fresh desk where P2 picked rupees.
fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    (folder, bb)
}

fn with_default_minimum_buy_2500() -> (Folder, Bb) {
    let (folder, mut bb) = fresh();
    confirm(&mut bb, 2_500);
    (folder, bb)
}

/// None has finished onboarding, so none gets an offer.
fn with_three_p1s() -> (Folder, Bb) {
    let (folder, mut bb) = fresh();
    for (p1, fiat) in [(ada(), 1_000), (bea(), 1_000), (cid(), 5_000)] {
        bb.add_p1(with_default_trade_amount(p1, fiat))
            .unwrap()
            .unwrap();
    }
    bb.deactivate_p1(&BEA.parse().unwrap()).unwrap().unwrap();
    answer_sends(&mut bb);
    (folder, bb)
}

fn confirm(bb: &mut Bb, fiat: u64) {
    bb.set_default_minimum_buy(fiat.into(), Time(0)).unwrap();
}

fn minimum(bb: &Bb) -> u64 {
    bb.default_minimum_buy().unwrap().get().get()
}

fn amounts(bb: &Bb) -> Vec<u64> {
    let p1s = bb.p1s().unwrap();
    let amounts = p1s.iter().map(|(_, p1)| p1.default_trade_amount.get());
    amounts.map(Fiat::get).collect()
}

fn records(bb: &mut Bb, lot: Recorded) {
    bb.record_lot(lot, Time(0)).unwrap().unwrap();
}

fn records_an_external_sale(bb: &mut Bb, sats: u64, fiat: u64) {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .unwrap();
}

/// The P1 with Signal number `p1` names `fiat` at spot 8,000,000 per bitcoin. A custody P1 keeps no
/// destination.
fn names(bb: &mut Bb, p1: &str, fiat: u64) -> SaleOutcome {
    let request = Request::Fiat(fiat.into());
    let destination = Some(DESTINATION.parse().unwrap());
    let oracle = at_8000000();
    bb.open_sale(&p1.parse().unwrap(), request, destination, Time(0), &oracle)
        .unwrap()
        .unwrap()
}

/// An open sale on the worked lot, which is closing, so no lot is offered or open.
fn an_open_sale(bb: &mut Bb) {
    records(bb, worked_lot());
    records_an_external_sale(bb, 419_000, 33_520);
    names(bb, CID, 46_480);
}

fn reserved_fiat_and_state(bb: &Bb) -> Vec<(u64, LotState)> {
    let lots = bb.lots().unwrap();
    let each = lots.iter();
    each.map(|(_, lot)| (lot.reserved_fiat().get(), lot.state()))
        .collect()
}

fn send(bb: &mut Bb, sender: &Sender, text: &str, oracle: &impl PriceOracle) -> Option<String> {
    let message = Message {
        sender: sender.clone(),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), oracle)
        .unwrap();
    answer_sends(bb).pop()
}

/// The reply to the last of `messages`.
fn from_p2(bb: &mut Bb, messages: &str) -> String {
    let p2 = Sender::P2(P2.parse().unwrap());
    let replies = messages.split(' ').map(|text| send(bb, &p2, text, &NoSpot));
    replies.last().flatten().expect("a reply")
}

/// The reply to the last of `messages`, at spot 8,000,000 per bitcoin.
fn from_wren(bb: &mut Bb, messages: &str) -> String {
    let wren = Sender::Other(WREN.parse().unwrap());
    let replies = messages
        .split(' ')
        .map(|text| send(bb, &wren, text, &at_8000000()));
    replies.last().flatten().expect("a reply")
}

fn at_the_prompt(bb: &mut Bb, text: &str) -> (String, u64) {
    from_p2(bb, TO_THE_PROMPT);
    let reply = from_p2(bb, text);
    (reply, minimum(bb))
}

#[test]
fn before_any_confirm_the_default_minimum_buy_is_1000() {
    let (_folder, bb) = fresh();
    assert_eq!(minimum(&bb), 1_000);
}

#[test]
fn confirming_999_leaves_the_default_minimum_buy_1000() {
    let (_folder, mut bb) = fresh();
    confirm(&mut bb, 999);
    assert_eq!(minimum(&bb), 1_000);
}

/// The external sale leaves the lot settlement pending, so the offer alone blocks the confirm.
#[test]
fn with_an_offer_of_46480_sent_confirming_50000_leaves_the_default_minimum_buy_1000_and_the_offer_46480()
 {
    let (_folder, mut bb) = fresh();
    add_onboarded(&mut bb, wren());
    records(&mut bb, offered_lot());
    answer_sends(&mut bb);
    records_an_external_sale(&mut bb, 1_000_000, 80_000);

    confirm(&mut bb, 50_000);

    assert_eq!(
        (minimum(&bb), from_wren(&mut bb, "9")),
        (1_000, OFFER_TO_WREN.to_owned())
    );
}

#[test]
fn with_an_offer_expired_24_hours_after_its_lot_was_offered_confirming_2500_replaces_the_default_minimum_buy()
 {
    let (_folder, mut bb) = fresh();
    add_onboarded(&mut bb, wren());
    records(&mut bb, offered_lot());
    answer_sends(&mut bb);
    records_an_external_sale(&mut bb, 1_000_000, 80_000);

    bb.set_default_minimum_buy(2_500.into(), TWENTY_FOUR_HOURS)
        .unwrap();

    assert_eq!(minimum(&bb), 2_500);
}

#[test]
fn confirming_2500_raises_an_active_p1s_default_trade_amount_of_1000_and_not_a_deactivated_p1s_or_5000()
 {
    let (_folder, mut bb) = with_three_p1s();
    confirm(&mut bb, 2_500);
    assert_eq!(
        (minimum(&bb), amounts(&bb)),
        (2_500, vec![2_500, 1_000, 5_000])
    );
}

#[test]
fn confirming_1000_after_2500_leaves_each_default_trade_amount() {
    let (_folder, mut bb) = with_three_p1s();
    confirm(&mut bb, 2_500);
    confirm(&mut bb, 1_000);
    assert_eq!(
        (minimum(&bb), amounts(&bb)),
        (1_000, vec![2_500, 1_000, 5_000])
    );
}

#[test]
fn with_an_open_sale_confirming_2500_leaves_the_default_minimum_buy_and_each_default_trade_amount()
{
    let (_folder, mut bb) = with_three_p1s();
    an_open_sale(&mut bb);
    confirm(&mut bb, 2_500);
    assert_eq!(
        (minimum(&bb), amounts(&bb)),
        (1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn with_an_open_lot_confirming_2500_leaves_the_default_minimum_buy_and_each_default_trade_amount() {
    let (_folder, mut bb) = with_three_p1s();
    records(&mut bb, worked_lot());
    confirm(&mut bb, 2_500);
    assert_eq!(
        (minimum(&bb), amounts(&bb)),
        (1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn with_an_offered_lot_confirming_2500_leaves_the_default_minimum_buy_and_each_default_trade_amount()
 {
    let (_folder, mut bb) = with_three_p1s();
    records(&mut bb, offered_lot());
    confirm(&mut bb, 2_500);
    assert_eq!(
        (minimum(&bb), amounts(&bb)),
        (1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn confirming_50001_leaves_the_default_minimum_buy_and_each_default_trade_amount() {
    let (_folder, mut bb) = with_three_p1s();
    confirm(&mut bb, 50_001);
    assert_eq!(
        (minimum(&bb), amounts(&bb)),
        (1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn desk_2_prompts_for_the_default_minimum_buy_and_0_there_shows_desk() {
    let (_folder, mut bb) = fresh();
    let prompt = from_p2(&mut bb, TO_THE_PROMPT);
    let back = from_p2(&mut bb, "0");
    assert_eq!((prompt, back), (PROMPT.to_owned(), DESK.to_owned()));
}

#[test]
fn p2_sets_the_default_minimum_buy_to_2500_from_desk() {
    let (_folder, mut bb) = fresh();
    assert_eq!(at_the_prompt(&mut bb, "2500"), (SET.to_owned(), 2_500));
}

#[test]
fn p2_sets_the_default_minimum_buy_to_2500_from_desk_with_a_comma() {
    let (_folder, mut bb) = fresh();
    assert_eq!(at_the_prompt(&mut bb, "2,500"), (SET.to_owned(), 2_500));
}

#[test]
fn the_prompt_repeats_on_999_and_says_below_the_lowest_default_minimum_buy() {
    let (_folder, mut bb) = fresh();
    assert_eq!(
        at_the_prompt(&mut bb, "999"),
        (BELOW_THE_LOWEST.to_owned(), 1_000)
    );
}

#[test]
fn the_prompt_repeats_on_50001_and_says_above_the_maximum_buy() {
    let (_folder, mut bb) = fresh();
    assert_eq!(
        at_the_prompt(&mut bb, "50001"),
        (ABOVE_THE_MAXIMUM_BUY.to_owned(), 1_000)
    );
}

#[test]
fn the_prompt_repeats_on_abc() {
    let (_folder, mut bb) = fresh();
    assert_eq!(
        at_the_prompt(&mut bb, "abc"),
        (NOT_ACCEPTED.to_owned(), 1_000)
    );
}

#[test]
fn with_an_open_sale_the_prompt_repeats_on_999_and_says_below_the_lowest_default_minimum_buy() {
    let (_folder, mut bb) = with_three_p1s();
    an_open_sale(&mut bb);
    assert_eq!(
        at_the_prompt(&mut bb, "999"),
        (BELOW_THE_LOWEST.to_owned(), 1_000)
    );
}

#[test]
fn with_an_open_sale_the_prompt_repeats_on_50001_and_says_above_the_maximum_buy() {
    let (_folder, mut bb) = with_three_p1s();
    an_open_sale(&mut bb);
    assert_eq!(
        at_the_prompt(&mut bb, "50001"),
        (ABOVE_THE_MAXIMUM_BUY.to_owned(), 1_000)
    );
}

#[test]
fn with_an_open_sale_the_prompt_repeats_on_2500_and_says_there_is_an_open_sale() {
    let (_folder, mut bb) = with_three_p1s();
    an_open_sale(&mut bb);
    assert_eq!(
        at_the_prompt(&mut bb, "2500"),
        (AN_OPEN_SALE.to_owned(), 1_000)
    );
}

#[test]
fn with_an_offered_lot_and_an_offer_the_prompt_repeats_on_2500_and_says_each_is_there() {
    let (_folder, mut bb) = fresh();
    add_onboarded(&mut bb, wren());
    records(&mut bb, offered_lot());
    answer_sends(&mut bb);
    assert_eq!(
        at_the_prompt(&mut bb, "2500"),
        (AN_OFFER_AND_AN_OFFERED_LOT.to_owned(), 1_000)
    );
}

#[test]
fn with_an_open_lot_the_prompt_repeats_on_2500_and_says_a_lot_is_open() {
    let (_folder, mut bb) = fresh();
    records(&mut bb, worked_lot());
    assert_eq!(
        at_the_prompt(&mut bb, "2500"),
        (AN_OPEN_LOT.to_owned(), 1_000)
    );
}

#[test]
fn with_an_offered_lot_the_prompt_repeats_on_2500_and_says_a_lot_is_offered() {
    let (_folder, mut bb) = fresh();
    records(&mut bb, offered_lot());
    assert_eq!(
        at_the_prompt(&mut bb, "2500"),
        (AN_OFFERED_LOT.to_owned(), 1_000)
    );
}

#[test]
fn at_the_default_minimum_buy_2500_default_trade_amount_2499_does_not_add_a_p1() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    let added = bb.add_p1(with_default_trade_amount(ada(), 2_499)).unwrap();
    assert_eq!((added, amounts(&bb)), (None, vec![]));
}

#[test]
fn at_the_default_minimum_buy_2500_default_trade_amount_2500_adds_a_p1() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    let added = bb.add_p1(with_default_trade_amount(ada(), 2_500)).unwrap();
    assert_eq!((added, amounts(&bb)), (Some(P1Id(1)), vec![2_500]));
}

#[test]
fn at_the_default_minimum_buy_2500_confirming_default_trade_amount_2499_for_bea_leaves_5000() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    bb.add_p1(bea()).unwrap().unwrap();
    let set = bb.set_default_trade_amount(&BEA.parse().unwrap(), 2_499.into());
    assert_eq!((set.unwrap(), amounts(&bb)), (None, vec![5_000]));
}

#[test]
fn at_the_default_minimum_buy_2500_confirming_default_trade_amount_2500_for_bea_records_2500() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    bb.add_p1(bea()).unwrap().unwrap();
    let set = bb.set_default_trade_amount(&BEA.parse().unwrap(), 2_500.into());
    assert_eq!((set.unwrap(), amounts(&bb)), (Some(P1Id(1)), vec![2_500]));
}

#[test]
fn at_the_default_minimum_buy_2500_naming_2499_opens_no_sale_and_the_worked_lot_stays_open() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    bb.add_p1(wren()).unwrap().unwrap();
    records(&mut bb, worked_lot());
    let outcome = names(&mut bb, WREN, 2_499);
    assert_eq!(
        (outcome, reserved_fiat_and_state(&bb)),
        (
            SaleOutcome::NoSale(NoSale::BelowDefaultMinimumBuy(2_500.into())),
            vec![(0, LotState::Open)]
        )
    );
}

#[test]
fn at_the_default_minimum_buy_2500_other_amount_2499_says_below_it_and_shows_no_confirm() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    add_onboarded(&mut bb, wren());
    records(&mut bb, worked_lot());
    let reply = from_wren(&mut bb, "trade 1 5 2499");
    assert_eq!(
        (reply, reserved_fiat_and_state(&bb)),
        (BUY_BELOW_2500.to_owned(), vec![(0, LotState::Open)])
    );
}

#[test]
fn at_the_default_minimum_buy_2500_with_two_offered_lots_other_amount_2499_says_sats_are_not_available_and_tells_p2_to_add_liquidity()
 {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    add_onboarded(&mut bb, wren());
    records(&mut bb, offered_lot());
    records(&mut bb, offered_lot());
    from_p2(&mut bb, "menu");
    from_wren(&mut bb, "trade 1 5");
    let message = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some("2499".to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), &at_8000000())
        .unwrap();
    let mut sends = answer_sends_with_recipients(&mut bb);
    sends.sort();
    assert_eq!(
        sends,
        [
            (P2.to_owned(), ADD_LIQUIDITY.to_owned()),
            (WREN.to_owned(), SATS_NOT_AVAILABLE.to_owned())
        ]
    );
}

#[test]
fn at_the_default_minimum_buy_2500_add_repeats_the_default_trade_amount_prompt_on_2499() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    from_p2(&mut bb, TO_ADD_S_DEFAULT_TRADE_AMOUNT_PROMPT);
    let reply = from_p2(&mut bb, "2499");
    assert_eq!(
        (reply, amounts(&bb)),
        (ADD_BELOW_2500.to_owned(), Vec::new())
    );
}

#[test]
fn at_the_default_minimum_buy_2500_add_records_default_trade_amount_2500() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    from_p2(&mut bb, TO_ADD_S_DEFAULT_TRADE_AMOUNT_PROMPT);
    from_p2(&mut bb, "2500 1 1");
    assert_eq!(amounts(&bb), [2_500]);
}

#[test]
fn at_the_default_minimum_buy_2500_adas_default_trade_amount_prompt_repeats_on_2499_and_leaves_10000()
 {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    bb.add_p1(ada()).unwrap().unwrap();
    from_p2(&mut bb, TO_ADA_S_DEFAULT_TRADE_AMOUNT_PROMPT);
    let reply = from_p2(&mut bb, "2499");
    assert_eq!(
        (reply, amounts(&bb)),
        (ADA_BELOW_2500.to_owned(), vec![10_000])
    );
}

#[test]
fn at_the_default_minimum_buy_2500_adas_default_trade_amount_prompt_records_2500() {
    let (_folder, mut bb) = with_default_minimum_buy_2500();
    bb.add_p1(ada()).unwrap().unwrap();
    from_p2(&mut bb, TO_ADA_S_DEFAULT_TRADE_AMOUNT_PROMPT);
    from_p2(&mut bb, "2500");
    assert_eq!(amounts(&bb), [2_500]);
}
