mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{CustodyMode, LotState, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use bitcoin_buddy::ports::PriceOracle;
use sends::answer_sends;
use support::Folder;

const MAIN_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const BUY: &str = "\
1. Rs. 2,500
2. Rs. 5,000
3. Rs. 10,000
4. Rs. 25,000
5. Other amount
0. Go back";

const OTHER_AMOUNT: &str = "\
Enter the amount, like 10,000.
0. Go back";

const NOT_ACCEPTED_AT_OTHER_AMOUNT: &str = "\
That was not accepted.
Enter the amount, like 10,000.
0. Go back";

const BUY_1: &str = "\
Rs. 2,500 — 29,205 sats at Rs. 85,60,000 per bitcoin
Your premium: 7%
1. Confirm
2. Change amount
0. Go back";

const BUY_2: &str = "\
Rs. 5,000 — 59,523 sats at Rs. 84,00,000 per bitcoin
Your premium: 5%
1. Confirm
2. Change amount
0. Go back";

const BUY_3: &str = "\
Rs. 10,000 — 120,192 sats at Rs. 83,20,000 per bitcoin
Your premium: 4%
1. Confirm
2. Change amount
0. Go back";

const BUY_4: &str = "\
Rs. 25,000 — 301,204 sats at Rs. 83,00,000 per bitcoin
Your premium: 3.75%
1. Confirm
2. Change amount
0. Go back";

const BUY_4_AT_BASE_PREMIUM_1_PERCENT: &str = "\
Rs. 25,000 — 309,405 sats at Rs. 80,80,000 per bitcoin
Your premium: 1%
1. Confirm
2. Change amount
0. Go back";

const OTHER_AMOUNT_50000: &str = "\
Rs. 50,000 — 602,409 sats at Rs. 83,00,000 per bitcoin
Your premium: 3.75%
1. Confirm
2. Change amount
0. Go back";

const OTHER_AMOUNT_46480: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Your premium: 3.75%
1. Confirm
2. Change amount
0. Go back";

const OTHER_AMOUNT_4860_AT_BASE_PREMIUM_5_PERCENT: &str = "\
Rs. 4,860 — 56,250 sats at Rs. 86,40,000 per bitcoin
Your premium: 8%
1. Confirm
2. Change amount
0. Go back";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

const NO_PRICE: &str = "\
There is no price now.
2. Change amount
0. Go back";

const BELOW_THE_DEFAULT_MINIMUM_BUY: &str = "\
That is below the default minimum buy of Rs. 1,000.
2. Change amount
0. Go back";

const BELOW_A_DEFAULT_MINIMUM_BUY_OF_2500: &str = "\
That is below the default minimum buy of Rs. 2,500.
2. Change amount
0. Go back";

const SATS_NOT_AVAILABLE: &str = "\
Sats are not available for sale now.
0. Go back";

const NO_PRICE_ON_THE_P1_MAIN_MENU: &str = "\
There is no price now.
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const SATS_NOT_AVAILABLE_ON_THE_P1_MAIN_MENU: &str = "\
Sats are not available for sale now.
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;

const BUY_1_AT_SPOT_6000000_WITH_THE_NEWER_LOT: &str = "\
Rs. 2,500 — 38,940 sats at Rs. 64,20,000 per bitcoin
Your premium: 7%
1. Confirm
2. Change amount
0. Go back";

const FAQ: &str = "\
1. Premium
2. Privacy
3. SIP
0. Go back";

const FAQ_PREMIUM: &str = "\
Your premium is your base premium plus a volume adjustment, and at least 1%.
1. Premium
2. Privacy
3. SIP
0. Go back";

const FAQ_PRIVACY: &str = "\
This desk runs on my phone. Anything else stays a chat with me.
1. Premium
2. Privacy
3. SIP
0. Go back";

const FAQ_SIP: &str = "\
A SIP is a recurring buy. Ask me and I'll set one up.
1. Premium
2. Privacy
3. SIP
0. Go back";

/// The worked self-custody P1.
fn wren() -> NewP1 {
    NewP1 {
        signal_number: "+910000000005".parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn ada() -> NewP1 {
    NewP1 {
        signal_number: "+910000000001".parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_account: "p2-lot@fixture".to_owned(),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn newer_lot() -> Recorded {
    Recorded {
        net_sats: 500_000.into(),
        acquisition_price: spot(4_000_000),
        purchase_cost: 20_000.into(),
        base_price: spot(5_000_000),
        fiat_account: "p2-newer@fixture".to_owned(),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

/// A P1's chat with BB.
struct Chat<O> {
    bb: Bb,
    oracle: O,
    p1: Sender,
}

impl<O: PriceOracle> Chat<O> {
    /// `p1` added and onboarded, on the P1 main menu.
    fn on_the_p1_main_menu(folder: &Folder, oracle: O, p1: NewP1) -> Self {
        let fifth_reply = match p1.custody_mode {
            CustodyMode::Custody => "You hold it",
            CustodyMode::SelfCustody => "I hold it",
        };
        let sender = Sender::Other(p1.signal_number.clone());
        let mut bb = open(folder);
        bb.add_p1(p1).unwrap().unwrap();
        answer_sends(&mut bb);
        let mut chat = Self {
            bb,
            oracle,
            p1: sender,
        };
        chat.walk(&[
            "start",
            "sip",
            "4 years",
            "Bitcoin only",
            "Signal only",
            fifth_reply,
            "trade",
        ]);
        chat
    }

    fn send(&mut self, text: &str) -> Option<String> {
        self.send_at(Time(0), text)
    }

    fn send_at(&mut self, now: Time, text: &str) -> Option<String> {
        let message = Message {
            sender: self.p1.clone(),
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb.receive(&message, now, &self.oracle).unwrap();
        answer_sends(&mut self.bb).pop()
    }

    fn walk(&mut self, texts: &[&str]) {
        for text in texts {
            self.send(text);
        }
    }

    fn restart(self, folder: &Folder) -> Self {
        drop(self.bb);
        Self {
            bb: open(folder),
            oracle: self.oracle,
            p1: self.p1,
        }
    }

    fn reserved_fiat(&self) -> Vec<Fiat> {
        let lots = self.bb.lots().unwrap();
        lots.iter().map(|(_, lot)| lot.reserved_fiat()).collect()
    }
}

fn worked_lot_at_8000000(folder: &Folder, p1: NewP1) -> Chat<FixedSpot> {
    let mut chat = Chat::on_the_p1_main_menu(folder, FixedSpot::new(Some(spot(8_000_000))), p1);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat
}

#[test]
fn buy_on_the_p1_main_menu_shows_its_six_rows() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    assert_eq!(chat.send("1").as_deref(), Some(BUY));
}

#[test]
fn buy_1_shows_fiat_2500_29205_sats_price_8560000_premium_7_percent_and_confirm() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1"]);
    assert_eq!(chat.send("1").as_deref(), Some(BUY_1));
}

#[test]
fn buy_2_shows_fiat_5000_59523_sats_price_8400000_premium_5_percent_and_confirm() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1"]);
    assert_eq!(chat.send("2").as_deref(), Some(BUY_2));
}

#[test]
fn buy_3_shows_fiat_10000_120192_sats_price_8320000_premium_4_percent_and_confirm() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1"]);
    assert_eq!(chat.send("3").as_deref(), Some(BUY_3));
}

#[test]
fn buy_4_shows_fiat_25000_301204_sats_price_8300000_premium_3_75_percent_and_confirm() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1"]);
    assert_eq!(chat.send("4").as_deref(), Some(BUY_4));
}

#[test]
fn buy_4_at_base_premium_1_percent_holds_the_premium_at_1_percent_price_8080000_and_309405_sats() {
    let folder = Folder::fresh();
    let p1 = NewP1 {
        base_premium: "1%".parse().unwrap(),
        ..wren()
    };
    let mut chat = worked_lot_at_8000000(&folder, p1);
    chat.walk(&["1"]);
    assert_eq!(
        chat.send("4").as_deref(),
        Some(BUY_4_AT_BASE_PREMIUM_1_PERCENT)
    );
}

#[test]
fn buy_5_prompts_for_another_amount() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1"]);
    assert_eq!(chat.send("5").as_deref(), Some(OTHER_AMOUNT));
}

#[test]
fn other_amount_46480_shows_fiat_46480_560000_sats_price_8300000_premium_3_75_percent_and_confirm()
{
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    assert_eq!(chat.send("46480").as_deref(), Some(OTHER_AMOUNT_46480));
}

#[test]
fn other_amount_4860_at_base_premium_5_percent_shows_premium_8_percent_price_8640000_and_56250_sats()
 {
    let folder = Folder::fresh();
    let p1 = NewP1 {
        base_premium: "5%".parse().unwrap(),
        ..wren()
    };
    let mut chat = worked_lot_at_8000000(&folder, p1);
    chat.walk(&["1", "5"]);
    assert_eq!(
        chat.send("4860").as_deref(),
        Some(OTHER_AMOUNT_4860_AT_BASE_PREMIUM_5_PERCENT)
    );
}

#[test]
fn other_amount_50000_is_within_the_maximum_buy_and_shows_602409_sats_price_8300000_premium_3_75_percent()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    assert_eq!(chat.send("50000").as_deref(), Some(OTHER_AMOUNT_50000));
}

#[test]
fn buy_on_the_p1_main_menu_with_no_spot_says_there_is_no_price_then_the_p1_main_menu() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_p1_main_menu(&folder, NoSpot, ada());
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    let reply = chat.send("1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(NO_PRICE_ON_THE_P1_MAIN_MENU), vec![Fiat::from(0)])
    );
}

