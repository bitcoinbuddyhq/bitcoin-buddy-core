mod per_bitcoin;
mod rupee_desk;
mod sends;
mod support;
mod worked_lot;
mod wren;

use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::Fiat;
use bitcoin_buddy::domain::{File, Message, NewIntroduction, NewP1, Sender, SignalNumber};
use bitcoin_buddy::ports::PriceOracle;
use per_bitcoin::per_bitcoin as spot;
use rupee_desk::open;
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;
use worked_lot::worked_lot;
use wren::{WREN, wren};

const P2: &str = "+910000000000";
const CID: &str = "+910000000003";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;
const AT_1500_ON_2_OCTOBER_2026: i64 = 1_790_933_400_000;
const AT_1500_ON_1_NOVEMBER_2026: i64 = 1_793_525_400_000;

const BUY_1: &str = "\
Amount: Rs. 2,500
You receive: 29,205 sats
Spot: Rs. 80,00,000 per bitcoin
Your price: Rs. 85,60,000 per bitcoin
Your premium: 7%

1. Confirm
2. Change amount
0. Go back";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.

0. Go back";

const NOT_ACCEPTED_AT_THE_ADDRESS_PROMPT: &str = "\
That was not accepted.
Enter your bitcoin address.

0. Go back";

const PAY_2500: &str = "\
Pay Rs. 2,500 to p2-lot@fixture.

1. I've paid
2. Cancel";

const PAY_46480: &str = "\
Pay Rs. 46,480 to p2-lot@fixture.

1. I've paid
2. Cancel";

const PAY_1000: &str = "\
Pay Rs. 1,000 to p2-lot@fixture.

1. I've paid
2. Cancel";

const OTHER_AMOUNT_46480_AT_SPOT_10000000: &str = "\
Amount: Rs. 46,480
You receive: 448,000 sats
Spot: Rs. 1,00,00,000 per bitcoin
Your price: Rs. 1,03,75,000 per bitcoin
Your premium: 3.75%

1. Confirm
2. Change amount
0. Go back";

const OTHER_AMOUNT_46480: &str = "\
Amount: Rs. 46,480
You receive: 560,000 sats
Spot: Rs. 80,00,000 per bitcoin
Your price: Rs. 83,00,000 per bitcoin
Your premium: 3.75%

1. Confirm
2. Change amount
0. Go back";

const OTHER_AMOUNT_46480_AFTER_A_PURCHASE_OF_10000: &str = "\
Amount: Rs. 46,480
You receive: 561,352 sats
Spot: Rs. 80,00,000 per bitcoin
Your price: Rs. 82,80,000 per bitcoin
Your premium: 3.5%

1. Confirm
2. Change amount
0. Go back";

const CANNOT_FILL: &str = "\
I can't fill this right now. Try a smaller amount, or check back later.

2. Change amount
0. Go back";

const SATS_NOT_AVAILABLE: &str = "\
Sats are not available for sale now.

0. Go back";

const WREN_WANTS_2500: &str =
    "Wren wants to buy Rs. 2,500, and no lot is open. Record an open lot in Inventory.";

const WREN_WANTS_10000: &str =
    "Wren wants to buy Rs. 10,000, and no lot is open. Record an open lot in Inventory.";

const NO_PRICE: &str = "\
There is no price now.

2. Change amount
0. Go back";

const P2_MAIN_MENU_WITH_ONE_OPEN_SALE: &str = "\
1. Open sales (1)
2. Payouts (0)
3. Inventory (1)
4. Friends (1)
5. Reports
6. Desk";

const SIGNAL_NUMBER_PROMPT: &str =
    "1/8 Enter the Signal number, with the country code, like +91 00000 00000.\n\n0. Go back";

fn wren_in_custody() -> NewP1 {
    NewP1 {
        custody_mode: CustodyMode::Custody,
        ..wren()
    }
}

/// The P1C of sale.md, introduced by Wren.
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
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn send_later(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Later,
        note: None,
    }
}

fn offered_lot() -> Recorded {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&file).unwrap()),
        ..worked_lot()
    }
}

