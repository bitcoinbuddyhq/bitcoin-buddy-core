mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::fiat_account::FiatAccounts;
use bitcoin_buddy::domain::lot::{CustodyMode, Offering, Recorded, Time};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::answer_sends;
use support::Folder;

const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const SECOND: i64 = 1_000;
const DAY: i64 = 24 * 60 * 60 * SECOND;

const AT_1500_IST_ON_1_SEPTEMBER_2026: i64 = 1_788_255_000_000;
const AT_1600_IST_ON_1_NOVEMBER_2026: i64 = 1_793_529_000_000;
const AT_1500_IST_ON_2_NOVEMBER_2026: i64 = 1_793_611_800_000;
const AT_235959_IST_ON_31_DECEMBER_2026: i64 = 1_798_741_799_000;
const AT_1200_IST_ON_29_FEBRUARY_2028: i64 = 1_835_418_600_000;

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const NO_PURCHASES_YET: &str = "\
There are no purchases yet.
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const ROW_OF_46480: &str = "Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin, 2 Nov 2026";

const THE_ONE_PURCHASE: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin, 2 Nov 2026
1. Next page
2. Add from CSV
3. Export to CSV
0. Go back";

const THE_ONE_REMAINING: &str = "\
Rs. 1,001 — 11,693 sats at Rs. 85,60,000 per bitcoin, 1 Sep 2026
1. Next page
2. Add from CSV
3. Export to CSV
0. Go back";

const MENU_ROWS: [&str; 4] = [
    "1. Next page",
    "2. Add from CSV",
    "3. Export to CSV",
    "0. Go back",
];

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
        ..wren()
    }
}

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

struct Desk {
    bb: Bb,
    oracle: FixedSpot,
    folder: Folder,
}

impl Desk {
    fn new() -> Self {
        let folder = Folder::fresh();
        let mut bb = open(&folder);
        add_onboarded(&mut bb, wren());
        add_onboarded(&mut bb, cid());
        let worked_lot = Recorded {
            net_sats: 1_066_666.into(),
            acquisition_price: spot(7_500_000),
            purchase_cost: 80_000.into(),
            base_price: spot(8_000_000),
            fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
            offering: Offering::NotOffered,
            comment: None,
        };
        bb.record_lot(worked_lot, Time(0)).unwrap();
        Self {
            bb,
            oracle: FixedSpot::new(Some(spot(8_000_000))),
            folder,
        }
    }

    fn with_the_purchase_of_46480_confirmed_at(confirmed: i64) -> Self {
        let mut desk = Self::new();
        desk.completes_a_purchase(WREN, 46_480, confirmed);
        desk
    }

    fn with_one_purchase() -> Self {
        Self::with_the_purchase_of_46480_confirmed_at(AT_1500_IST_ON_2_NOVEMBER_2026)
    }

    fn with_eleven_purchases() -> Self {
        let mut desk = Self::new();
        for (fiat, day) in (1_001..=1_010).zip(0..) {
            let confirmed = AT_1500_IST_ON_1_SEPTEMBER_2026 + day * DAY;
            desk.completes_a_purchase(WREN, fiat, confirmed);
        }
        desk.completes_a_purchase(WREN, 46_480, AT_1500_IST_ON_2_NOVEMBER_2026);
        desk
    }

    fn completes_a_purchase(&mut self, p1: &str, fiat: u64, confirmed: i64) {
        let sale = self.opens_a_sale(p1, fiat, confirmed);
        self.confirms_fiat(sale, confirmed);
    }

    fn opens_a_sale(&mut self, p1: &str, fiat: u64, at: i64) -> SaleRef {
        let p1 = p1.parse().unwrap();
        let request = Request::Fiat(fiat.into());
        let destination = Some(ADDRESS.parse().unwrap());
        let opened = self
            .bb
            .open_sale(&p1, request, destination, Time(at), &self.oracle);
        let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
            panic!("no sale of {fiat} opened");
        };
        sale
    }

    fn confirms_fiat(&mut self, sale: SaleRef, at: i64) {
        self.bb.confirm_fiat(sale, Time(at)).unwrap();
        answer_sends(&mut self.bb);
    }

    fn send(&mut self, text: &str) -> Option<String> {
        let message = Message {
            sender: Sender::Other(WREN.parse().unwrap()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb
            .receive(&message, &FakeClock::new(Time(0)), &self.oracle)
            .unwrap();
        answer_sends(&mut self.bb).pop()
    }

    fn opens_purchases(&mut self) -> Option<String> {
        self.send("trade");
        self.send("3")
    }

    fn restart(self) -> Self {
        drop(self.bb);
        Self {
            bb: open(&self.folder),
            ..self
        }
    }
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn below(line: &str, screen: &str) -> String {
    format!("{line}\n{screen}")
}

#[test]
fn with_no_completed_purchase_purchases_says_there_are_none_yet_then_the_p1_main_menu() {
    let mut desk = Desk::new();
    assert_eq!(desk.opens_purchases().as_deref(), Some(NO_PURCHASES_YET));
}

#[test]
fn another_p1_s_completed_purchase_is_not_among_wren_s() {
    let mut desk = Desk::new();
    desk.completes_a_purchase(CID, 10_000, AT_1500_IST_ON_2_NOVEMBER_2026);
    assert_eq!(desk.opens_purchases().as_deref(), Some(NO_PURCHASES_YET));
}

#[test]
fn purchases_shows_the_fiat_the_sats_the_price_and_the_date_p2_confirmed_the_fiat() {
    let mut desk = Desk::with_one_purchase();
    assert_eq!(desk.opens_purchases().as_deref(), Some(THE_ONE_PURCHASE));
}

#[test]
fn next_page_on_the_last_page_says_there_are_no_more_purchases_then_that_page() {
    let mut desk = Desk::with_one_purchase();
    desk.opens_purchases();
    assert_eq!(
        desk.send("1"),
        Some(below("There are no more purchases.", THE_ONE_PURCHASE))
    );
}

#[test]
fn add_from_csv_and_export_to_csv_answer_to_be_implemented_then_that_page() {
    let mut desk = Desk::with_one_purchase();
    desk.opens_purchases();
    let replies = ["2", "3"].map(|text| desk.send(text));
    let to_be_implemented = below("To be implemented.", THE_ONE_PURCHASE);
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(&*to_be_implemented); 2]
    );
}

