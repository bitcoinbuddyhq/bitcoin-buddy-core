mod onboarded;
mod sends;
mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{AcceptanceOutcome, Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    ExternalSale, Lot, LotEvent, LotEventId, LotId, LotState, Offering, Recorded, SaleState,
    Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{
    File, MainnetAddress, Message, NewIntroduction, NewP1, Sender, SignalNumber,
};
use onboarded::add_onboarded;
use sends::{answer_sends_until, answer_sends_with_recipients};
use support::Folder;
use toml::{Table, Value};

const P2: &str = "+910000000000";
const WREN: &str = "+910000000011";

const YOU_CANCELLED: &str = "\
You cancelled your sale of Rs. 46,480.
trade or buy opens the menu";

const I_CANCELLED: &str = "\
I cancelled your sale of Rs. 46,480. Do not pay it. If you already paid, message me.
trade or buy opens the menu";

const I_VE_PAID: &str =
    "You marked I've paid Rs. 46,480 to p2-lot@fixture. I'll confirm once it arrives.";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const WREN_S_SALE_CANCELLED_ON_P2_MAIN: &str = "\
Wren's sale of Rs. 46,480 cancelled.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const NO_OPEN_SALE_ON_P2_MAIN: &str = "\
There is no open sale.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk";

const WREN_S_SALE_CANCELLED_ON_OPEN_SALES: &str = "\
Wren's sale of Rs. 46,480 cancelled.
Choose the sale to open.
1. Cid — Rs. 33,520
0. Go back";

const OPEN_SALES_WITH_CID_S: &str = "\
Choose the sale to open.
1. Cid — Rs. 33,520
0. Go back";

const WREN_S_SALE: &str = "\
Wren — Rs. 46,480
Fiat account: p2-lot@fixture
1. Confirm fiat
2. Cancel
0. Go back";

const CANCEL_WREN_S_SALE: &str = "\
Cancel Wren's sale of Rs. 46,480?
1. Confirm
0. Go back";

const CANCEL_CID_S_SALE: &str = "\
Cancel Cid's sale of Rs. 33,520?
1. Confirm
0. Go back";

const CID_S_SALE: &str = "\
Cid — Rs. 33,520
Fiat account: p2-lot@fixture
1. Confirm fiat
2. Cancel
0. Go back";

const LOT_SALES_WITHOUT_WREN_S: &str = "\
Sales on lot 1:
External sale — Rs. 4,000, 50,000 sats, send now
0. Go back";

struct Desk {
    cases: Table,
    bb: Bb,
    now: Time,
    ran: BTreeMap<String, Time>,
    sales: BTreeMap<String, SaleRef>,
    folder: Folder,
}

impl Desk {
    fn new() -> Self {
        let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/cases");
        let read = |name| fs::read_to_string(cases.join(name)).unwrap();
        let folder = Folder::fresh();
        Self {
            cases: (read("worked-lot.toml") + &read("lot.toml"))
                .parse()
                .unwrap(),
            bb: Bb::open(&database_file(&folder)).unwrap(),
            now: Time(0),
            ran: BTreeMap::new(),
            sales: BTreeMap::new(),
            folder,
        }
    }

    fn at(given: &str) -> Self {
        let mut desk = Self::new();
        desk.reach(given);
        desk
    }

    fn with_wren_on_the_pay_screen_of(given: &str) -> Self {
        let mut desk = Self::at(given);
        desk.p2("menu");
        desk.wren("buy");
        desk
    }

    fn with_p2_on_wren_s_sale_of(given: &str) -> Self {
        let mut desk = Self::with_wren_on_the_pay_screen_of(given);
        desk.p2("1");
        desk.p2("1");
        desk
    }

    fn with_p2_on_the_confirm_for_wren_s_sale_of(given: &str) -> Self {
        let mut desk = Self::with_p2_on_wren_s_sale_of(given);
        desk.p2("2");
        desk
    }

    fn reach(&mut self, given: &str) {
        let Some(given) = self.cases["given"].get(given).cloned() else {
            return;
        };
        self.reach(text(&given["from"]));
        for act in given["acts"].as_array().unwrap().iter().map(text) {
            assert!(self.records(act), "{act} did not record");
        }
    }

    fn records(&mut self, name: &str) -> bool {
        let act = self.cases["act"][name].clone();
        if let Some(at) = act.get("at") {
            let (after, earlier) = text(at).split_once(" after ").unwrap();
            self.now = Time(self.ran[earlier].0 + millis(after));
        }
        self.ran.insert(name.to_owned(), self.now);
        let opened = match text(&act["kind"]) {
            "record an inventory lot" => {
                let lot = self.lot_terms(&act);
                return self.bb.record_lot(lot, self.now).unwrap().is_some();
            }
            "add a P1" => {
                self.add_after_the_referring_p1(text(&act["party"]));
                return true;
            }
            "release the next queued send" => {
                return !answer_sends_until(&mut self.bb, None, self.now).is_empty();
            }
            "enter the acquisition fee" => {
                let sats = number(&act["sats"]).into();
                let entered = self.bb.enter_acquisition_fee(LotId(1), sats);
                return entered.unwrap().is_some();
            }
            "record an external sale" => {
                let sale = ExternalSale {
                    fiat: number(&act["fiat"]).into(),
                    sats: number(&act["sats"]).into(),
                    send: match text(&act["send"]) {
                        "later" => Sending::Later,
                        send => panic!("{send}"),
                    },
                    note: None,
                };
                let recorded = self.bb.record_external_sale(LotId(1), sale);
                return recorded.unwrap().is_some();
            }
            "I've paid" => {
                let p1 = self.p1_of(text(&act["sale"]));
                return self.bb.mark_paid(&p1, self.now).unwrap().is_some();
            }
            "cancel a sale" => return self.cancels(&act),
            "open a sale" => {
                let (p1, destination) = self.buyer(&act);
                let request = Request::Fiat(number(&act["fiat"]).into());
                let oracle = FixedSpot::new(Some(per_bitcoin(&act["spot"])));
                let outcome = self
                    .bb
                    .open_sale(&p1, request, destination, self.now, &oracle);
                match outcome.unwrap() {
                    Some(SaleOutcome::Opened { sale, .. }) => sale,
                    _ => return false,
                }
            }
            "accept an offer" => {
                let (p1, destination) = self.buyer(&act);
                let outcome = self.bb.accept_offer(&p1, destination, self.now);
                match outcome.unwrap() {
                    Some(AcceptanceOutcome::Opened(sale)) => sale,
                    _ => return false,
                }
            }
            kind => panic!("{kind}"),
        };
        self.sales.insert(name.to_owned(), opened);
        true
    }

    fn cancels(&mut self, act: &Value) -> bool {
        let sale = text(&act["sale"]);
        let cancelled = match text(&act["by"]) {
            "P1" => {
                let p1 = self.p1_of(sale);
                self.bb.cancel_own_sale(&p1, self.now)
            }
            "P2" => self.bb.cancel_sale(self.sales[sale], self.now),
            by => panic!("{by}"),
        };
        cancelled.unwrap().is_some()
    }

    fn p1_of(&self, sale: &str) -> SignalNumber {
        let p1 = text(&self.cases["act"][sale]["p1"]);
        signal_number(&self.cases["party"][p1])
    }

    fn buyer(&self, act: &Value) -> (SignalNumber, Option<MainnetAddress>) {
        let party = &self.cases["party"][text(&act["p1"])];
        let address = party.get("payout_address");
        let address = address.map(|name| &self.cases["address"][text(name)]);
        let destination = address.map(|address| text(address).parse().unwrap());
        (signal_number(party), destination)
    }

    fn add_after_the_referring_p1(&mut self, name: &str) {
        let party = self.cases["party"][name].clone();
        let signal_number = signal_number(&party);
        let p1s = self.bb.p1s().unwrap();
        if p1s.iter().any(|(_, p1)| p1.signal_number == signal_number) {
            return;
        }
        let introduced_by = party.get("introduced_by").map(text);
        if let Some(referring) = introduced_by {
            self.add_after_the_referring_p1(referring);
        }
        let nickname = match name {
            "p1" => "Wren",
            "p1c" => "Cid",
            _ => panic!("{name}"),
        };
        let p1 = NewP1 {
            signal_number,
            display_name: nickname.to_owned(),
            nickname: nickname.to_owned(),
            base_premium: text(&party["base_premium"]).parse().unwrap(),
            introduction: introduced_by.map(|referring| NewIntroduction {
                referring_p1: self::signal_number(&self.cases["party"][referring]),
                referral_share: Some(text(&party["referral_share"]).parse().unwrap()),
            }),
            default_trade_amount: number(&party["default_trade_amount"]).into(),
            custody_mode: text(&party["custody_mode"]).parse().unwrap(),
        };
        add_onboarded(&mut self.bb, p1);
    }

    fn lot_terms(&self, act: &Value) -> Recorded {
        let terms = &self.cases["terms"][text(&act["terms"])];
        let offered = act.get("offered").is_some();
        Recorded {
            net_sats: number(&terms["net_sats"]).into(),
            acquisition_price: per_bitcoin(&terms["acquisition_price"]),
            purchase_cost: number(&terms["purchase_cost"]).into(),
            base_price: per_bitcoin(&terms["base_price"]),
            fiat_account: text(&terms["fiat_account"]).to_owned(),
            offering: if offered {
                Offering::Offered(screenshot())
            } else {
                Offering::NotOffered
            },
            comment: None,
        }
    }

    fn lot(&self) -> Lot {
        self.bb.lots().unwrap().swap_remove(0).1
    }

    fn state_and_reserved_fiat(&self) -> (LotState, u64) {
        (self.lot().state(), self.lot().reserved_fiat().get())
    }

    fn lot_events(&self) -> Vec<(LotEventId, Time, LotEvent)> {
        let file = Database::open(&database_file(&self.folder)).unwrap();
        file.lot_events(LotId(1)).unwrap()
    }

    fn state_of(&self, sale: &str) -> SaleState {
        self.lot().sale_state(self.sales[sale].sale).unwrap()
    }

    fn reads(&self, given: &str) -> (Table, Table) {
        let expected = self.cases["given"][given]["read"].as_table().unwrap();
        let lot = self.lot();
        let read = |(read, value): (&String, &Value)| {
            let now = match value.as_table() {
                Some(sales) => {
                    let state = |sale: &String| (sale.clone(), sale_state(self.state_of(sale)));
                    Value::Table(sales.keys().map(state).collect())
                }
                None => figure(&lot, read),
            };
            (read.clone(), now)
        };
        (expected.iter().map(read).collect(), expected.clone())
    }

    fn receive(&mut self, from: &str, text: &str) {
        let number = from.parse().unwrap();
        let message = Message {
            sender: if from == P2 {
                Sender::P2(number)
            } else {
                Sender::Other(number)
            },
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb.receive(&message, self.now, &NoSpot).unwrap();
    }

    fn sends(&mut self, from: &str, text: &str) -> Vec<(String, String)> {
        self.receive(from, text);
        answer_sends_with_recipients(&mut self.bb)
    }

    fn wren(&mut self, text: &str) -> Option<String> {
        last_to(WREN, self.sends(WREN, text))
    }

    fn p2(&mut self, text: &str) -> Option<String> {
        last_to(P2, self.sends(P2, text))
    }

    fn restart(self) -> Self {
        drop(self.bb);
        Self {
            bb: Bb::open(&database_file(&self.folder)).unwrap(),
            ..self
        }
    }
}

fn database_file(folder: &Folder) -> PathBuf {
    folder.path().join("bitcoin-buddy.db")
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn number(value: &Value) -> u64 {
    value.as_integer().unwrap().try_into().unwrap()
}

fn per_bitcoin(value: &Value) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(number(value).into()).unwrap()
}

fn signal_number(party: &Value) -> SignalNumber {
    text(&party["signal_number"]).parse().unwrap()
}

fn millis(after: &str) -> i64 {
    let (count, unit) = after.split_at(after.len() - 1);
    let seconds = match unit {
        "s" => 1,
        "h" => 60 * 60,
        _ => panic!("{after}"),
    };
    count.parse::<i64>().unwrap() * seconds * 1_000
}

fn screenshot() -> Screenshot {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Screenshot::try_from(&file).unwrap()
}

fn figure(lot: &Lot, read: &str) -> Value {
    let figure = match read {
        "lot" => {
            return match lot.state() {
                LotState::Offered => "offered".into(),
                LotState::Open => "open".into(),
                state => format!("{state:?}").into(),
            };
        }
        "acquisition_fee" => lot.acquisition_fee().unwrap().get(),
        "net_sats" => lot.net_sats().get(),
        "saleable_sats" => lot.saleable_sats().get(),
        "reserved_fiat" => lot.reserved_fiat().get().into(),
        "recovered_fiat" => lot.recovered_fiat().get().into(),
        _ => panic!("{read}"),
    };
    i64::try_from(figure).unwrap().into()
}

fn sale_state(state: SaleState) -> Value {
    match state {
        SaleState::Open { .. } => "open".into(),
        state => format!("{state:?}").into(),
    }
}

fn last_to(recipient: &str, sends: Vec<(String, String)>) -> Option<String> {
    let mut sends = sends.into_iter().rev();
    sends.find_map(|(to, body)| (to == recipient).then_some(body))
}

fn sent(to: &str, body: &str) -> (String, String) {
    (to.to_owned(), body.to_owned())
}

fn cancellations(events: &[(LotEventId, Time, LotEvent)]) -> usize {
    let cancellations = events
        .iter()
        .filter(|(_, _, event)| matches!(event, LotEvent::Cancellation { .. }));
    cancellations.count()
}

#[test]
fn p2_s_cancel_of_the_p1_sale_leaves_the_p1c_s_sale_open_the_lot_open_and_the_acquisition_fee_as_entered()
 {
    let mut desk = Desk::at("both_open_with_fee");
    let recorded = desk.records("cancel_p1_sale");
    let (reads, expected) = desk.reads("p1_cancelled_p1c_open");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_p1_s_cancel_before_i_ve_paid_releases_that_sale_s_reserved_fiat_and_sale_allocation() {
    let mut desk = Desk::at("p1_sale_open");
    let recorded = desk.records("p1_cancels_p1_sale");
    let (reads, expected) = desk.reads("p1_cancelled_by_p1");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_p1_s_cancel_after_i_ve_paid_leaves_the_sale_open() {
    let mut desk = Desk::at("p1_paid");
    let recorded = desk.records("p1_cancels_p1_sale");
    let (reads, expected) = desk.reads("p1_paid");
    assert_eq!((recorded, reads), (false, expected));
}

#[test]
fn a_cancellation_of_the_sale_that_holds_the_last_saleable_sats_leaves_the_lot_open() {
    let mut desk = Desk::at("p1c_holds_rest");
    let recorded = desk.records("cancel_p1c_rest_sale");
    let (reads, expected) = desk.reads("p1c_rest_cancelled");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_cancel_by_a_p1_with_no_open_sale_leaves_another_p1_s_sale_open() {
    let mut desk = Desk::at("p1c_holds_rest");
    let cancelled = desk.bb.cancel_own_sale(&WREN.parse().unwrap(), desk.now);
    assert_eq!(
        (cancelled.unwrap(), desk.state_of("p1c_opens_sale_for_rest")),
        (None, SaleState::Open { marked_paid: false })
    );
}

#[test]
fn p2_s_cancel_of_a_sale_that_is_not_open_records_nothing_and_tells_no_one() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("cancel_p1_sale");
    answer_sends_with_recipients(&mut desk.bb);
    let recorded = desk.records("cancel_p1_sale");
    let sends = answer_sends_with_recipients(&mut desk.bb);
    assert_eq!(
        (recorded, sends, cancellations(&desk.lot_events())),
        (false, vec![], 1)
    );
}

#[test]
fn a_cancellation_of_the_accepted_offer_in_the_first_24_hours_leaves_the_lot_offered_and_reserved_fiat_0()
 {
    let mut desk = Desk::at("p1_offer_accepted");
    desk.records("cancel_p1_offer_sale");
    assert_eq!(desk.state_and_reserved_fiat(), (LotState::Offered, 0));
}

#[test]
fn after_that_cancellation_the_p1c_s_acceptance_reserves_33520_and_the_lot_stays_offered() {
    let mut desk = Desk::at("p1_offer_accepted");
    desk.records("cancel_p1_offer_sale");
    desk.records("accept_p1c_offer");
    assert_eq!(desk.state_and_reserved_fiat(), (LotState::Offered, 33_520));
}

#[test]
fn with_both_offers_accepted_a_cancellation_in_the_first_24_hours_returns_the_closing_lot_to_offered_with_its_acquisition_fee()
 {
    let mut desk = Desk::at("both_offers_accepted_with_fee");
    let recorded = desk.records("cancel_p1_offer_sale");
    let (reads, expected) = desk.reads("offered_p1_cancelled");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn two_on_the_pay_screen_cancels_wren_s_sale_and_replies_that_it_is_cancelled() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let reply = desk.wren("2");
    assert_eq!(
        (reply.as_deref(), desk.state_of("p1_opens_sale")),
        (Some(YOU_CANCELLED), SaleState::Cancelled)
    );
}

#[test]
fn after_wren_s_2_there_is_no_open_sale_and_reserved_fiat_is_0() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("2");
    let lot = desk.lot();
    assert_eq!(
        (lot.open_sales().count(), lot.reserved_fiat().get()),
        (0, 0)
    );
}

#[test]
fn wren_s_2_sends_p2_nothing() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    assert_eq!(last_to(P2, desk.sends(WREN, "2")), None);
}

#[test]
fn after_wren_s_2_1_gets_no_reply_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("2");
    let replies = ["1", "buy"].map(|text| desk.wren(text));
    assert_eq!(
        replies.each_ref().map(Option::as_deref),
        [None, Some(P1_MENU)]
    );
}

#[test]
fn two_on_a_pay_screen_shown_before_the_i_ve_paid_command_cancels_nothing_and_shows_the_screen_i_ve_paid_replied()
 {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("p1_marks_paid");
    let reply = desk.wren("2");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(I_VE_PAID), 46_480)
    );
}