fn newer_lot() -> Recorded {
    Recorded {
        net_sats: 266_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 20_000.into(),
        base_price: spot(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-newer@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn newer_lot_at_base_price_5000000() -> Recorded {
    Recorded {
        net_sats: 500_000.into(),
        acquisition_price: spot(4_000_000),
        purchase_cost: 20_000.into(),
        base_price: spot(5_000_000),
        fiat_accounts: FiatAccounts::one("p2-newer@fixture"),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn number(text: &str) -> SignalNumber {
    text.parse().unwrap()
}

type OpenSale = (u64, u128, Option<String>);

struct Chat<O> {
    bb: Bb,
    oracle: O,
    p1: Sender,
}

impl<O: PriceOracle> Chat<O> {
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
            "trade",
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
        self.bb
            .receive(&message, &FakeClock::new(now), &self.oracle)
            .unwrap();
        answer_sends(&mut self.bb).pop()
    }

    /// What BB sends for `text`, each as its recipient and its body, in order of recipient.
    fn sends(&mut self, text: &str) -> Vec<(String, String)> {
        let message = Message {
            sender: self.p1.clone(),
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb
            .receive(&message, &FakeClock::new(Time(0)), &self.oracle)
            .unwrap();
        let mut sends = answer_sends_with_recipients(&mut self.bb);
        sends.sort();
        sends
    }

    fn walk(&mut self, texts: &[&str]) {
        for text in texts {
            self.send(text);
        }
    }

    fn p2_sends(&mut self, text: &str) -> Option<String> {
        let message = Message {
            sender: Sender::P2(number(P2)),
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb
            .receive(&message, &FakeClock::new(Time(0)), &self.oracle)
            .unwrap();
        answer_sends(&mut self.bb).pop()
    }

    fn restart(self, folder: &Folder) -> Self {
        drop(self.bb);
        Self {
            bb: open(folder),
            oracle: self.oracle,
            p1: self.p1,
        }
    }

    fn wren_opens_a_sale(&mut self, fiat: u64) -> Option<SaleOutcome> {
        self.opens_a_sale_at(Time(0), WREN, fiat)
    }

    fn opens_a_sale_at(&mut self, now: Time, p1: &str, fiat: u64) -> Option<SaleOutcome> {
        let destination = Some(ADDRESS.parse().unwrap());
        let request = Request::Fiat(fiat.into());
        let bb = &mut self.bb;
        bb.open_sale(&number(p1), request, destination, now, &self.oracle)
            .unwrap()
    }

    fn completes_a_purchase_at(&mut self, now: Time, p1: &str, fiat: u64) {
        let Some(SaleOutcome::Opened { sale, .. }) = self.opens_a_sale_at(now, p1, fiat) else {
            panic!("no sale of {fiat} opened");
        };
        self.bb.confirm_fiat(sale, now).unwrap();
        answer_sends(&mut self.bb);
    }

    fn cid_opens_a_sale(&mut self, fiat: u64) -> Option<SaleOutcome> {
        let request = Request::Fiat(fiat.into());
        let bb = &mut self.bb;
        bb.open_sale(&number(CID), request, None, Time(0), &self.oracle)
            .unwrap()
    }

    fn records_a_send_later_external_sale(&mut self, lot: u32, sats: u64, fiat: u64) {
        let sale = send_later(sats, fiat);
        self.bb
            .record_external_sale(LotId(lot), sale, Time(0))
            .unwrap();
    }

    fn recovered_fiat(&self) -> Vec<u64> {
        let lots = self.bb.lots().unwrap();
        lots.iter()
            .map(|(_, lot)| lot.recovered_fiat().get())
            .collect()
    }

    fn saleable_sats(&self) -> Vec<u128> {
        let lots = self.bb.lots().unwrap();
        lots.iter()
            .map(|(_, lot)| lot.saleable_sats().get())
            .collect()
    }

    fn reserved_fiat(&self) -> Vec<u64> {
        let lots = self.bb.lots().unwrap();
        lots.iter()
            .map(|(_, lot)| lot.reserved_fiat().get())
            .collect()
    }

    fn open_sales(&self) -> Vec<Vec<OpenSale>> {
        let lots = self.bb.lots().unwrap();
        let sales = lots.iter().map(|(_, lot)| {
            let open = lot.open_sales().map(|(_, sale)| {
                let destination = sale.custody.destination().map(ToString::to_string);
                (sale.fiat.get(), sale.sats.get(), destination)
            });
            open.collect()
        });
        sales.collect()
    }
}

fn worked_lot_at_8000000(folder: &Folder, p1: NewP1) -> Chat<FixedSpot> {
    let mut chat = Chat::on_the_p1_main_menu(folder, FixedSpot::new(Some(spot(8_000_000))), p1);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat
}

fn premium_and_price(outcome: Option<&SaleOutcome>) -> (String, Option<u64>) {
    let Some(SaleOutcome::Opened { priced, .. }) = outcome else {
        panic!("no sale opened: {outcome:?}");
    };
    let price = priced.price().whole_per_bitcoin().map(Fiat::get);
    (priced.premium.to_string(), price)
}

fn states(chat: &Chat<FixedSpot>) -> Vec<LotState> {
    let lots = chat.bb.lots().unwrap();
    lots.iter().map(|(_, lot)| lot.state()).collect()
}

#[test]
fn naming_46480_opens_a_sale_at_premium_3_75_percent_and_price_8300000_for_560000_sats_and_reserves_46480()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    let opened = premium_and_price(chat.wren_opens_a_sale(46_480).as_ref());
    assert_eq!(
        (
            opened,
            chat.open_sales(),
            chat.reserved_fiat(),
            states(&chat)
        ),
        (
            ("3.75%".to_owned(), Some(8_300_000)),
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]],
            vec![46_480],
            vec![LotState::Open]
        )
    );
}

#[test]
fn with_that_open_sale_the_same_p1_naming_2500_opens_no_sale_and_reserved_fiat_stays_46480() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.wren_opens_a_sale(46_480);
    chat.wren_opens_a_sale(2_500);
    assert_eq!(
        (chat.open_sales(), chat.reserved_fiat()),
        (
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]],
            vec![46_480]
        )
    );
}