#[test]
fn buy_1_once_the_spot_buy_showed_at_is_past_65_minutes_with_no_spot_says_there_is_no_price() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, ada());
    chat.walk(&["1"]);
    chat.oracle.set(None);
    let reply = chat.send_at(Time(65 * MINUTE + SECOND), "1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(NO_PRICE), vec![Fiat::from(0)])
    );
}

#[test]
fn other_amount_46480_once_the_spot_buy_showed_at_is_past_65_minutes_with_no_spot_says_there_is_no_price()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    chat.oracle.set(None);
    let reply = chat.send_at(Time(65 * MINUTE + SECOND), "46480");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(NO_PRICE), vec![Fiat::from(0)])
    );
}

#[test]
fn other_amount_999_says_below_the_default_minimum_buy_and_the_lot_stays_open() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    let reply = chat.send("999");
    let lots = chat.bb.lots().unwrap();
    let states: Vec<_> = lots.iter().map(|(_, lot)| lot.state()).collect();
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat(), states),
        (
            Some(BELOW_THE_DEFAULT_MINIMUM_BUY),
            vec![Fiat::from(0)],
            vec![LotState::Open]
        )
    );
}

#[test]
fn at_a_default_minimum_buy_of_2500_other_amount_2499_says_below_the_default_minimum_buy() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(&folder, oracle, wren());
    chat.bb
        .set_default_minimum_buy(2_500.into())
        .unwrap()
        .unwrap();
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat.walk(&["1", "5"]);
    let reply = chat.send("2499");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (
            Some(BELOW_A_DEFAULT_MINIMUM_BUY_OF_2500),
            vec![Fiat::from(0)]
        )
    );
}