#[test]
fn after_i_ve_paid_2_repeats_the_screen_i_ve_paid_replied_and_the_sale_stays_open() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    let reply = desk.wren("2");
    assert_eq!(
        (
            reply.as_deref(),
            desk.state_of("p1_opens_sale"),
            desk.lot().reserved_fiat().get()
        ),
        (
            Some(I_VE_PAID),
            SaleState::Open { marked_paid: true },
            46_480
        )
    );
}

#[test]
fn p2_s_2_on_wren_s_sale_shows_a_confirm_cancels_nothing_and_sends_wren_nothing() {
    let mut desk = Desk::with_p2_on_wren_s_sale_of("p1_sale_open");
    let sends = desk.sends(P2, "2");
    assert_eq!(
        (
            sends,
            desk.state_of("p1_opens_sale"),
            desk.lot().reserved_fiat().get()
        ),
        (
            vec![sent(P2, CANCEL_WREN_S_SALE)],
            SaleState::Open { marked_paid: false },
            46_480
        )
    );
}

#[test]
fn two_sent_twice_on_open_sales_shows_cid_s_sale_and_then_its_confirm_and_cancels_nothing() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    let replies = ["2", "2"].map(|text| desk.p2(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            desk.lot().reserved_fiat().get()
        ),
        ([Some(CID_S_SALE), Some(CANCEL_CID_S_SALE)], 80_000)
    );
}