#[test]
fn with_that_open_sale_and_another_open_lot_the_same_p1_naming_2500_opens_no_sale_on_either_lot() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.wren_opens_a_sale(46_480);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat.wren_opens_a_sale(2_500);
    assert_eq!(chat.reserved_fiat(), vec![46_480, 0]);
}

#[test]
fn at_base_premium_5_percent_naming_4860_opens_56250_sats_at_premium_8_percent_and_price_8640000_and_reserves_4860()
 {
    let folder = Folder::fresh();
    let p1 = NewP1 {
        base_premium: "5%".parse().unwrap(),
        ..wren()
    };
    let mut chat = worked_lot_at_8000000(&folder, p1);
    let opened = premium_and_price(chat.wren_opens_a_sale(4_860).as_ref());
    assert_eq!(
        (opened, chat.open_sales(), chat.reserved_fiat()),
        (
            ("8%".to_owned(), Some(8_640_000)),
            vec![vec![(4_860, 56_250, Some(ADDRESS.to_owned()))]],
            vec![4_860]
        )
    );
}

#[test]
fn naming_2500_opens_29205_sats_at_premium_7_percent_and_price_8560000_and_reserves_2500() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    let opened = premium_and_price(chat.wren_opens_a_sale(2_500).as_ref());
    assert_eq!(
        (
            opened,
            chat.open_sales(),
            chat.reserved_fiat(),
            states(&chat)
        ),
        (
            ("7%".to_owned(), Some(8_560_000)),
            vec![vec![(2_500, 29_205, Some(ADDRESS.to_owned()))]],
            vec![2_500],
            vec![LotState::Open]
        )
    );
}

#[test]
fn naming_1000_the_default_minimum_buy_opens_11682_sats_at_premium_7_percent_and_price_8560000_and_reserves_1000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    let opened = premium_and_price(chat.wren_opens_a_sale(1_000).as_ref());
    assert_eq!(
        (
            opened,
            chat.open_sales(),
            chat.reserved_fiat(),
            states(&chat)
        ),
        (
            ("7%".to_owned(), Some(8_560_000)),
            vec![vec![(1_000, 11_682, Some(ADDRESS.to_owned()))]],
            vec![1_000],
            vec![LotState::Open]
        )
    );
}

#[test]
fn at_base_premium_1_percent_with_a_completed_purchase_of_10000_in_the_30_days_naming_40400_opens_500000_sats_at_premium_1_percent_and_price_8080000_and_reserves_40400()
 {
    let folder = Folder::fresh();
    let p1 = NewP1 {
        base_premium: "1%".parse().unwrap(),
        ..wren()
    };
    let mut chat = worked_lot_at_8000000(&folder, p1);
    chat.completes_a_purchase_at(Time(0), WREN, 10_000);
    let opened = premium_and_price(chat.wren_opens_a_sale(40_400).as_ref());
    assert_eq!(
        (opened, chat.open_sales(), chat.reserved_fiat()),
        (
            ("1%".to_owned(), Some(8_080_000)),
            vec![vec![(40_400, 500_000, Some(ADDRESS.to_owned()))]],
            vec![40_400]
        )
    );
}