#[test]
fn buy_on_the_p1_main_menu_at_spot_6000000_says_sats_are_not_available_then_the_p1_main_menu() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(6_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(&folder, oracle, wren());
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    let reply = chat.send("1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (
            Some(SATS_NOT_AVAILABLE_ON_THE_P1_MAIN_MENU),
            vec![Fiat::from(0)]
        )
    );
}

#[test]
fn buy_on_the_p1_main_menu_at_spot_7600000_shows_buy() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(7_600_000)));
    let mut chat = Chat::on_the_p1_main_menu(&folder, oracle, wren());
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    assert_eq!(chat.send("1").as_deref(), Some(BUY));
}

/// Wren on the Other amount prompt, Buy having shown at spot 8,000,000 per bitcoin, and spot
/// since moved to 6,000,000 per bitcoin.
fn other_amount_after_spot_moves_to_6000000(folder: &Folder) -> Chat<FixedSpot> {
    let mut chat = worked_lot_at_8000000(folder, wren());
    chat.walk(&["1", "5"]);
    chat.oracle.set(Some(spot(6_000_000)));
    chat
}

#[test]
fn other_amount_46480_after_spot_moves_to_6000000_says_sats_are_not_available_and_reserved_fiat_stays_0()
 {
    let folder = Folder::fresh();
    let mut chat = other_amount_after_spot_moves_to_6000000(&folder);
    let reply = chat.send_at(Time(5 * MINUTE), "46480");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(SATS_NOT_AVAILABLE), vec![Fiat::from(0)])
    );
}