#[test]
fn two_9_and_abc_on_that_confirm_each_repeat_it_and_cancel_nothing() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let replies = ["2", "9", "abc"].map(|text| desk.p2(text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            desk.lot().reserved_fiat().get()
        ),
        ([Some(CANCEL_WREN_S_SALE); 3], 46_480)
    );
}

#[test]
fn zero_on_that_confirm_shows_wren_s_sale_and_cancels_nothing() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let reply = desk.p2("0");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(WREN_S_SALE), 46_480)
    );
}

#[test]
fn p2_s_1_on_that_confirm_cancels_wren_s_sale_and_replies_that_above_the_p2_main_menu() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(WREN_S_SALE_CANCELLED_ON_P2_MAIN), 0)
    );
}

#[test]
fn p2_s_1_on_that_confirm_tells_wren_not_to_pay_the_sale() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let sends = desk.sends(P2, "1");
    assert_eq!(last_to(WREN, sends).as_deref(), Some(I_CANCELLED));
}

#[test]
fn after_p2_cancels_wren_s_1_gets_no_reply_and_tells_p2_nothing_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    desk.p2("1");
    let sends = ["1", "buy"].map(|text| desk.sends(WREN, text));
    assert_eq!(sends, [vec![], vec![sent(WREN, P1_MENU)]]);
}

