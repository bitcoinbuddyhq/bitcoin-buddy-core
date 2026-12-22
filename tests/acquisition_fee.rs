mod sends;
mod support;

use std::fs;
use std::path::Path;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    ExternalSale, Lot, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{File, Message, NewIntroduction, NewP1, Sender, SignalNumber};
use sends::answer_sends;
use support::Folder;
use toml::{Table, Value};

const P2: &str = "+910000000000";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const CLOSING_SCREEN: &str = "\
Lot 1: closing
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 186,666 sats left, Rs. 0 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
6. Acquisition fee
0. Go back";

const ROW: &str = "6. Acquisition fee\n";

const PROMPT: &str = "\
Enter the acquisition fee in sats.

0. Go back";

const CONFIRM: &str = "\
Confirm this acquisition fee on lot 1.
Sats: 30,000

1. Confirm
0. Go back";

const CONFIRM_6_SATS: &str = "\
Confirm this acquisition fee on lot 1.
Sats: 6

1. Confirm
0. Go back";

struct Desk {
    cases: Table,
    bb: Bb,
    _folder: Folder,
}

impl Desk {
    fn new() -> Self {
        let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/spec/cases");
        let read = |name| fs::read_to_string(cases.join(name)).unwrap();
        let folder = Folder::fresh();
        let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
        bb.set_desk_currency(Currency::Rupees).unwrap();
        Self {
            cases: (read("worked-lot.toml") + &read("lot.toml"))
                .parse()
                .unwrap(),
            bb,
            _folder: folder,
        }
    }