#[test]
fn a_completed_purchase_of_10000_confirmed_on_2_october_at_1500_is_outside_a_sale_of_46480_that_opens_on_1_november_at_1500()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.completes_a_purchase_at(Time(AT_1500_ON_2_OCTOBER_2026), WREN, 10_000);
    let opened = chat.opens_a_sale_at(Time(AT_1500_ON_1_NOVEMBER_2026), WREN, 46_480);
    assert_eq!(
        (premium_and_price(opened.as_ref()), chat.open_sales()),
        (
            ("3.75%".to_owned(), Some(8_300_000)),
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn a_completed_purchase_of_10000_confirmed_on_2_october_at_1501_is_inside_that_sale_so_its_premium_is_3_5_percent_and_its_price_8280000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    let at_1501 = Time(AT_1500_ON_2_OCTOBER_2026 + MINUTE);
    chat.completes_a_purchase_at(at_1501, WREN, 10_000);
    let opened = chat.opens_a_sale_at(Time(AT_1500_ON_1_NOVEMBER_2026), WREN, 46_480);
    assert_eq!(
        (premium_and_price(opened.as_ref()), chat.open_sales()),
        (
            ("3.5%".to_owned(), Some(8_280_000)),
            vec![vec![(46_480, 561_352, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn a_p1c_s_completed_purchase_is_outside_the_trailing_buy_volume_of_its_referring_p1() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.bb.add_p1(cid()).unwrap().unwrap();
    chat.completes_a_purchase_at(Time(0), CID, 10_000);
    let opened = premium_and_price(chat.wren_opens_a_sale(46_480).as_ref());
    assert_eq!(opened, ("3.75%".to_owned(), Some(8_300_000)));
}

#[test]
fn with_a_completed_purchase_of_10000_in_the_30_days_confirm_on_the_price_screen_of_46480_opens_the_561352_sats_it_shows()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.completes_a_purchase_at(Time(0), WREN, 10_000);
    chat.walk(&["buy", "1", "5"]);
    let replies = ["46480", "1", ADDRESS].map(|text| chat.send(text));
    assert_eq!(
        (replies.each_ref().map(Option::as_deref), chat.open_sales()),
        (
            [
                Some(OTHER_AMOUNT_46480_AFTER_A_PURCHASE_OF_10000),
                Some(ADDRESS_PROMPT),
                Some(PAY_46480)
            ],
            vec![vec![(46_480, 561_352, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn with_a_newer_open_lot_naming_2500_opens_on_the_worked_lot_and_leaves_the_newer_lot_untouched() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    let opened = premium_and_price(chat.wren_opens_a_sale(2_500).as_ref());
    let lots = chat.bb.lots().unwrap();
    let newer_saleable_sats = lots[1].1.saleable_sats().get();
    assert_eq!(
        (
            opened,
            chat.open_sales(),
            chat.reserved_fiat(),
            newer_saleable_sats
        ),
        (
            ("7%".to_owned(), Some(8_560_000)),
            vec![vec![(2_500, 29_205, Some(ADDRESS.to_owned()))], vec![]],
            vec![2_500, 0],
            266_666
        )
    );
}

#[test]
fn at_spot_6000000_naming_2500_opens_on_the_newer_lot_at_base_price_5000000_not_the_worked_lot() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(6_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(&folder, oracle, wren());
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat.bb
        .record_lot(newer_lot_at_base_price_5000000(), Time(0))
        .unwrap();
    let opened = premium_and_price(chat.wren_opens_a_sale(2_500).as_ref());
    assert_eq!(
        (opened, chat.open_sales(), chat.reserved_fiat()),
        (
            ("7%".to_owned(), Some(6_420_000)),
            vec![vec![], vec![(2_500, 38_940, Some(ADDRESS.to_owned()))]],
            vec![0, 2_500]
        )
    );
}

#[test]
fn zero_on_the_address_prompt_shows_that_price_screen() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1"]);
    assert_eq!(chat.send("0").as_deref(), Some(BUY_1));
}

#[test]
fn the_address_prompt_takes_bc1qxy2k_and_opens_2500_for_29205_sats_with_that_destination_then_shows_the_pay_screen()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1"]);
    let reply = chat.send(ADDRESS);
    assert_eq!(
        (reply.as_deref(), chat.open_sales(), chat.reserved_fiat()),
        (
            Some(PAY_2500),
            vec![vec![(2_500, 29_205, Some(ADDRESS.to_owned()))]],
            vec![2_500]
        )
    );
}

#[test]
fn zero_on_the_pay_screen_repeats_it() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1", ADDRESS]);
    assert_eq!(chat.send("0").as_deref(), Some(PAY_2500));
}

#[test]
fn during_that_sale_buy_and_trade_each_show_the_pay_screen() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1", ADDRESS]);
    let replies = ["buy", "trade"].map(|text| chat.send(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(PAY_2500), Some(PAY_2500)]
    );
}

#[test]
fn during_that_sale_the_p2_main_menu_s_first_row_is_open_sales_1() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1", ADDRESS]);
    assert_eq!(
        chat.p2_sends("menu").as_deref(),
        Some(P2_MAIN_MENU_WITH_ONE_OPEN_SALE)
    );
}

#[test]
fn the_address_prompt_also_takes_a_bc1p_a_1_and_a_3_address_and_each_opens_2500_with_that_destination()
 {
    let addresses = [
        "bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0",
        "1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2",
        "3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy",
    ];
    let opened = addresses.map(|address| {
        let folder = Folder::fresh();
        let mut chat = worked_lot_at_8000000(&folder, wren());
        chat.walk(&["1", "1", "1", address]);
        chat.open_sales()
    });
    let sale = |address: &str| vec![vec![(2_500, 29_205, Some(address.to_owned()))]];
    assert_eq!(opened, addresses.map(sale));
}

#[test]
fn the_address_prompt_refuses_a_1_address_whose_checksum_fails() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1"]);
    let reply = chat.send("1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN3");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(NOT_ACCEPTED_AT_THE_ADDRESS_PROMPT), vec![0])
    );
}

#[test]
fn the_address_prompt_refuses_a_segwit_version_2_address() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1"]);
    let reply = chat.send("bc1z0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vq2tdauy");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(NOT_ACCEPTED_AT_THE_ADDRESS_PROMPT), vec![0])
    );
}