#[test]
fn after_i_ve_paid_p2_s_1_on_that_confirm_cancels_wren_s_sale_and_tells_wren_the_same() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    for text in ["1", "1", "2"] {
        desk.p2(text);
    }
    let sends = desk.sends(P2, "1");
    assert_eq!(
        (sends, desk.lot().reserved_fiat().get()),
        (
            vec![
                sent(WREN, I_CANCELLED),
                sent(P2, WREN_S_SALE_CANCELLED_ON_P2_MAIN)
            ],
            0
        )
    );
}

#[test]
fn with_cid_s_sale_open_too_p2_s_1_on_that_confirm_replies_above_open_sales_with_cid_s_and_sends_cid_nothing()
 {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("both_sales_open");
    assert_eq!(
        desk.sends(P2, "1"),
        [
            sent(WREN, I_CANCELLED),
            sent(P2, WREN_S_SALE_CANCELLED_ON_OPEN_SALES)
        ]
    );
}

fn after_wren_cancels_under(p2_on: impl Fn() -> Desk) -> [(Option<String>, bool); 4] {
    ["1", "2", "0", "9"].map(|text| {
        let mut desk = p2_on();
        desk.wren("2");
        let before = desk.lot_events();
        let reply = desk.p2(text);
        (reply, desk.lot_events() == before)
    })
}

