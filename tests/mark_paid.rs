mod sends;
mod support;

use std::path::PathBuf;

use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    CustodyMode, LotEvent, LotId, Offering, Recorded, SaleState, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, NewP1, Sender, SignalNumber};
use sends::{answer_sends, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const I_VE_PAID_2500: &str =
    "You marked I've paid Rs. 2,500 to p2-lot@fixture. I'll confirm once it arrives.";

const I_VE_PAID_46480: &str =
    "You marked I've paid Rs. 46,480 to p2-lot@fixture. I'll confirm once it arrives.";

const WREN_S_NOTICE: &str = "Wren marked I've paid on a sale of Rs. 46,480. Check p2-lot@fixture, then confirm the fiat in Open sales.";

const OPEN_SALES: &str = "\
Choose the sale to open.
1. Wren — Rs. 46,480
0. Go back";

const WREN_S_SALE: &str = "\
Wren — Rs. 46,480
Fiat account: p2-lot@fixture
1. Confirm fiat
2. Cancel
0. Go back";

const TO_BE_IMPLEMENTED_ON_WREN_S_SALE: &str = "\
To be implemented.
Wren — Rs. 46,480
Fiat account: p2-lot@fixture
1. Confirm fiat
2. Cancel
0. Go back";

const BEA_S_SALE: &str = "\
Bea — Rs. 40,000
Fiat account: p2-lot@fixture
1. Confirm fiat
2. Cancel
0. Go back";

const TO_THE_CONFIRM: [&str; 9] = [
    "menu",
    "3",
    "1",
    "1066666",
    "7500000",
    "8000000",
    "p2-lot@fixture",
    "2",
    "2",
];

fn wren() -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Ren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn friend(signal_number: &str, nickname: &str) -> NewP1 {
    NewP1 {
        signal_number: signal_number.parse().unwrap(),
        display_name: "Friend".to_owned(),
        nickname: nickname.to_owned(),
        ..wren()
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

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn number(text: &str) -> SignalNumber {
    text.parse().unwrap()
}

fn database_file(folder: &Folder) -> PathBuf {
    folder.path().join("bitcoin-buddy.db")
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&database_file(folder)).unwrap()
}

type OpenSale = (u64, u128, Option<String>);

const MARKED_PAID: SaleState = SaleState::Open { marked_paid: true };

struct Chat {
    bb: Bb,
    oracle: FixedSpot,
    p1: Sender,
}

impl Chat {
    fn worked_lot_at_8000000(folder: &Folder) -> Self {
        let mut bb = open(folder);
        bb.add_p1(wren()).unwrap().unwrap();
        answer_sends(&mut bb);
        bb.record_lot(worked_lot(), Time(0)).unwrap();
        let mut chat = Self {
            bb,
            oracle: FixedSpot::new(Some(spot(8_000_000))),
            p1: Sender::Other(number(WREN)),
        };
        chat.walk(&[
            "start",
            "sip",
            "4 years",
            "Bitcoin only",
            "Signal only",
            "I hold it",
            "trade",
        ]);
        chat
    }

    fn on_the_46480_pay_screen(folder: &Folder) -> Self {
        let mut chat = Self::worked_lot_at_8000000(folder);
        chat.walk(&["1", "5", "46480", "1", ADDRESS]);
        chat.p2_sends("menu");
        chat
    }

    fn receive(&mut self, sender: Sender, text: &str) -> Vec<(String, String)> {
        let message = Message {
            sender,
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb.receive(&message, Time(0), &self.oracle).unwrap();
        answer_sends_with_recipients(&mut self.bb)
    }

    fn sends(&mut self, text: &str) -> Vec<(String, String)> {
        self.receive(self.p1.clone(), text)
    }

    fn send(&mut self, text: &str) -> Option<String> {
        last_to(&self.sends(text), WREN)
    }

    fn walk(&mut self, texts: &[&str]) {
        for text in texts {
            self.send(text);
        }
    }

    fn p2_sends(&mut self, text: &str) -> Option<String> {
        last_to(&self.receive(Sender::P2(number(P2)), text), P2)
    }

    fn p2_walk(&mut self, texts: &[&str]) {
        for text in texts {
            self.p2_sends(text);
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

    fn opens_a_sale(&mut self, p1: &str, fiat: u64) -> LotId {
        let destination = Some(ADDRESS.parse().unwrap());
        let request = Request::Fiat(fiat.into());
        let opened = self
            .bb
            .open_sale(&number(p1), request, destination, Time(0), &self.oracle);
        match opened.unwrap() {
            Some(SaleOutcome::Opened { sale, .. }) => sale.lot,
            outcome => panic!("no sale opened: {outcome:?}"),
        }
    }

    fn mark_paid(&mut self) -> Vec<(String, String)> {
        self.bb.mark_paid(&number(WREN), Time(0)).unwrap();
        answer_sends_with_recipients(&mut self.bb)
    }

    fn reserved_fiat(&self) -> Vec<u64> {
        let lots = self.bb.lots().unwrap();
        lots.iter()
            .map(|(_, lot)| lot.reserved_fiat().get())
            .collect()
    }

    fn open_sale_states(&self) -> Vec<Vec<SaleState>> {
        let lots = self.bb.lots().unwrap();
        let states = lots.iter().map(|(_, lot)| {
            let open = lot.open_sales().map(|(id, _)| lot.sale_state(id).unwrap());
            open.collect()
        });
        states.collect()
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

fn last_to(sends: &[(String, String)], recipient: &str) -> Option<String> {
    let mut to = sends.iter().filter(|(to, _)| to == recipient);
    to.next_back().map(|(_, body)| body.clone())
}

fn to(sends: &[(String, String)], recipient: &str) -> Vec<String> {
    let to = sends.iter().filter(|(to, _)| to == recipient);
    to.map(|(_, body)| body.clone()).collect()
}

fn i_ve_paid_lot_events(folder: &Folder) -> usize {
    let file = Database::open(&database_file(folder)).unwrap();
    let events = file.lot_events(LotId(1)).unwrap();
    let i_ve_paid = events
        .iter()
        .filter(|(_, _, event)| matches!(event, LotEvent::IvePaid { .. }));
    i_ve_paid.count()
}

fn the_46480_sale() -> Vec<Vec<OpenSale>> {
    vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]]
}

#[test]
fn one_on_the_pay_screen_is_i_ve_paid_and_replies_that_it_is_marked() {
    let folder = Folder::fresh();
    let mut chat = Chat::worked_lot_at_8000000(&folder);
    chat.walk(&["1", "1", "1", ADDRESS]);
    assert_eq!(chat.send("1").as_deref(), Some(I_VE_PAID_2500));
}

#[test]
fn any_digit_on_the_i_ve_paid_screen_repeats_it() {
    let folder = Folder::fresh();
    let mut chat = Chat::worked_lot_at_8000000(&folder);
    chat.walk(&["1", "1", "1", ADDRESS, "1"]);
    let replies = ["1", "2", "0", "9"].map(|text| chat.send(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(I_VE_PAID_2500); 4]
    );
}

#[test]
fn after_i_ve_paid_buy_and_trade_each_show_the_screen_i_ve_paid_replied() {
    let folder = Folder::fresh();
    let mut chat = Chat::worked_lot_at_8000000(&folder);
    chat.walk(&["1", "1", "1", ADDRESS, "1"]);
    let replies = ["buy", "trade"].map(|text| chat.send(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(I_VE_PAID_2500); 2]
    );
}

#[test]
fn i_ve_paid_sends_p2_in_note_to_self_the_nickname_the_fiat_and_the_fiat_account() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    let sends = chat.sends("1");
    assert_eq!(to(&sends, P2), vec![WREN_S_NOTICE.to_owned()]);
}

#[test]
fn after_that_notice_p2_main_1_shows_open_sales() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.send("1");
    assert_eq!(chat.p2_sends("1").as_deref(), Some(OPEN_SALES));
}

#[test]
fn open_sales_1_shows_that_sale_with_its_fiat_account() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.send("1");
    chat.p2_sends("1");
    assert_eq!(chat.p2_sends("1").as_deref(), Some(WREN_S_SALE));
}

#[test]
fn confirm_fiat_and_cancel_on_that_sale_each_answer_to_be_implemented_then_that_sale() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.send("1");
    chat.p2_walk(&["1", "1"]);
    let replies = ["1", "2"].map(|text| chat.p2_sends(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [Some(TO_BE_IMPLEMENTED_ON_WREN_S_SALE); 2]
    );
}

#[test]
fn zero_on_that_sale_shows_open_sales() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.send("1");
    chat.p2_walk(&["1", "1"]);
    assert_eq!(chat.p2_sends("0").as_deref(), Some(OPEN_SALES));
}

#[test]
fn after_i_ve_paid_and_open_sales_the_sale_stays_open_and_reserved_fiat_stays_46480() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.send("1");
    chat.p2_walk(&["1", "1", "1", "2", "0"]);
    assert_eq!(
        (chat.open_sale_states(), chat.reserved_fiat()),
        (vec![vec![MARKED_PAID]], vec![46_480])
    );
}

