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
    CustodyMode, ExternalSale, LotId, LotState, Offering, Recorded, Sending, Time,
};
use bitcoin_buddy::domain::pricing::NoSale;
use bitcoin_buddy::domain::{Message, NewP1, Sender, SignalNumber};
use bitcoin_buddy::ports::PriceOracle;
use per_bitcoin::per_bitcoin as spot;
use rupee_desk::open;
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;
use worked_lot::worked_lot;
use wren::{WREN, wren};

const P2: &str = "+910000000000";
const ADA: &str = "+910000000001";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const OTHER_AMOUNT_50001: &str = "\
That is above the maximum buy of Rs. 50,000.

2. Change amount
0. Go back";

const OTHER_AMOUNT_25000: &str = "\
I can't fill this right now. Try a smaller amount, or check back later.
Available now: 320,512 sats, for Rs. 20,000

2. Change amount
0. Go back";

const OTHER_AMOUNT_30000: &str = "\
I can't fill this right now. Try a smaller amount, or check back later.
Available now: 312,175 sats, for Rs. 24,999

2. Change amount
0. Go back";

const WREN_WANTS_25000: &str = "Wren wants to buy Rs. 25,000, and no open lot has room for it. Record an open lot in Inventory.";

const SIGNAL_NUMBER_PROMPT: &str =
    "1/8 Enter the Signal number, with the country code, like +91 00000 00000.\n\n0. Go back";

fn ada() -> NewP1 {
    NewP1 {
        signal_number: ADA.parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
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

/// The fiat of the maximum available, and the sats it buys.
fn maximum_available(outcome: Option<&SaleOutcome>) -> (u64, u128) {
    let Some(SaleOutcome::NoSale(NoSale::OversizedRequest { maximum_available })) = outcome else {
        panic!("not an oversized request: {outcome:?}");
    };
    (maximum_available.fiat.get(), maximum_available.sats().get())
}

struct Chat<O> {
    bb: Bb,
    oracle: O,
    p1: Sender,
}

impl<O: PriceOracle> Chat<O> {
    fn on_the_p1_main_menu(folder: &Folder, oracle: O) -> Self {
        let p1 = wren();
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
            "I hold it",
            "trade",
        ]);
        chat
    }

    fn send(&mut self, text: &str) -> Option<String> {
        let message = Message {
            sender: self.p1.clone(),
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb
            .receive(&message, &FakeClock::new(Time(0)), &self.oracle)
            .unwrap();
        answer_sends(&mut self.bb).pop()
    }

    /// What BB sends for `text`, each as its recipient and its body, in order of recipient.
    fn sends(&mut self, sender: Sender, text: &str) -> Vec<(String, String)> {
        let message = Message {
            sender,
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

    fn wren_sends(&mut self, text: &str) -> Vec<(String, String)> {
        self.sends(self.p1.clone(), text)
    }

    fn p2_sends(&mut self, text: &str) -> Vec<(String, String)> {
        self.sends(Sender::P2(number(P2)), text)
    }

    fn walk(&mut self, texts: &[&str]) {
        for text in texts {
            self.send(text);
        }
    }

    fn opens_a_sale(&mut self, p1: &str, fiat: u64) -> Option<SaleOutcome> {
        let destination = Some(ADDRESS.parse().unwrap());
        let request = Request::Fiat(fiat.into());
        let bb = &mut self.bb;
        bb.open_sale(&number(p1), request, destination, Time(0), &self.oracle)
            .unwrap()
    }

    fn wren_opens_a_sale(&mut self, fiat: u64) -> Option<SaleOutcome> {
        self.opens_a_sale(WREN, fiat)
    }

    fn wren_completes_a_purchase(&mut self, fiat: u64) {
        let Some(SaleOutcome::Opened { sale, .. }) = self.wren_opens_a_sale(fiat) else {
            panic!("no sale of {fiat} opened");
        };
        self.bb.confirm_fiat(sale, Time(0)).unwrap();
        answer_sends(&mut self.bb);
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

    fn reserved_fiat(&self) -> Vec<u64> {
        let lots = self.bb.lots().unwrap();
        lots.iter()
            .map(|(_, lot)| lot.reserved_fiat().get())
            .collect()
    }

    fn states(&self) -> Vec<LotState> {
        let lots = self.bb.lots().unwrap();
        lots.iter().map(|(_, lot)| lot.state()).collect()
    }
}

fn at_spot(folder: &Folder, fiat_per_bitcoin: u64) -> Chat<FixedSpot> {
    let oracle = FixedSpot::new(Some(spot(fiat_per_bitcoin)));
    Chat::on_the_p1_main_menu(folder, oracle)
}

fn worked_lot_at_8000000(folder: &Folder) -> Chat<FixedSpot> {
    let mut chat = at_spot(folder, 8_000_000);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat
}

fn worked_and_newer_lot_at_base_price_5000000_at_6000000(folder: &Folder) -> Chat<FixedSpot> {
    let mut chat = at_spot(folder, 6_000_000);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat.bb
        .record_lot(newer_lot_at_base_price_5000000(), Time(0))
        .unwrap();
    chat
}

#[test]
fn with_a_completed_purchase_of_10000_in_the_30_days_naming_the_greatest_amount_bb_reads_opens_no_sale_and_says_above_the_maximum_buy_of_50000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.wren_completes_a_purchase(10_000);
    chat.walk(&["buy", "1", "5"]);
    let reply = chat.send("18446744073709551615");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat(), chat.states()),
        (Some(OTHER_AMOUNT_50001), vec![0], vec![LotState::Open])
    );
}

#[test]
fn naming_50001_opens_no_sale_and_reports_the_maximum_available_50000() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    let outcome = chat.wren_opens_a_sale(50_001);
    assert_eq!(
        (
            maximum_available(outcome.as_ref()),
            chat.reserved_fiat(),
            chat.states()
        ),
        ((50_000, 602_409), vec![0], vec![LotState::Open])
    );
}