#[test]
fn once_wren_cancels_the_sale_p2_is_on_1_2_0_and_9_each_record_nothing_and_say_there_is_no_open_sale()
 {
    let after_each = after_wren_cancels_under(|| Desk::with_p2_on_wren_s_sale_of("p1_sale_open"));
    assert_eq!(
        after_each
            .each_ref()
            .map(|(reply, same)| (reply.as_deref(), *same)),
        [(Some(NO_OPEN_SALE_ON_P2_MAIN), true); 4]
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_asked_to_confirm_1_2_0_and_9_each_record_nothing_and_say_there_is_no_open_sale()
 {
    let after_each = after_wren_cancels_under(|| {
        Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open")
    });
    assert_eq!(
        after_each
            .each_ref()
            .map(|(reply, same)| (reply.as_deref(), *same)),
        [(Some(NO_OPEN_SALE_ON_P2_MAIN), true); 4]
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_on_with_cid_s_open_2_cancels_nothing_and_shows_open_sales_with_cid_s()
 {
    let mut desk = Desk::with_p2_on_wren_s_sale_of("both_sales_open");
    desk.wren("2");
    let reply = desk.p2("2");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 33_520)
    );
}

#[test]
fn once_wren_cancels_the_sale_p2_is_asked_to_confirm_with_cid_s_open_1_cancels_nothing_and_shows_open_sales_with_cid_s()
 {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("both_sales_open");
    desk.wren("2");
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 33_520)
    );
}