#[test]
fn the_address_prompt_refuses_a_failed_checksum_a_testnet_address_and_a_lightning_invoice() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "1", "1"]);
    let replies = [
        "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlj",
        "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
        "lnbc2500u1pvjluezpp5qqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqypq",
    ]
    .map(|text| chat.send(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            chat.reserved_fiat()
        ),
        ([Some(NOT_ACCEPTED_AT_THE_ADDRESS_PROMPT); 3], vec![0])
    );
}

#[test]
fn other_amount_46480_then_confirm_and_bc1qxy2k_opens_46480_for_560000_sats_with_that_destination()
{
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5", "46480", "1"]);
    let reply = chat.send(ADDRESS);
    assert_eq!(
        (reply.as_deref(), chat.open_sales(), chat.reserved_fiat()),
        (
            Some(PAY_46480),
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]],
            vec![46_480]
        )
    );
}

#[test]
fn in_custody_confirm_on_other_amount_46480_opens_the_sale_with_no_address_and_no_destination() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren_in_custody());
    chat.walk(&["1", "5", "46480"]);
    let reply = chat.send("1");
    assert_eq!(
        (reply.as_deref(), chat.open_sales(), chat.reserved_fiat()),
        (
            Some(PAY_46480),
            vec![vec![(46_480, 560_000, None)]],
            vec![46_480]
        )
    );
}

#[test]
fn other_amount_1000_then_confirm_and_bc1qxy2k_opens_1000_and_reserves_1000() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5", "1000", "1"]);
    let reply = chat.send(ADDRESS);
    assert_eq!(
        (reply.as_deref(), chat.open_sales(), chat.reserved_fiat()),
        (
            Some(PAY_1000),
            vec![vec![(1_000, 11_682, Some(ADDRESS.to_owned()))]],
            vec![1_000]
        )
    );
}

#[test]
fn given_the_worked_p1_s_open_sale_of_46480_buy_shows_that_sale() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5", "46480", "1", ADDRESS]);
    assert_eq!(chat.send("buy").as_deref(), Some(PAY_46480));
}

#[test]
fn the_pay_screen_is_the_open_sale_s_pay_screen_after_bb_stops_and_starts_again() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.walk(&["1", "5", "46480", "1", ADDRESS]);
    let mut chat = chat.restart(&folder);
    assert_eq!(chat.send("0").as_deref(), Some(PAY_46480));
}

fn with_no_lot_and_p2_known(folder: &Folder) -> Chat<FixedSpot> {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(folder, oracle, wren());
    chat.p2_sends("menu");
    chat.send("1");
    chat
}