    fn at(given: &str) -> Self {
        let mut desk = Self::new();
        desk.reach(given);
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

    fn records(&mut self, act: &str) -> bool {
        let act = &self.cases["act"][act];
        match text(&act["kind"]) {
            "record an inventory lot" => {
                let lot = self.worked_lot();
                self.bb.record_lot(lot, Time(0)).unwrap().is_some()
            }
            "add a P1" => {
                let p1 = self.p1(text(&act["party"]));
                self.bb.add_p1(p1).unwrap().is_some()
            }
            "open a sale" => {
                let party = &self.cases["party"][text(&act["p1"])];
                let address = party.get("payout_address");
                let address = address.map(|name| &self.cases["address"][text(name)]);
                let destination = address.map(|address| text(address).parse().unwrap());
                let request = Request::Fiat(number(&act["fiat"]).into());
                let oracle = FixedSpot::new(Some(per_bitcoin(&act["spot"])));
                let p1 = signal_number(party);
                let now = act.get("at").map_or(Time(0), hours_after_time_0);
                let outcome = self.bb.open_sale(&p1, request, destination, now, &oracle);
                matches!(outcome.unwrap(), Some(SaleOutcome::Opened { .. }))
            }
            "enter the acquisition fee" => {
                let sats = number(&act["sats"]);
                self.enters(sats)
            }
            kind => panic!("{kind}"),
        }
    }

    fn enters(&mut self, sats: u64) -> bool {
        let entered = self.bb.enter_acquisition_fee(LotId(1), sats.into());
        entered.unwrap().is_some()
    }

    fn sells_externally(&mut self, send: Sending) {
        let sale = ExternalSale {
            fiat_account: FiatAccountId(0),
            fiat: 80_000.into(),
            sats: 1_000_000.into(),
            send,
            note: None,
        };
        let recorded = self
            .bb
            .record_external_sale(LotId(1), sale, Time(0))
            .unwrap();
        assert!(recorded.is_some(), "the external sale did not record");
    }

    fn worked_lot(&self) -> Recorded {
        let terms = &self.cases["terms"]["worked"];
        Recorded {
            net_sats: number(&terms["net_sats"]).into(),
            acquisition_price: per_bitcoin(&terms["acquisition_price"]),
            purchase_cost: number(&terms["purchase_cost"]).into(),
            base_price: per_bitcoin(&terms["base_price"]),
            fiat_accounts: FiatAccounts::one(text(&terms["fiat_account"])),
            offering: Offering::NotOffered,
            comment: None,
        }
    }

    fn p1(&self, name: &str) -> NewP1 {
        let party = &self.cases["party"][name];
        let introduced_by = party.get("introduced_by");
        NewP1 {
            signal_number: signal_number(party),
            display_name: name.to_owned(),
            nickname: name.to_owned(),
            base_premium: text(&party["base_premium"]).parse().unwrap(),
            introduction: introduced_by.map(|referring| NewIntroduction {
                referring_p1: signal_number(&self.cases["party"][text(referring)]),
                referral_share: Some(text(&party["referral_share"]).parse().unwrap()),
            }),
            default_trade_amount: number(&party["default_trade_amount"]).into(),
            custody_mode: text(&party["custody_mode"]).parse().unwrap(),
        }
    }

    fn lot(&self) -> Lot {
        self.bb.lots().unwrap().swap_remove(0).1
    }

    fn fee(&self) -> Option<Sats> {
        self.lot().acquisition_fee()
    }

    fn reads(&self, given: &str) -> (Table, Table) {
        let expected = self.cases["given"][given]["read"].as_table().unwrap();
        let lot = self.lot();
        let read = |read: &String| (read.clone(), read_of(&lot, read));
        (expected.keys().map(read).collect(), expected.clone())
    }

    fn send(&mut self, text: &str) -> Option<String> {
        let message = Message {
            sender: Sender::P2(P2.parse().unwrap()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        self.bb
            .receive(&message, &FakeClock::new(Time(0)), &NoSpot)
            .unwrap();
        answer_sends(&mut self.bb).pop()
    }

    fn open_the_lots_screen(&mut self) -> String {
        let replies = ["menu", "3", "2"].map(|text| self.send(text));
        replies.into_iter().last().flatten().unwrap()
    }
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

fn hours_after_time_0(at: &Value) -> Time {
    let hours = text(at).strip_suffix("h after p1_opens_sale").unwrap();
    Time(hours.parse::<i64>().unwrap() * 60 * 60 * 1_000)
}

fn read_of(lot: &Lot, read: &str) -> Value {
    let figure = match read {
        "lot" if lot.state() == LotState::Closing => return "closing".into(),
        "lot" => return format!("{:?}", lot.state()).into(),
        "net_sats" => lot.net_sats().get(),
        "acquisition_fee" => match lot.acquisition_fee() {
            Some(fee) => fee.get(),
            None => return "none".into(),
        },
        "reserved_fiat" => lot.reserved_fiat().get().into(),
        "recovered_fiat" => lot.recovered_fiat().get().into(),
        _ => panic!("{read}"),
    };
    i64::try_from(figure).unwrap().into()
}

fn the_offered_lot() -> Desk {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    let mut desk = Desk::new();
    let offered_lot = Recorded {
        offering: Offering::Offered(Screenshot::try_from(&file).unwrap()),
        ..desk.worked_lot()
    };
    desk.bb.record_lot(offered_lot, Time(0)).unwrap();
    desk
}

fn the_settlement_pending_lot(send: Sending) -> Desk {
    let mut desk = the_offered_lot();
    desk.sells_externally(send);
    desk
}

fn at_the_prompt() -> Desk {
    let mut desk = Desk::at("both_sales_open");
    desk.open_the_lots_screen();
    desk.send("6");
    desk
}

fn on_the_confirm(sats: &str) -> Desk {
    let mut desk = at_the_prompt();
    desk.send(sats);
    desk
}

fn without_its_row(screen: &str) -> String {
    screen.replace(ROW, "")
}

fn recorded(screen: &str) -> String {
    format!("Acquisition fee of 30,000 sats recorded.\n{screen}")
}

fn not_accepted(screen: &str) -> String {
    format!("That was not accepted.\n{screen}")
}

#[test]
fn with_both_sales_open_an_acquisition_fee_records_and_the_lot_stays_closing_with_its_net_sats() {
    let mut desk = Desk::at("both_sales_open");
    let recorded = desk.records("enter_acquisition_fee");
    let (reads, expected) = desk.reads("both_open_with_fee");
    assert_eq!((recorded, reads), (true, expected));
}

#[test]
fn a_second_acquisition_fee_does_not_record_and_the_fee_entered_first_stays() {
    let mut desk = Desk::at("both_open_with_fee");
    let recorded = desk.records("enter_other_acquisition_fee");
    let (reads, expected) = desk.reads("both_open_with_fee");
    assert_eq!((recorded, reads), (false, expected));
}

#[test]
fn an_acquisition_fee_of_0_does_not_record_and_the_closing_lot_stays_as_it_was() {
    let mut desk = Desk::at("both_sales_open");
    let before = desk.lot();
    let recorded = desk.records("enter_acquisition_fee_of_0");
    let (reads, expected) = desk.reads("both_sales_open");
    assert_eq!((recorded, desk.lot(), reads), (false, before, expected));
}

#[test]
fn after_an_external_sale_recovers_the_offered_lots_80000_either_way_a_fee_of_30000_sats_records_and_the_lot_stays_settlement_pending()
 {
    let recipient = RECIPIENT.parse().unwrap();
    let entries = [Sending::Now { recipient }, Sending::Later].map(|send| {
        let mut desk = the_settlement_pending_lot(send);
        desk.enters(30_000);
        let lot = desk.lot();
        (
            lot.acquisition_fee(),
            lot.net_sats().get(),
            lot.recovered_fiat().get(),
            lot.state(),
        )
    });
    let entered = (
        Some(30_000.into()),
        1_066_666,
        80_000,
        LotState::SettlementPending,
    );
    assert_eq!(entries, [entered; 2]);
}

#[test]
fn a_closing_lots_screen_has_the_acquisition_fee_row() {
    let mut desk = Desk::at("both_sales_open");
    assert_eq!(desk.open_the_lots_screen(), CLOSING_SCREEN);
}

#[test]
fn acquisition_fee_on_the_lots_screen_prompts_for_the_sats() {
    let mut desk = Desk::at("both_sales_open");
    desk.open_the_lots_screen();
    assert_eq!(desk.send("6").as_deref(), Some(PROMPT));
}

#[test]
fn when_30000_sats_is_entered_while_p2_is_on_the_lots_screen_6_shows_it_without_its_acquisition_fee_row()
 {
    let mut desk = Desk::at("both_sales_open");
    desk.open_the_lots_screen();
    desk.enters(30_000);
    assert_eq!(desk.send("6"), Some(without_its_row(CLOSING_SCREEN)));
}

#[test]
fn at_the_prompt_30000_shows_the_confirm_and_records_no_fee() {
    let mut desk = at_the_prompt();
    let reply = desk.send("30000");
    assert_eq!((reply.as_deref(), desk.fee()), (Some(CONFIRM), None));
}

#[test]
fn at_the_prompt_30000_with_a_comma_shows_the_same_confirm() {
    let mut desk = at_the_prompt();
    assert_eq!(desk.send("30,000").as_deref(), Some(CONFIRM));
}

#[test]
fn on_the_confirm_1_records_an_acquisition_fee_of_30000_sats() {
    let mut desk = on_the_confirm("30000");
    desk.send("1");
    assert_eq!(desk.fee(), Some(30_000.into()));
}

#[test]
fn on_the_confirm_1_replies_recorded_above_the_lots_screen_without_its_acquisition_fee_row() {
    let mut desk = on_the_confirm("30000");
    assert_eq!(
        desk.send("1"),
        Some(recorded(&without_its_row(CLOSING_SCREEN)))
    );
}

#[test]
fn once_the_fee_is_recorded_6_repeats_the_lots_screen_without_its_acquisition_fee_row() {
    let mut desk = on_the_confirm("30000");
    desk.send("1");
    assert_eq!(desk.send("6"), Some(without_its_row(CLOSING_SCREEN)));
}

#[test]
fn zero_on_the_confirm_shows_the_prompt_and_records_no_fee() {
    let mut desk = on_the_confirm("30000");
    let reply = desk.send("0");
    assert_eq!((reply.as_deref(), desk.fee()), (Some(PROMPT), None));
}

#[test]
fn zero_at_the_prompt_shows_the_lots_screen_with_its_acquisition_fee_row_and_records_no_fee() {
    let mut desk = at_the_prompt();
    let reply = desk.send("0");
    assert_eq!((reply.as_deref(), desk.fee()), (Some(CLOSING_SCREEN), None));
}

#[test]
fn a_second_6_sent_on_the_lots_screen_shows_the_confirm_for_6_sats_and_records_no_fee() {
    let mut desk = at_the_prompt();
    let reply = desk.send("6");
    assert_eq!((reply.as_deref(), desk.fee()), (Some(CONFIRM_6_SATS), None));
}

#[test]
fn on_the_confirm_for_6_sats_30000_and_9_each_repeat_it_and_record_no_fee() {
    let mut desk = on_the_confirm("6");
    let replies = ["30000", "9"].map(|text| desk.send(text));
    assert_eq!(
        (replies.each_ref().map(Option::as_deref), desk.fee()),
        ([Some(CONFIRM_6_SATS); 2], None)
    );
}

#[test]
fn the_prompt_repeats_on_a_sign_a_period_text_and_00_with_that_was_not_accepted_above_it_and_records_no_fee()
 {
    let mut desk = at_the_prompt();
    let replies = ["-1", "+5", "abc", "1.5", "00"].map(|text| desk.send(text));
    let prompt = not_accepted(PROMPT);
    assert_eq!(
        (replies.each_ref().map(Option::as_deref), desk.fee()),
        ([Some(&*prompt); 5], None)
    );
}

#[test]
fn when_30000_sats_is_entered_while_p2_is_on_the_confirm_for_140000_sats_1_is_not_accepted_and_the_fee_stays_30000_sats()
 {
    let mut desk = on_the_confirm("140000");
    desk.enters(30_000);
    let reply = desk.send("1");
    assert_eq!(
        (reply, desk.fee()),
        (
            Some(not_accepted(&without_its_row(CLOSING_SCREEN))),
            Some(30_000.into())
        )
    );
}

#[test]
fn a_settlement_pending_lots_screen_has_the_acquisition_fee_row() {
    let mut desk = the_settlement_pending_lot(Sending::Later);
    let screen = desk.open_the_lots_screen();
    assert_eq!(
        (screen.lines().next(), screen.contains(ROW)),
        (Some("Lot 1: settlement pending"), true)
    );
}

#[test]
fn on_a_settlement_pending_lot_1_on_the_confirm_for_30000_records_30000_sats_with_that_reply() {
    let mut desk = the_settlement_pending_lot(Sending::Later);
    let screen = desk.open_the_lots_screen();
    desk.send("6");
    desk.send("30000");
    let reply = desk.send("1");
    assert_eq!(
        (reply, desk.fee()),
        (
            Some(recorded(&without_its_row(&screen))),
            Some(30_000.into())
        )
    );
}

#[test]
fn an_offered_lots_screen_has_no_acquisition_fee_row() {
    let mut desk = the_offered_lot();
    let screen = desk.open_the_lots_screen();
    assert_eq!(
        (screen.lines().next(), screen.contains(ROW)),
        (Some("Lot 1: offered"), false)
    );
}

#[test]
fn on_an_offered_lots_screen_6_repeats_it() {
    let mut desk = the_offered_lot();
    let screen = desk.open_the_lots_screen();
    assert_eq!(desk.send("6"), Some(screen));
}

#[test]
fn when_a_sale_is_recorded_while_p2_is_on_the_offered_lots_screen_6_shows_it_as_it_is_now_with_its_acquisition_fee_row()
 {
    let mut desk = the_offered_lot();
    desk.open_the_lots_screen();
    desk.sells_externally(Sending::Later);
    let screen = desk.send("6").unwrap();
    assert_eq!(
        (screen.lines().next(), screen.contains(ROW)),
        (Some("Lot 1: settlement pending"), true)
    );
}

#[test]
fn once_6_shows_the_lots_screen_as_it_is_now_with_its_acquisition_fee_row_6_prompts() {
    let mut desk = the_offered_lot();
    desk.open_the_lots_screen();
    desk.sells_externally(Sending::Later);
    desk.send("6");
    assert_eq!(desk.send("6").as_deref(), Some(PROMPT));
}