#[test]
fn once_wren_s_sale_is_cancelled_there_is_no_offer_to_show_from_a_lot_offered_during_it() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.records("record_offered_lot");
    desk.wren("2");
    let outcome = desk.bb.accept_offer(&WREN.parse().unwrap(), None, desk.now);
    assert_eq!(
        (outcome.unwrap(), desk.wren("buy").as_deref()),
        (Some(AcceptanceOutcome::NoOffer), Some(P1_MENU))
    );
}

#[test]
fn after_p2_cancels_wren_s_sale_lot_sales_lists_the_external_sale_and_not_wren_s() {
    let mut desk = Desk::at("p1_sale_open");
    let recipient = text(&desk.cases["address"]["ar0s"]).parse().unwrap();
    let sale = ExternalSale {
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now { recipient },
        note: None,
    };
    desk.bb.record_external_sale(LotId(1), sale).unwrap();
    desk.records("cancel_p1_sale");
    let replies = ["menu", "3", "2", "2"].map(|text| desk.p2(text));
    assert_eq!(replies[3].as_deref(), Some(LOT_SALES_WITHOUT_WREN_S));
}

#[test]
fn a_p1_s_cancel_command_drops_each_unsent_pay_screen_and_buy_shows_the_p1_menu() {
    let mut desk = Desk::at("p1_sale_open");
    desk.receive(WREN, "buy");
    desk.receive(WREN, "buy");
    desk.records("p1_cancels_p1_sale");
    assert_eq!(desk.sends(WREN, "buy"), [sent(WREN, P1_MENU)]);
}