#[test]
fn naming_80001_opens_no_sale_and_reports_the_maximum_available_50000() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    let outcome = chat.wren_opens_a_sale(80_001);
    assert_eq!(
        (
            maximum_available(outcome.as_ref()),
            chat.reserved_fiat(),
            chat.states()
        ),
        ((50_000, 602_409), vec![0], vec![LotState::Open])
    );
}

#[test]
fn with_an_open_sale_of_46480_another_p1_naming_33521_opens_no_sale_and_reports_the_maximum_available_33520()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.bb.add_p1(ada()).unwrap().unwrap();
    chat.wren_opens_a_sale(46_480);
    let outcome = chat.opens_a_sale(ADA, 33_521);
    assert_eq!(
        (
            maximum_available(outcome.as_ref()),
            chat.reserved_fiat(),
            chat.states()
        ),
        ((33_520, 403_855), vec![46_480], vec![LotState::Open])
    );
}

#[test]
fn after_a_send_later_external_sale_of_1000000_sats_for_40000_naming_40000_opens_no_sale_and_reports_the_maximum_available_5599()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.records_a_send_later_external_sale(1, 1_000_000, 40_000);
    let outcome = chat.wren_opens_a_sale(40_000);
    assert_eq!(
        (
            maximum_available(outcome.as_ref()),
            chat.recovered_fiat(),
            chat.reserved_fiat(),
            chat.states()
        ),
        ((5_599, 66_654), vec![40_000], vec![0], vec![LotState::Open])
    );
}

#[test]
fn after_that_external_sale_naming_5600_above_the_saleable_sats_before_the_floor_reports_the_maximum_available_5599()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.records_a_send_later_external_sale(1, 1_000_000, 40_000);
    assert_eq!(
        maximum_available(chat.wren_opens_a_sale(5_600).as_ref()),
        (5_599, 66_654)
    );
}

#[test]
fn at_spot_7700000_naming_30000_priced_below_the_base_price_reports_the_maximum_available_24999() {
    let folder = Folder::fresh();
    let mut chat = at_spot(&folder, 7_700_000);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    let outcome = chat.wren_opens_a_sale(30_000);
    assert_eq!(
        (maximum_available(outcome.as_ref()), chat.reserved_fiat()),
        ((24_999, 312_175), vec![0])
    );
}

#[test]
fn with_a_send_later_external_sale_of_975000_for_78000_on_the_worked_lot_and_an_open_newer_lot_naming_25000_reports_the_maximum_available_20000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    chat.records_a_send_later_external_sale(1, 975_000, 78_000);
    let outcome = chat.wren_opens_a_sale(25_000);
    assert_eq!(
        (maximum_available(outcome.as_ref()), chat.reserved_fiat()),
        ((20_000, 240_384), vec![0, 0])
    );
}