#[test]
fn p2_at_record_a_lot_s_confirm_when_the_notice_arrives_records_the_lot_with_1_and_the_sale_stays_open()
 {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.p2_walk(&TO_THE_CONFIRM);
    chat.send("1");
    chat.p2_sends("1");
    assert_eq!(chat.open_sale_states(), vec![vec![MARKED_PAID], vec![]]);
}

#[test]
fn the_i_ve_paid_command_on_the_open_sale_of_46480_notifies_p2_910000000000_and_the_sale_stays_open_with_reserved_fiat_46480()
 {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    let sends = chat.mark_paid();
    assert_eq!(
        (sends, chat.open_sales(), chat.reserved_fiat()),
        (
            vec![(P2.to_owned(), WREN_S_NOTICE.to_owned())],
            the_46480_sale(),
            vec![46_480]
        )
    );
}

#[test]
fn a_second_i_ve_paid_command_records_nothing_and_tells_p2_nothing() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.mark_paid();
    let second = chat.bb.mark_paid(&number(WREN), Time(0)).unwrap();
    let sends = answer_sends_with_recipients(&mut chat.bb);
    assert_eq!(
        (second, sends, i_ve_paid_lot_events(&folder)),
        (None, vec![], 1)
    );
}

#[test]
fn one_on_a_pay_screen_shown_before_the_i_ve_paid_command_records_no_second_i_ve_paid_and_tells_p2_nothing()
 {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.mark_paid();
    let sends = chat.sends("1");
    assert_eq!((to(&sends, P2), i_ve_paid_lot_events(&folder)), (vec![], 1));
}

