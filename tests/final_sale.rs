mod batches;
mod onboarded;
mod sends;
mod support;

use batches::{batch, batches};
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, CustodyReservePayout, ExternalSale, Lot, LotId, LotState, Offering, Recorded,
    Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::pricing::NoSale;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const RESERVE_ADDRESS: &str = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
const MINUTE: i64 = 60 * 1000;
const A_WEEK_LATER: Time = Time(168 * 60 * MINUTE);

const NO_SALE: SaleOutcome = SaleOutcome::NoSale(NoSale::NoMaximumAvailable);

const OTHER_AMOUNT: &str = "\
Enter the amount, like 10,000.
0. Go back";

const NO_MAXIMUM_AVAILABLE: &str = "\
There is no maximum available.
2. Change amount
0. Go back";

const SATS_NOT_AVAILABLE: &str = "\
Sats are not available for sale now.
0. Go back";

const RECIPIENT_PROMPT_NOT_ACCEPTED: &str = "\
That was not accepted.
Enter the recipient's bitcoin address.
0. Go back";

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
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

fn send_later(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Later,
        note: None,
    }
}

fn send_now(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        ..send_later(sats, fiat)
    }
}

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

fn worked_lot_with_428_left_to_recover(folder: &Folder) -> Bb {
    let mut bb = open(folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    bb.record_external_sale(LotId(1), send_later(795_720, 79_572), Time(0))
        .unwrap()
        .unwrap();
    bb
}

fn lot_1(bb: &Bb) -> Lot {
    bb.lots().unwrap().swap_remove(0).1
}

fn recovered_reserved_state(bb: &Bb) -> (u64, u64, LotState) {
    let lot = lot_1(bb);
    let (recovered, reserved) = (lot.recovered_fiat(), lot.reserved_fiat());
    (recovered.get(), reserved.get(), lot.state())
}

fn last_price_per_bitcoin(bb: &Bb) -> Option<u64> {
    let lot = lot_1(bb);
    let (_, sale) = lot.external_sales().last()?;
    sale.price()?.whole_per_bitcoin().map(Fiat::get)
}

fn record_with_428_left(folder: &Folder, sale: ExternalSale) -> (bool, Bb) {
    let mut bb = worked_lot_with_428_left_to_recover(folder);
    let recorded = bb
        .record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .is_some();
    (recorded, bb)
}

fn at_8000000() -> FixedSpot {
    FixedSpot::new(Some(per_bitcoin(8_000_000)))
}

fn wren_names_with_428_left(fiat: u64) -> (Option<SaleOutcome>, (u64, u64, LotState)) {
    let folder = Folder::fresh();
    let mut bb = worked_lot_with_428_left_to_recover(&folder);
    add_onboarded(&mut bb, wren());
    let outcome = bb
        .open_sale(
            &WREN.parse().unwrap(),
            Request::Fiat(fiat.into()),
            Some(DESTINATION.parse().unwrap()),
            Time(0),
            &at_8000000(),
        )
        .unwrap();
    (outcome, recovered_reserved_state(&bb))
}

fn send(bb: &mut Bb, sender: Sender, now: Time, oracle: &FixedSpot, text: &str) -> Option<String> {
    let message = Message {
        sender,
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(now), oracle).unwrap();
    answer_sends(bb).pop()
}

fn p2_sends(bb: &mut Bb, text: &str) -> Option<String> {
    let p2 = Sender::P2(P2.parse().unwrap());
    send(bb, p2, Time(0), &at_8000000(), text)
}

fn wren_sends(bb: &mut Bb, now: Time, oracle: &FixedSpot, text: &str) -> Option<String> {
    let wren = Sender::Other(WREN.parse().unwrap());
    send(bb, wren, now, oracle, text)
}

fn onboard_wren_to_other_amount(bb: &mut Bb, oracle: &FixedSpot) {
    add_onboarded(bb, wren());
    for text in ["trade", "1", "5"] {
        wren_sends(bb, Time(0), oracle, text);
    }
}

fn other_amount_with_428_left(text: &str) -> (Option<String>, (u64, u64, LotState)) {
    let folder = Folder::fresh();
    let mut bb = worked_lot_with_428_left_to_recover(&folder);
    onboard_wren_to_other_amount(&mut bb, &at_8000000());
    let screen = wren_sends(&mut bb, Time(0), &at_8000000(), text);
    (screen, recovered_reserved_state(&bb))
}

#[test]
fn an_external_sale_of_795720_sats_for_79572_fiat_leaves_270946_saleable_sats_and_428_purchase_cost_left_on_the_open_lot()
 {
    let folder = Folder::fresh();
    let bb = worked_lot_with_428_left_to_recover(&folder);
    let lot = lot_1(&bb);
    assert_eq!(
        (
            lot.recovered_fiat().get(),
            lot.saleable_sats().get(),
            lot.purchase_cost_left().get(),
            lot.state()
        ),
        (79_572, 270_946, 428, LotState::Open)
    );
}

#[test]
fn a_final_sale_sent_later_of_4280_sats_for_428_fiat_records_at_price_10000000_and_the_lot_is_settlement_pending()
 {
    let folder = Folder::fresh();
    let (recorded, bb) = record_with_428_left(&folder, send_later(4_280, 428));
    assert_eq!(
        (
            recorded,
            last_price_per_bitcoin(&bb),
            recovered_reserved_state(&bb)
        ),
        (
            true,
            Some(10_000_000),
            (80_000, 0, LotState::SettlementPending)
        )
    );
}

#[test]
fn a_final_sale_sent_now_of_4280_sats_for_428_fiat_records_at_price_10000000_and_the_lot_is_settlement_pending()
 {
    let folder = Folder::fresh();
    let (recorded, bb) = record_with_428_left(&folder, send_now(4_280, 428));
    assert_eq!(
        (
            recorded,
            last_price_per_bitcoin(&bb),
            recovered_reserved_state(&bb)
        ),
        (
            true,
            Some(10_000_000),
            (80_000, 0, LotState::SettlementPending)
        )
    );
}

#[test]
fn the_next_payout_batch_includes_the_4280_sats_of_a_final_sale_sent_now_to_its_recipient() {
    let folder = Folder::fresh();
    let (_, mut bb) = record_with_428_left(&folder, send_now(4_280, 428));
    bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(batches(&bb), [batch(LotId(1), &[(RECIPIENT, 4_280)])]);
}

#[test]
fn the_4280_sats_of_a_final_sale_sent_later_are_in_no_payout_batch() {
    let folder = Folder::fresh();
    let (_, mut bb) = record_with_428_left(&folder, send_later(4_280, 428));
    bb.payouts_due(A_WEEK_LATER).unwrap();
    assert_eq!(batches(&bb), []);
}

fn custody_reserve_payout_after(final_sale: ExternalSale) -> Option<u128> {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    for sale in [send_now(795_720, 79_572), final_sale] {
        bb.record_external_sale(LotId(1), sale, Time(0))
            .unwrap()
            .unwrap();
    }
    let address = RESERVE_ADDRESS.parse().unwrap();
    bb.give_reserve_address(LotId(1), address, Time(0)).unwrap();
    let batch = bb.pay_now(LotId(1), Time(0)).unwrap().unwrap();
    bb.acknowledge_payout(LotId(1), batch, Some(2_000.into()), Time(0))
        .unwrap()
        .unwrap();
    let lot = lot_1(&bb);
    let returned = matches!(
        lot.custody_reserve_payout(),
        Some(CustodyReservePayout::Made { .. })
    );
    returned.then(|| lot.custody_reserve_payout_sats().get())
}

#[test]
fn the_custody_reserve_payout_is_the_4280_sats_of_a_final_sale_sent_later_and_there_is_none_when_it_is_sent_now()
 {
    let payouts = [send_later(4_280, 428), send_now(4_280, 428)].map(custody_reserve_payout_after);
    assert_eq!(payouts, [Some(4_280), None]);
}

#[test]
fn neither_send_now_nor_send_later_records_4280_sats_for_429_fiat_above_the_428_left() {
    let recordings = [send_now(4_280, 429), send_later(4_280, 429)].map(|sale| {
        let folder = Folder::fresh();
        let (recorded, bb) = record_with_428_left(&folder, sale);
        (recorded, recovered_reserved_state(&bb))
    });
    assert_eq!(recordings, [(false, (79_572, 0, LotState::Open)); 2]);
}

#[test]
fn a_final_sale_sent_now_with_no_recipient_does_not_record() {
    let folder = Folder::fresh();
    let mut bb = worked_lot_with_428_left_to_recover(&folder);
    for text in ["menu", "3", "2", "1", "4280", "428", "2", "1"] {
        p2_sends(&mut bb, text);
    }
    let replies = ["   ", "1"].map(|text| p2_sends(&mut bb, text));
    assert_eq!(
        (
            replies.each_ref().map(Option::as_deref),
            recovered_reserved_state(&bb)
        ),
        (
            [Some(RECIPIENT_PROMPT_NOT_ACCEPTED); 2],
            (79_572, 0, LotState::Open)
        )
    );
}

#[test]
fn send_later_of_4000_sats_for_400_fiat_below_the_428_left_records_at_price_10000000_and_the_lot_stays_open()
 {
    let folder = Folder::fresh();
    let (recorded, bb) = record_with_428_left(&folder, send_later(4_000, 400));
    assert_eq!(
        (
            recorded,
            last_price_per_bitcoin(&bb),
            recovered_reserved_state(&bb)
        ),
        (true, Some(10_000_000), (79_972, 0, LotState::Open))
    );
}

#[test]
fn a_p1_naming_the_428_left_opens_no_sale_and_there_is_no_maximum_available() {
    assert_eq!(
        wren_names_with_428_left(428),
        (Some(NO_SALE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn a_p1_naming_400_with_428_left_opens_no_sale_and_there_is_no_maximum_available() {
    assert_eq!(
        wren_names_with_428_left(400),
        (Some(NO_SALE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn a_p1_naming_1000_with_428_left_opens_no_sale_and_there_is_no_maximum_available() {
    assert_eq!(
        wren_names_with_428_left(1_000),
        (Some(NO_SALE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn other_amount_1000_with_428_left_says_there_is_no_maximum_available_and_opens_no_sale() {
    let (screen, figures) = other_amount_with_428_left("1000");
    assert_eq!(
        (screen.as_deref(), figures),
        (Some(NO_MAXIMUM_AVAILABLE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn other_amount_428_with_428_left_says_there_is_no_maximum_available_and_opens_no_sale() {
    let (screen, figures) = other_amount_with_428_left("428");
    assert_eq!(
        (screen.as_deref(), figures),
        (Some(NO_MAXIMUM_AVAILABLE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn other_amount_400_with_428_left_says_there_is_no_maximum_available_and_opens_no_sale() {
    let (screen, figures) = other_amount_with_428_left("400");
    assert_eq!(
        (screen.as_deref(), figures),
        (Some(NO_MAXIMUM_AVAILABLE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn other_amount_999_after_spot_moves_from_8000000_to_6000000_says_sats_are_not_available_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let oracle = at_8000000();
    onboard_wren_to_other_amount(&mut bb, &oracle);
    oracle.set(Some(per_bitcoin(6_000_000)));
    let screen = wren_sends(&mut bb, Time(5 * MINUTE), &oracle, "999");
    assert_eq!(
        (screen.as_deref(), recovered_reserved_state(&bb)),
        (Some(SATS_NOT_AVAILABLE), (0, 0, LotState::Open))
    );
}

#[test]
fn change_amount_where_there_is_no_maximum_available_prompts_for_another_amount_after_a_restart() {
    let folder = Folder::fresh();
    let mut bb = worked_lot_with_428_left_to_recover(&folder);
    onboard_wren_to_other_amount(&mut bb, &at_8000000());
    wren_sends(&mut bb, Time(0), &at_8000000(), "1000");
    drop(bb);
    let mut bb = open(&folder);
    let reply = wren_sends(&mut bb, Time(0), &at_8000000(), "2");
    assert_eq!(reply.as_deref(), Some(OTHER_AMOUNT));
}