#[test]
fn nine_on_purchases_repeats_that_page() {
    let mut desk = Desk::with_one_purchase();
    desk.opens_purchases();
    assert_eq!(desk.send("9").as_deref(), Some(THE_ONE_PURCHASE));
}

#[test]
fn abc_on_purchases_gets_no_reply() {
    let mut desk = Desk::with_one_purchase();
    let shown = desk.opens_purchases();
    assert_eq!(
        (shown.as_deref(), desk.send("abc")),
        (Some(THE_ONE_PURCHASE), None)
    );
}

#[test]
fn back_on_purchases_shows_the_p1_main_menu() {
    let mut desk = Desk::with_one_purchase();
    desk.opens_purchases();
    assert_eq!(desk.send("0").as_deref(), Some(P1_MENU));
}

fn first_row_of_the_purchase_confirmed_at(confirmed: i64) -> String {
    let mut desk = Desk::with_the_purchase_of_46480_confirmed_at(confirmed);
    let shown = desk.opens_purchases().unwrap();
    shown.lines().next().unwrap().to_owned()
}

#[test]
fn a_purchase_confirmed_on_31_december_2026_at_23_59_59_ends_in_31_dec_2026() {
    let row = first_row_of_the_purchase_confirmed_at(AT_235959_IST_ON_31_DECEMBER_2026);
    assert!(row.ends_with(", 31 Dec 2026"), "{row}");
}

#[test]
fn a_purchase_confirmed_one_second_later_ends_in_1_jan_2027() {
    let row = first_row_of_the_purchase_confirmed_at(AT_235959_IST_ON_31_DECEMBER_2026 + SECOND);
    assert!(row.ends_with(", 1 Jan 2027"), "{row}");
}

#[test]
fn a_purchase_confirmed_on_29_february_2028_ends_in_29_feb_2028() {
    let row = first_row_of_the_purchase_confirmed_at(AT_1200_IST_ON_29_FEBRUARY_2028);
    assert!(row.ends_with(", 29 Feb 2028"), "{row}");
}

#[test]
fn a_purchase_whose_sale_opened_the_day_before_ends_in_the_date_p2_confirmed_the_fiat() {
    let mut desk = Desk::new();
    let sale = desk.opens_a_sale(WREN, 46_480, AT_1600_IST_ON_1_NOVEMBER_2026);
    desk.confirms_fiat(sale, AT_1500_IST_ON_2_NOVEMBER_2026);
    assert_eq!(desk.opens_purchases().as_deref(), Some(THE_ONE_PURCHASE));
}

#[test]
fn of_eleven_purchases_the_first_page_shows_the_newest_ten_newest_first() {
    let mut desk = Desk::with_eleven_purchases();
    let shown = desk.opens_purchases().unwrap();
    let lines: Vec<_> = shown.lines().collect();
    let (rows, menu) = lines.split_at(10);
    let fiats = rows.iter().map(|row| row.split(" — ").next().unwrap());
    let newest_first = [
        "Rs. 46,480",
        "Rs. 1,010",
        "Rs. 1,009",
        "Rs. 1,008",
        "Rs. 1,007",
        "Rs. 1,006",
        "Rs. 1,005",
        "Rs. 1,004",
        "Rs. 1,003",
        "Rs. 1,002",
    ];
    assert_eq!(
        (rows[0], fiats.collect(), menu),
        (ROW_OF_46480, Vec::from(newest_first), &MENU_ROWS[..])
    );
}

#[test]
fn next_page_on_the_first_page_of_eleven_shows_the_one_remaining() {
    let mut desk = Desk::with_eleven_purchases();
    desk.opens_purchases();
    assert_eq!(desk.send("1").as_deref(), Some(THE_ONE_REMAINING));
}

#[test]
fn on_the_second_page_2_and_1_each_reply_above_that_page() {
    let mut desk = Desk::with_eleven_purchases();
    desk.opens_purchases();
    desk.send("1");
    let replies = ["2", "1"].map(|text| desk.send(text));
    assert_eq!(
        replies,
        ["To be implemented.", "There are no more purchases."]
            .map(|line| Some(below(line, THE_ONE_REMAINING)))
    );
}

#[test]
fn back_on_the_second_page_shows_the_p1_main_menu() {
    let mut desk = Desk::with_eleven_purchases();
    desk.opens_purchases();
    let replies = ["1", "0"].map(|text| desk.send(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(THE_ONE_REMAINING), Some(P1_MENU)]
    );
}

#[test]
fn after_a_restart_next_page_on_the_second_page_of_eleven_says_there_are_no_more_purchases_then_that_page()
 {
    let mut desk = Desk::with_eleven_purchases();
    desk.opens_purchases();
    desk.send("1");
    let mut desk = desk.restart();
    assert_eq!(
        desk.send("1"),
        Some(below("There are no more purchases.", THE_ONE_REMAINING))
    );
}
