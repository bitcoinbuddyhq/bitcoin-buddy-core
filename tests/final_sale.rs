mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotId, LotState, Offering, Recorded, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::pricing::NoSale;
use bitcoin_buddy::domain::{Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::answer_sends;
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const RECIPIENT_PROMPT: &str = "Enter the recipient's bitcoin address.\n0. Go back";

const NO_MAXIMUM_AVAILABLE: &str = "\
There is no maximum available.
2. Change amount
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
        fiat_account: "p2-lot@fixture".to_owned(),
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

fn send_now(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        note: None,
    }
}

fn send_later(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        send: Sending::Later,
        ..send_now(sats, fiat)
    }
}

fn each_way(sats: u64, fiat: u64) -> [ExternalSale; 2] {
    [send_now(sats, fiat), send_later(sats, fiat)]
}

fn at_8000000() -> FixedSpot {
    FixedSpot::new(Some(per_bitcoin(8_000_000)))
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn purchase_cost_left_428(bb: &mut Bb) {
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let sale = send_later(795_720, 79_572);
    bb.record_external_sale(LotId(1), sale).unwrap().unwrap();
}

fn record(sale: ExternalSale) -> (bool, Lot) {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    purchase_cost_left_428(&mut bb);
    let recorded = bb.record_external_sale(LotId(1), sale).unwrap().is_some();
    (recorded, bb.lots().unwrap().swap_remove(0).1)
}

fn prices(lot: &Lot) -> Vec<Option<u64>> {
    let price = |sale: &ExternalSale| sale.price().and_then(FiatPerBitcoin::whole_per_bitcoin);
    let sales = lot.external_sales();
    sales.map(|(_, sale)| price(sale).map(Fiat::get)).collect()
}

fn external_sales(bb: &Bb) -> Vec<ExternalSale> {
    let lots = bb.lots().unwrap();
    let sales = lots.iter().flat_map(|(_, lot)| lot.external_sales());
    sales.map(|(_, sale)| sale.clone()).collect()
}

fn figures(bb: &Bb) -> (u64, u64, LotState) {
    let (_, lot) = &bb.lots().unwrap()[0];
    (
        lot.recovered_fiat().get(),
        lot.reserved_fiat().get(),
        lot.state(),
    )
}

fn p2_sends(bb: &mut Bb, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &NoSpot).unwrap();
    answer_sends(bb).pop()
}

fn wren_sends(bb: &mut Bb, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::Other(WREN.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &at_8000000()).unwrap();
    answer_sends(bb).pop()
}

fn wren_at_purchase_cost_left_428(folder: &Folder) -> Bb {
    let mut bb = open(folder);
    purchase_cost_left_428(&mut bb);
    add_onboarded(&mut bb, wren());
    bb
}

fn wren_names(bb: &mut Bb, fiat: u64) -> Option<SaleOutcome> {
    let destination = Some(DESTINATION.parse().unwrap());
    let request = Request::Fiat(fiat.into());
    let wren = WREN.parse().unwrap();
    bb.open_sale(&wren, request, destination, Time(0), &at_8000000())
        .unwrap()
}

fn wren_on_other_amount(folder: &Folder) -> Bb {
    let mut bb = wren_at_purchase_cost_left_428(folder);
    for text in ["trade", "1", "5"] {
        wren_sends(&mut bb, text);
    }
    bb
}

fn no_maximum_available() -> SaleOutcome {
    SaleOutcome::NoSale(NoSale::NoMaximumAvailable)
}

#[test]
fn send_later_of_4280_sats_for_the_428_purchase_cost_left_records_the_final_sale_at_price_10000000_recovering_80000_and_the_lot_is_settlement_pending()
 {
    let (recorded, lot) = record(send_later(4_280, 428));
    assert_eq!(
        (
            recorded,
            prices(&lot),
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get(),
            lot.state()
        ),
        (
            true,
            vec![Some(10_000_000); 2],
            80_000,
            0,
            LotState::SettlementPending
        )
    );
}

#[test]
fn send_now_of_4280_sats_for_the_428_purchase_cost_left_to_that_recipient_records_the_final_sale_at_price_10000000_recovering_80000_and_the_lot_is_settlement_pending()
 {
    let (recorded, lot) = record(send_now(4_280, 428));
    assert_eq!(
        (
            recorded,
            prices(&lot),
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get(),
            lot.state()
        ),
        (
            true,
            vec![Some(10_000_000); 2],
            80_000,
            0,
            LotState::SettlementPending
        )
    );
}