#[test]
fn with_a_send_later_external_sale_of_240000_for_18000_on_the_newer_lot_naming_50001_reports_the_maximum_available_50000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    chat.records_a_send_later_external_sale(2, 240_000, 18_000);
    let outcome = chat.wren_opens_a_sale(50_001);
    assert_eq!(
        (maximum_available(outcome.as_ref()), chat.reserved_fiat()),
        ((50_000, 602_409), vec![0, 0])
    );
}

#[test]
fn at_spot_6000000_with_the_newer_lot_at_base_price_5000000_naming_25000_reports_the_maximum_available_20000_from_the_newer_lot()
 {
    let folder = Folder::fresh();
    let mut chat = worked_and_newer_lot_at_base_price_5000000_at_6000000(&folder);
    let outcome = chat.wren_opens_a_sale(25_000);
    assert_eq!(
        (maximum_available(outcome.as_ref()), chat.reserved_fiat()),
        ((20_000, 320_512), vec![0, 0])
    );
}

#[test]
fn with_send_later_external_sales_of_975000_for_78000_and_240000_for_18000_on_both_lots_naming_2500_reports_the_maximum_available_2000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.bb.record_lot(newer_lot(), Time(0)).unwrap();
    chat.records_a_send_later_external_sale(1, 975_000, 78_000);
    chat.records_a_send_later_external_sale(2, 240_000, 18_000);
    let outcome = chat.wren_opens_a_sale(2_500);
    assert_eq!(
        (maximum_available(outcome.as_ref()), chat.reserved_fiat()),
        ((2_000, 23_364), vec![0, 0])
    );
}

#[test]
fn other_amount_50001_says_above_the_maximum_buy_of_50000_and_opens_no_sale() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.walk(&["1", "5"]);
    let reply = chat.send("50001");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(OTHER_AMOUNT_50001), vec![0])
    );
}

#[test]
fn other_amount_25000_at_spot_6000000_with_the_newer_lot_at_base_price_5000000_shows_320512_sats_available_for_20000()
 {
    let folder = Folder::fresh();
    let mut chat = worked_and_newer_lot_at_base_price_5000000_at_6000000(&folder);
    chat.walk(&["1", "5"]);
    let reply = chat.send("25000");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(OTHER_AMOUNT_25000), vec![0, 0])
    );
}

#[test]
fn other_amount_30000_at_spot_7700000_priced_below_the_base_price_shows_312175_sats_available_for_24999()
 {
    let folder = Folder::fresh();
    let mut chat = at_spot(&folder, 7_700_000);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    chat.walk(&["1", "5"]);
    let reply = chat.send("30000");
    assert_eq!(
        (reply.as_deref(), chat.reserved_fiat()),
        (Some(OTHER_AMOUNT_30000), vec![0])
    );
}

fn wren_on_other_amount_and_p2_on_friends(folder: &Folder) -> Chat<FixedSpot> {
    let mut chat = worked_and_newer_lot_at_base_price_5000000_at_6000000(folder);
    for text in ["menu", "4"] {
        chat.p2_sends(text);
    }
    chat.walk(&["1", "5"]);
    chat
}

#[test]
fn other_amount_25000_above_the_maximum_available_20000_tells_p2_that_no_open_lot_has_room_and_leaves_p2_s_screen()
 {
    let folder = Folder::fresh();
    let mut chat = wren_on_other_amount_and_p2_on_friends(&folder);
    let sends = chat.wren_sends("25000");
    let p2_screen = chat.p2_sends("1");
    assert_eq!(
        (sends, p2_screen),
        (
            vec![
                (P2.to_owned(), WREN_WANTS_25000.to_owned()),
                (WREN.to_owned(), OTHER_AMOUNT_25000.to_owned())
            ],
            vec![(P2.to_owned(), SIGNAL_NUMBER_PROMPT.to_owned())]
        )
    );
}

#[test]
fn a_digit_that_repeats_the_maximum_available_sends_p2_nothing() {
    let folder = Folder::fresh();
    let mut chat = wren_on_other_amount_and_p2_on_friends(&folder);
    chat.wren_sends("25000");
    assert_eq!(
        chat.wren_sends("1"),
        [(WREN.to_owned(), OTHER_AMOUNT_25000.to_owned())]
    );
}

#[test]
fn other_amount_50001_above_the_maximum_buy_sends_p2_nothing() {
    let folder = Folder::fresh();
    let mut chat = worked_lot_at_8000000(&folder);
    chat.p2_sends("menu");
    chat.walk(&["1", "5"]);
    assert_eq!(
        chat.wren_sends("50001"),
        [(WREN.to_owned(), OTHER_AMOUNT_50001.to_owned())]
    );
}