#[test]
fn with_no_lot_buy_3_says_bb_cannot_fill_it_and_tells_p2_that_wren_wants_10000() {
    let folder = Folder::fresh();
    let mut chat = with_no_lot_and_p2_known(&folder);
    assert_eq!(
        chat.sends("3"),
        [
            (P2.to_owned(), WREN_WANTS_10000.to_owned()),
            (WREN.to_owned(), CANNOT_FILL.to_owned())
        ]
    );
}

#[test]
fn a_digit_that_repeats_that_screen_sends_p2_nothing() {
    let folder = Folder::fresh();
    let mut chat = with_no_lot_and_p2_known(&folder);
    chat.sends("3");
    assert_eq!(chat.sends("1"), [(WREN.to_owned(), CANNOT_FILL.to_owned())]);
}

#[test]
fn with_one_offered_lot_and_no_open_lot_other_amount_2500_says_bb_cannot_fill_it() {
    let folder = Folder::fresh();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(&folder, oracle, wren());
    chat.bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends(&mut chat.bb);
    chat.walk(&["trade", "1", "5"]);
    let reply = chat.send("2500");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(CANNOT_FILL), vec![0])
    );
}

fn two_offered_lots(folder: &Folder) -> Chat<FixedSpot> {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let mut chat = Chat::on_the_p1_main_menu(folder, oracle, wren());
    chat.bb.record_lot(offered_lot(), Time(0)).unwrap();
    chat.bb.record_lot(offered_lot(), Time(0)).unwrap();
    chat.p2_sends("menu");
    chat.p2_sends("4");
    chat.walk(&["trade", "1", "5"]);
    chat
}

#[test]
fn with_two_offered_lots_and_no_open_lot_other_amount_2500_says_bb_cannot_fill_it_and_tells_p2_leaving_p2_s_screen()
 {
    let folder = Folder::fresh();
    let mut chat = two_offered_lots(&folder);
    let sends = chat.sends("2500");
    let p2_screen = chat.p2_sends("1");
    assert_eq!(
        (sends, p2_screen.as_deref(), chat.reserved_fiat()),
        (
            vec![
                (P2.to_owned(), WREN_WANTS_2500.to_owned()),
                (WREN.to_owned(), CANNOT_FILL.to_owned())
            ],
            Some(SIGNAL_NUMBER_PROMPT),
            vec![0, 0]
        )
    );
}

fn on_the_46480_price_screen(folder: &Folder, p1: NewP1) -> Chat<FixedSpot> {
    let mut chat = worked_lot_at_8000000(folder, p1);
    chat.walk(&["1", "5", "46480"]);
    chat
}

fn after_a_restart_spot_is_now(
    chat: Chat<FixedSpot>,
    folder: &Folder,
    fiat_per_bitcoin: u64,
) -> Chat<FixedSpot> {
    let chat = chat.restart(folder);
    chat.oracle.set(Some(spot(fiat_per_bitcoin)));
    chat
}

const FIVE_MINUTES: Time = Time(5 * MINUTE);

#[test]
fn after_a_restart_with_spot_now_10000000_confirm_shows_448000_sats_at_price_10375000_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let chat = on_the_46480_price_screen(&folder, wren());
    let mut chat = after_a_restart_spot_is_now(chat, &folder, 10_000_000);
    let reply = chat.send_at(FIVE_MINUTES, "1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(OTHER_AMOUNT_46480_AT_SPOT_10000000), vec![0])
    );
}