#[test]
fn neither_send_now_nor_send_later_records_4280_sats_for_429_fiat_above_the_428_purchase_cost_left_and_the_lot_stays_open()
 {
    let recordings = each_way(4_280, 429).map(|sale| {
        let (recorded, lot) = record(sale);
        let fiat = (lot.recovered_fiat().get(), lot.reserved_fiat().get());
        (recorded, fiat, lot.state())
    });
    let refused = (false, (79_572, 0), LotState::Open);
    assert_eq!(recordings, [refused, refused]);
}

#[test]
fn send_now_of_the_final_sale_with_no_recipient_does_not_record_because_the_recipient_prompt_repeats_on_hello()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    purchase_cost_left_428(&mut bb);
    for text in ["menu", "3", "2", "1", "4280", "428", "2", "1"] {
        p2_sends(&mut bb, text);
    }
    let reply = p2_sends(&mut bb, "hello");
    assert_eq!(
        (reply, external_sales(&bb)),
        (
            Some(format!("That was not accepted.\n{RECIPIENT_PROMPT}")),
            vec![send_later(795_720, 79_572)]
        )
    );
}

#[test]
fn send_later_of_4000_sats_for_400_fiat_below_the_428_purchase_cost_left_records_at_price_10000000_recovering_79972_and_the_lot_stays_open()
 {
    let (recorded, lot) = record(send_later(4_000, 400));
    assert_eq!(
        (
            recorded,
            prices(&lot),
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get(),
            lot.state()
        ),
        (true, vec![Some(10_000_000); 2], 79_972, 0, LotState::Open)
    );
}

#[test]
fn at_purchase_cost_left_428_naming_428_opens_no_sale_and_reports_no_maximum_available() {
    let folder = Folder::fresh();
    let mut bb = wren_at_purchase_cost_left_428(&folder);
    let outcome = wren_names(&mut bb, 428);
    assert_eq!(
        (outcome, figures(&bb)),
        (Some(no_maximum_available()), (79_572, 0, LotState::Open))
    );
}

#[test]
fn at_purchase_cost_left_428_naming_400_opens_no_sale_and_reports_no_maximum_available() {
    let folder = Folder::fresh();
    let mut bb = wren_at_purchase_cost_left_428(&folder);
    let outcome = wren_names(&mut bb, 400);
    assert_eq!(
        (outcome, figures(&bb)),
        (Some(no_maximum_available()), (79_572, 0, LotState::Open))
    );
}

#[test]
fn at_purchase_cost_left_428_naming_1000_opens_no_sale_and_reports_no_maximum_available_not_capping_the_named_amount()
 {
    let folder = Folder::fresh();
    let mut bb = wren_at_purchase_cost_left_428(&folder);
    let outcome = wren_names(&mut bb, 1_000);
    assert_eq!(
        (outcome, figures(&bb)),
        (Some(no_maximum_available()), (79_572, 0, LotState::Open))
    );
}

#[test]
fn at_purchase_cost_left_428_other_amount_1000_says_there_is_no_maximum_available_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut bb = wren_on_other_amount(&folder);
    let reply = wren_sends(&mut bb, "1000");
    assert_eq!(
        (reply.as_deref(), figures(&bb)),
        (Some(NO_MAXIMUM_AVAILABLE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn at_purchase_cost_left_428_other_amount_428_says_there_is_no_maximum_available_and_opens_no_sale()
{
    let folder = Folder::fresh();
    let mut bb = wren_on_other_amount(&folder);
    let reply = wren_sends(&mut bb, "428");
    assert_eq!(
        (reply.as_deref(), figures(&bb)),
        (Some(NO_MAXIMUM_AVAILABLE), (79_572, 0, LotState::Open))
    );
}

#[test]
fn at_purchase_cost_left_428_other_amount_400_says_there_is_no_maximum_available_and_opens_no_sale()
{
    let folder = Folder::fresh();
    let mut bb = wren_on_other_amount(&folder);
    let reply = wren_sends(&mut bb, "400");
    assert_eq!(
        (reply.as_deref(), figures(&bb)),
        (Some(NO_MAXIMUM_AVAILABLE), (79_572, 0, LotState::Open))
    );
}