#[test]
fn two_on_the_sats_not_available_screen_repeats_that_screen() {
    let folder = Folder::fresh();
    let mut chat = other_amount_after_spot_moves_to_6000000(&folder);
    chat.send_at(Time(5 * MINUTE), "46480");
    assert_eq!(
        chat.send_at(Time(5 * MINUTE), "2").as_deref(),
        Some(SATS_NOT_AVAILABLE)
    );
}

#[test]
fn buy_1_at_spot_6000000_with_a_newer_lot_at_base_price_5000000_shows_the_price_screen() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(6_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(&folder, oracle, wren());
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    chat.walk(&["1"]);
    assert_eq!(
        chat.send("1").as_deref(),
        Some(BUY_1_AT_SPOT_6000000_WITH_THE_NEWER_LOT)
    );
}

#[test]
fn a_value_that_is_not_a_fiat_amount_repeats_the_other_amount_prompt() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    let replies = ["abc", "00"].map(|text| chat.send(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(NOT_ACCEPTED_AT_OTHER_AMOUNT); 2]
    );
}

#[test]
fn back_on_the_other_amount_prompt_shows_buy() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    assert_eq!(chat.send("0").as_deref(), Some(BUY));
}

#[test]
fn change_amount_on_the_price_screen_prompts_for_another_amount() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1"]);
    assert_eq!(chat.send("2").as_deref(), Some(OTHER_AMOUNT));
}

#[test]
fn change_amount_with_no_price_prompts_for_another_amount() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, ada());
    chat.walk(&["1"]);
    chat.oracle.set(None);
    chat.send_at(Time(65 * MINUTE + SECOND), "1");
    assert_eq!(
        chat.send_at(Time(65 * MINUTE + SECOND), "2").as_deref(),
        Some(OTHER_AMOUNT)
    );
}

#[test]
fn back_on_the_price_screen_shows_buy() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1"]);
    assert_eq!(chat.send("0").as_deref(), Some(BUY));
}

#[test]
fn confirm_on_the_price_screen_asks_for_the_bitcoin_address() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1"]);
    assert_eq!(chat.send("1").as_deref(), Some(ADDRESS_PROMPT));
}

#[test]
fn faq_on_the_p1_main_menu_shows_premium_privacy_and_sip() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_p1_main_menu(&folder, NoSpot, wren());
    assert_eq!(chat.send("4").as_deref(), Some(FAQ));
}

#[test]
fn faq_1_shows_the_premium_answer_then_faq() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_p1_main_menu(&folder, NoSpot, wren());
    chat.walk(&["4"]);
    assert_eq!(chat.send("1").as_deref(), Some(FAQ_PREMIUM));
}

#[test]
fn faq_2_shows_that_the_desk_runs_on_p2s_phone_then_faq() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_p1_main_menu(&folder, NoSpot, wren());
    chat.walk(&["4"]);
    assert_eq!(chat.send("2").as_deref(), Some(FAQ_PRIVACY));
}

#[test]
fn faq_3_shows_that_a_sip_is_a_recurring_buy_then_faq() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_p1_main_menu(&folder, NoSpot, wren());
    chat.walk(&["4"]);
    assert_eq!(chat.send("3").as_deref(), Some(FAQ_SIP));
}

#[test]
fn back_on_faq_shows_the_p1_main_menu() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_p1_main_menu(&folder, NoSpot, wren());
    chat.walk(&["4"]);
    assert_eq!(chat.send("0").as_deref(), Some(MAIN_MENU));
}

#[test]
fn after_bb_stops_and_starts_at_the_other_amount_prompt_46480_shows_its_price_screen() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5"]);
    let mut chat = chat.restart(&folder);
    assert_eq!(chat.send("46480").as_deref(), Some(OTHER_AMOUNT_46480));
}

#[test]
fn with_spot_still_8000000_confirm_on_the_price_screen_after_bb_stops_and_starts_again_asks_for_the_bitcoin_address()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5", "46480"]);
    let mut chat = chat.restart(&folder);
    assert_eq!(chat.send("1").as_deref(), Some(ADDRESS_PROMPT));
}