#[test]
fn after_that_moved_price_confirm_leads_to_the_address_prompt_and_bc1qxy2k_opens_46480_for_448000_sats()
 {
    let folder = Folder::fresh();
    let chat = on_the_46480_price_screen(&folder, wren());
    let mut chat = after_a_restart_spot_is_now(chat, &folder, 10_000_000);
    chat.send_at(FIVE_MINUTES, "1");
    let prompt = chat.send_at(FIVE_MINUTES, "1");
    chat.send_at(FIVE_MINUTES, ADDRESS);
    assert_eq!(
        (prompt.as_deref(), chat.open_sales()),
        (
            Some(ADDRESS_PROMPT),
            vec![vec![(46_480, 448_000, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn after_a_restart_a_custody_p1_s_confirm_at_spot_10000000_shows_the_new_price_then_opens_448000_sats_with_no_destination()
 {
    let folder = Folder::fresh();
    let chat = on_the_46480_price_screen(&folder, wren_in_custody());
    let mut chat = after_a_restart_spot_is_now(chat, &folder, 10_000_000);
    let replies = ["1", "1"].map(|text| chat.send_at(FIVE_MINUTES, text));
    assert_eq!(
        (replies.each_ref().map(Option::as_deref), chat.open_sales()),
        (
            [Some(OTHER_AMOUNT_46480_AT_SPOT_10000000), Some(PAY_46480)],
            vec![vec![(46_480, 448_000, None)]]
        )
    );
}

#[test]
fn after_a_restart_with_spot_now_6000000_confirm_says_sats_are_not_available_and_opens_no_sale() {
    let folder = Folder::fresh();
    let chat = on_the_46480_price_screen(&folder, wren());
    let mut chat = after_a_restart_spot_is_now(chat, &folder, 6_000_000);
    let reply = chat.send_at(FIVE_MINUTES, "1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(SATS_NOT_AVAILABLE), vec![0])
    );
}

#[test]
fn after_a_restart_with_no_spot_now_confirm_says_there_is_no_price_and_opens_no_sale() {
    let folder = Folder::fresh();
    let chat = on_the_46480_price_screen(&folder, wren());
    let mut chat = chat.restart(&folder);
    chat.oracle.set(None);
    let reply = chat.send_at(Time(65 * MINUTE + SECOND), "1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(NO_PRICE), vec![0])
    );
}

#[test]
fn after_a_restart_at_the_address_prompt_bc1qxy2k_opens_46480_for_560000_sats() {
    let folder = Folder::fresh();
    let mut chat = on_the_46480_price_screen(&folder, wren());
    chat.send("1");
    let mut chat = chat.restart(&folder);
    chat.send(ADDRESS);
    assert_eq!(
        chat.open_sales(),
        vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]]
    );
}

#[test]
fn in_custody_at_spot_10000000_then_8000000_confirm_on_other_amount_46480_shows_560000_sats_at_price_8300000_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren_in_custody());
    chat.oracle.set(Some(spot(10_000_000)));
    chat.walk(&["1", "5", "46480"]);
    chat.oracle.set(Some(spot(8_000_000)));
    let reply = chat.send_at(FIVE_MINUTES, "1");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(OTHER_AMOUNT_46480), vec![0])
    );
}

fn at_the_address_prompt_spot_moves_to_10000000(folder: &Folder, restart: bool) -> Chat<FixedSpot> {
    let mut chat = on_the_46480_price_screen(folder, wren());
    chat.send("1");
    if restart {
        chat = chat.restart(folder);
    }
    chat.oracle.set(Some(spot(10_000_000)));
    chat
}

#[test]
fn after_a_restart_at_the_address_prompt_with_spot_now_10000000_the_address_shows_the_new_price_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut chat = at_the_address_prompt_spot_moves_to_10000000(&folder, true);
    let reply = chat.send_at(FIVE_MINUTES, ADDRESS);
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(OTHER_AMOUNT_46480_AT_SPOT_10000000), vec![0])
    );
}