#[test]
fn after_a_restart_the_pay_screen_s_1_tells_p2_and_the_sale_stays_open_with_reserved_fiat_46480() {
    let folder = Folder::fresh();
    let chat = Chat::on_the_46480_pay_screen(&folder);
    let mut chat = chat.restart(&folder);
    let sends = chat.sends("1");
    assert_eq!(
        (
            to(&sends, P2),
            to(&sends, WREN),
            chat.open_sales(),
            chat.reserved_fiat()
        ),
        (
            vec![WREN_S_NOTICE.to_owned()],
            vec![I_VE_PAID_46480.to_owned()],
            the_46480_sale(),
            vec![46_480]
        )
    );
}

#[test]
fn after_a_restart_on_open_sales_1_shows_the_sale_p2_was_shown() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.p2_sends("1");
    let mut chat = chat.restart(&folder);
    assert_eq!(chat.p2_sends("1").as_deref(), Some(WREN_S_SALE));
}

#[test]
fn after_a_restart_on_that_sale_s_screen_9_repeats_it() {
    let folder = Folder::fresh();
    let mut chat = Chat::on_the_46480_pay_screen(&folder);
    chat.p2_walk(&["1", "1"]);
    let mut chat = chat.restart(&folder);
    assert_eq!(chat.p2_sends("9").as_deref(), Some(WREN_S_SALE));
}

#[test]
fn a_sale_opened_on_an_older_lot_after_open_sales_was_shown_leaves_each_row_on_the_sale_p2_was_shown()
 {
    let folder = Folder::fresh();
    let mut chat = Chat::worked_lot_at_8000000(&folder);
    chat.bb.record_lot(worked_lot(), Time(0)).unwrap();
    for (signal_number, nickname) in [
        ("+910000000001", "Ada"),
        ("+910000000002", "Bea"),
        ("+910000000003", "Cid"),
    ] {
        chat.bb.add_p1(friend(signal_number, nickname)).unwrap();
    }
    chat.opens_a_sale("+910000000001", 46_480);
    chat.opens_a_sale("+910000000002", 40_000);
    chat.p2_walk(&["menu", "1"]);
    let cid_s_lot = chat.opens_a_sale("+910000000003", 10_000);
    let reply = chat.p2_sends("2");
    assert_eq!((cid_s_lot, reply.as_deref()), (LotId(1), Some(BEA_S_SALE)));
}