#[test]
fn p2_s_cancel_leaves_wren_s_unsent_i_ve_paid_reply_and_announcement_to_go_before_its_message() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.receive(WREN, "1");
    desk.bb.announce("Desk note", None, desk.now).unwrap();
    desk.records("cancel_p1_sale");
    let mut sends = answer_sends_with_recipients(&mut desk.bb);
    sends.retain(|(to, _)| to == WREN);
    assert_eq!(
        sends,
        [I_VE_PAID, "Desk note", I_CANCELLED].map(|body| sent(WREN, body))
    );
}

#[test]
fn after_a_restart_2_on_the_pay_screen_cancels_wren_s_sale_with_the_same_reply() {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut desk = desk.restart();
    let reply = desk.wren("2");
    assert_eq!(
        (reply.as_deref(), desk.state_of("p1_opens_sale")),
        (Some(YOU_CANCELLED), SaleState::Cancelled)
    );
}

#[test]
fn after_p2_cancels_wren_s_sale_and_a_restart_wren_s_1_gets_no_reply() {
    let mut desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    desk.p2("1");
    let mut desk = desk.restart();
    assert_eq!(desk.wren("1"), None);
}

#[test]
fn after_a_restart_on_cancel_s_confirm_1_cancels_wren_s_sale() {
    let desk = Desk::with_p2_on_the_confirm_for_wren_s_sale_of("p1_sale_open");
    let mut desk = desk.restart();
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.state_of("p1_opens_sale")),
        (Some(WREN_S_SALE_CANCELLED_ON_P2_MAIN), SaleState::Cancelled)
    );
}

#[test]
fn after_a_restart_on_open_sales_with_wren_s_sale_on_row_1_cancelled_2_opens_cid_s() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    desk.wren("2");
    let mut desk = desk.restart();
    assert_eq!(desk.p2("2").as_deref(), Some(CID_S_SALE));
}

#[test]
fn after_a_restart_on_open_sales_with_wren_s_sale_on_row_1_cancelled_1_records_nothing_and_shows_only_cid_s()
 {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    desk.wren("2");
    let mut desk = desk.restart();
    let reply = desk.p2("1");
    assert_eq!(
        (reply.as_deref(), desk.lot().reserved_fiat().get()),
        (Some(OPEN_SALES_WITH_CID_S), 33_520)
    );
}