#[test]
fn after_that_address_confirm_opens_46480_for_448000_sats_with_that_destination_and_does_not_ask_for_the_address()
 {
    let folder = Folder::fresh();
    let mut chat = at_the_address_prompt_spot_moves_to_10000000(&folder, true);
    chat.send_at(FIVE_MINUTES, ADDRESS);
    let reply = chat.send_at(FIVE_MINUTES, "1");
    assert_eq!(
        (reply.as_deref(), chat.open_sales()),
        (
            Some(PAY_46480),
            vec![vec![(46_480, 448_000, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn after_a_restart_at_the_address_prompt_with_spot_now_6000000_the_address_says_sats_are_not_available_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut chat = on_the_46480_price_screen(&folder, wren());
    chat.send("1");
    let mut chat = after_a_restart_spot_is_now(chat, &folder, 6_000_000);
    let reply = chat.send_at(FIVE_MINUTES, ADDRESS);
    assert_eq!(
        (reply.as_deref(), chat.open_sales()),
        (Some(SATS_NOT_AVAILABLE), vec![vec![]])
    );
}

#[test]
fn with_no_restart_spot_moving_to_10000000_on_the_price_screen_gives_those_same_replies() {
    let folder = Folder::fresh();
    let mut chat = on_the_46480_price_screen(&folder, wren());
    chat.oracle.set(Some(spot(10_000_000)));
    let replies = ["1", "1", ADDRESS].map(|text| chat.send_at(FIVE_MINUTES, text));
    assert_eq!(
        (replies.each_ref().map(Option::as_deref), chat.open_sales()),
        (
            [
                Some(OTHER_AMOUNT_46480_AT_SPOT_10000000),
                Some(ADDRESS_PROMPT),
                Some(PAY_46480)
            ],
            vec![vec![(46_480, 448_000, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn with_no_restart_spot_moving_to_10000000_at_the_address_prompt_gives_those_same_replies() {
    let folder = Folder::fresh();
    let mut chat = at_the_address_prompt_spot_moves_to_10000000(&folder, false);
    let replies = [ADDRESS, "1"].map(|text| chat.send_at(FIVE_MINUTES, text));
    assert_eq!(
        (replies.each_ref().map(Option::as_deref), chat.open_sales()),
        (
            [Some(OTHER_AMOUNT_46480_AT_SPOT_10000000), Some(PAY_46480)],
            vec![vec![(46_480, 448_000, Some(ADDRESS.to_owned()))]]
        )
    );
}

#[test]
fn with_a_send_later_external_sale_of_975000_sats_for_78000_on_the_worked_lot_naming_10000_opens_on_the_newer_lot_at_premium_4_percent_and_price_8320000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    chat.records_a_send_later_external_sale(1, 975_000, 78_000);
    let opened = premium_and_price(chat.wren_opens_a_sale(10_000).as_ref());
    assert_eq!(
        (
            opened,
            chat.open_sales(),
            chat.reserved_fiat(),
            chat.recovered_fiat()
        ),
        (
            ("4%".to_owned(), Some(8_320_000)),
            vec![vec![], vec![(10_000, 120_192, Some(ADDRESS.to_owned()))]],
            vec![0, 10_000],
            vec![78_000, 0]
        )
    );
}

#[test]
fn with_send_later_external_sales_of_975000_for_78000_and_240000_for_18000_on_both_lots_naming_2500_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder, wren());
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    chat.records_a_send_later_external_sale(1, 975_000, 78_000);
    chat.records_a_send_later_external_sale(2, 240_000, 18_000);
    chat.wren_opens_a_sale(2_500);
    assert_eq!(
        (chat.open_sales(), chat.reserved_fiat()),
        (vec![vec![], vec![]], vec![0, 0])
    );
}

fn after_a_send_later_external_sale_of_946416_for_59151(folder: &Folder) -> Chat<FixedSpot> {
    let mut chat = worked_lot_at_8000000(folder, wren());
    chat.bb.add_p1(cid()).unwrap().unwrap();
    chat.records_a_send_later_external_sale(1, 946_416, 59_151);
    chat
}

#[test]
fn after_a_send_later_external_sale_of_946416_sats_for_59151_the_p1c_naming_10101_takes_the_last_120250_sats_at_premium_5_percent_and_price_8400000_and_the_lot_stays_open()
 {
    let folder = Folder::fresh();
    let mut chat = after_a_send_later_external_sale_of_946416_for_59151(&folder);
    let opened = premium_and_price(chat.cid_opens_a_sale(10_101).as_ref());
    assert_eq!(
        (
            opened,
            chat.open_sales(),
            chat.reserved_fiat(),
            chat.saleable_sats(),
            states(&chat)
        ),
        (
            ("5%".to_owned(), Some(8_400_000)),
            vec![vec![(10_101, 120_250, None)]],
            vec![10_101],
            vec![0],
            vec![LotState::Open]
        )
    );
}

#[test]
fn after_that_p1c_sale_another_p1_naming_2500_opens_no_sale_and_the_lot_stays_open() {
    let folder = Folder::fresh();
    let mut chat = after_a_send_later_external_sale_of_946416_for_59151(&folder);
    chat.cid_opens_a_sale(10_101);
    chat.wren_opens_a_sale(2_500);
    assert_eq!(
        (chat.open_sales(), states(&chat)),
        (vec![vec![(10_101, 120_250, None)]], vec![LotState::Open])
    );
}

#[test]
fn confirming_the_fiat_of_that_p1c_sale_leaves_recovered_fiat_69252() {
    let folder = Folder::fresh();
    let mut chat = after_a_send_later_external_sale_of_946416_for_59151(&folder);
    let Some(SaleOutcome::Opened { sale, .. }) = chat.cid_opens_a_sale(10_101) else {
        panic!("the P1C's sale opens");
    };
    chat.bb.confirm_fiat(sale, Time(0)).unwrap();
    assert_eq!(chat.recovered_fiat(), vec![69_252]);
}
