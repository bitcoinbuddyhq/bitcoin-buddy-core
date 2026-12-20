mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::sqlite::{Database, Error};
use bitcoin_buddy::application::{AcceptanceOutcome, Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotEvent, LotId, LotState, NoAcceptance, Offering, OpenedBy,
    Recorded, SaleCustody, SaleOpened, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::pricing::NoSale;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{File, NewIntroduction, NewP1, P1Id, SendFile};
use onboarded::add_onboarded;
use rusqlite::Connection;
use sends::{answer_sends, answer_sends_until};
use support::Folder;

const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const UPI1: FiatAccountId = FiatAccountId(0);
const UPI2: FiatAccountId = FiatAccountId(1);
const NO_PAYMENT_SLOT_OF_THE_LOT: FiatAccountId = FiatAccountId(2);

const OFFER_TO_WREN: &str = "\
Base price: Rs. 80,00,000 per bitcoin
1. Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
2. Rs. 33,520 — 403,855 sats at Rs. 83,00,000 per bitcoin
0. Back";

const OFFER_TO_CID: &str = "\
Base price: Rs. 80,00,000 per bitcoin
1. Rs. 46,480 — 554,653 sats at Rs. 83,80,000 per bitcoin
2. Rs. 33,520 — 400,000 sats at Rs. 83,80,000 per bitcoin
0. Back";

const OFFER_TO_WREN_AT_TWO_PREMIUMS: &str = "\
Base price: Rs. 80,00,000 per bitcoin
1. Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
2. Rs. 23,520 — 282,692 sats at Rs. 83,20,000 per bitcoin
3. Rs. 10,000 — 120,192 sats at Rs. 83,20,000 per bitcoin
0. Back";

fn wren() -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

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
        default_trade_amount: 33_520.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn rate_png() -> File {
    File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn payment_slots(fiat: &[u64]) -> FiatAccounts {
    let slots = (1..).zip(fiat).map(|(nth, fiat)| PaymentSlot {
        name: format!("p2-upi{nth}@fixture"),
        fiat: (*fiat).into(),
    });
    FiatAccounts::PaymentSlots(OneOrMore::new(slots.collect()).unwrap())
}

fn lot_with(payment_slots_of: &[u64]) -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: payment_slots(payment_slots_of),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn the_slot_lot() -> Recorded {
    lot_with(&[46_480, 33_520])
}

fn offered(lot: Recorded) -> Recorded {
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png()).unwrap()),
        ..lot
    }
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn with_p1s(folder: &Folder, recorded: Recorded) -> Bb {
    let mut bb = open(folder);
    for p1 in [wren(), cid()] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    bb.record_lot(recorded, Time(0)).unwrap().unwrap();
    bb
}

fn with_offers_sent(folder: &Folder, recorded: Recorded) -> Bb {
    let mut bb = open(folder);
    for p1 in [wren(), cid()] {
        add_onboarded(&mut bb, p1);
    }
    bb.record_lot(recorded, Time(0)).unwrap().unwrap();
    answer_sends_until(&mut bb, None, Time(30_000));
    bb
}

fn names(bb: &mut Bb, p1: &str, fiat: u64) -> SaleOutcome {
    names_at_spot(bb, 8_000_000, p1, fiat)
}

fn names_at_spot(bb: &mut Bb, spot: u64, p1: &str, fiat: u64) -> SaleOutcome {
    let oracle = FixedSpot::new(Some(per_bitcoin(spot)));
    let destination = (p1 != CID).then(|| ADDRESS.parse().unwrap());
    let request = Request::Fiat(fiat.into());
    bb.open_sale(&p1.parse().unwrap(), request, destination, Time(0), &oracle)
        .unwrap()
        .unwrap()
}

fn opens(bb: &mut Bb, p1: &str, fiat: u64) -> SaleRef {
    match names(bb, p1, fiat) {
        SaleOutcome::Opened { sale, .. } => sale,
        outcome => panic!("no sale of {fiat} opened: {outcome:?}"),
    }
}

fn accepts(bb: &mut Bb, p1: &str, payment_slot: Option<FiatAccountId>) -> AcceptanceOutcome {
    let destination = (p1 != CID).then(|| ADDRESS.parse().unwrap());
    bb.accept_offer(&p1.parse().unwrap(), payment_slot, destination, Time(0))
        .unwrap()
        .unwrap()
}

fn sends_later_on(account: FiatAccountId, sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        fiat_account: account,
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Later,
        note: None,
    }
}

fn records_an_external_sale(bb: &mut Bb, account: FiatAccountId, sats: u64, fiat: u64) -> bool {
    let sale = sends_later_on(account, sats, fiat);
    bb.record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .is_some()
}

fn oversized_request(maximum_available: u64) -> SaleOutcome {
    SaleOutcome::NoSale(NoSale::OversizedRequest {
        maximum_available: maximum_available.into(),
    })
}

fn no_free_payment_slot(free: &[u64]) -> SaleOutcome {
    SaleOutcome::NoSale(NoSale::NoFreePaymentSlot {
        free: free.iter().map(|fiat| (*fiat).into()).collect(),
    })
}

fn the_lot(bb: &Bb) -> Lot {
    let mut lots = bb.lots().unwrap();
    lots.pop().expect("a lot is recorded").1
}

fn open_sales(bb: &Bb) -> Vec<(String, u64, u128, u64)> {
    let lot = the_lot(bb);
    let accounts = &lot.recorded().fiat_accounts;
    let sales = lot.open_sales().map(|(_, sale)| {
        let account = accounts.get(sale.fiat_account).unwrap();
        let (fiat, sats) = (sale.fiat.get(), sale.sats.get());
        let price = sale.price.nearest_per_bitcoin().get();
        (account.name.to_owned(), fiat, sats, price)
    });
    sales.collect()
}

fn on(account: &str, fiat: u64, sats: u128, price: u64) -> (String, u64, u128, u64) {
    (account.to_owned(), fiat, sats, price)
}

fn fiat_accounts_of_open_sales(bb: &Bb) -> Vec<String> {
    let sales = open_sales(bb).into_iter();
    sales.map(|(account, ..)| account).collect()
}

fn recovered_reserved_and_state(bb: &Bb) -> (u64, u64, LotState) {
    let lot = the_lot(bb);
    let (recovered, reserved) = (lot.recovered_fiat(), lot.reserved_fiat());
    (recovered.get(), reserved.get(), lot.state())
}

fn saleable_sats(bb: &Bb) -> u128 {
    the_lot(bb).saleable_sats().get()
}

fn records(payment_slots_of: &[u64]) -> Option<(FiatAccounts, LotState)> {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    let recorded = bb.record_lot(lot_with(payment_slots_of), Time(0)).unwrap();
    let lots = bb.lots().unwrap();
    assert_eq!(recorded.is_some(), !lots.is_empty());
    let (_, lot) = lots.into_iter().next()?;
    Some((lot.recorded().fiat_accounts.clone(), lot.state()))
}

#[test]
fn payment_slots_of_46480_and_33520_record_an_open_slot_lot_with_those_payment_slots() {
    assert_eq!(
        records(&[46_480, 33_520]),
        Some((payment_slots(&[46_480, 33_520]), LotState::Open))
    );
}

#[test]
fn payment_slots_below_the_purchase_cost_do_not_record_a_lot() {
    assert_eq!(records(&[46_480, 33_519]), None);
}

#[test]
fn a_payment_slot_above_the_maximum_buy_does_not_record_a_lot() {
    assert_eq!(records(&[29_999, 50_001]), None);
}

#[test]
fn payment_slots_of_999_and_79001_do_not_record_a_lot() {
    assert_eq!(records(&[999, 79_001]), None);
}

#[test]
fn a_payment_slot_below_the_default_minimum_buy_does_not_record_a_lot() {
    assert_eq!(records(&[50_000, 29_001, 999]), None);
}

#[test]
fn the_p1_s_2500_opens_no_sale_and_bb_reports_the_free_payment_slots() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    let outcome = names(&mut bb, WREN, 2_500);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (
            no_free_payment_slot(&[46_480, 33_520]),
            (0, 0, LotState::Open)
        )
    );
}

#[test]
fn the_p1_s_sale_of_46480_opens_on_the_payment_slot_of_that_fiat() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    opens(&mut bb, WREN, 46_480);
    assert_eq!(
        open_sales(&bb),
        [on("p2-upi1@fixture", 46_480, 560_000, 8_300_000)]
    );
}

#[test]
fn the_p1c_s_46480_on_the_taken_payment_slot_opens_no_sale_and_the_maximum_available_is_33520() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    opens(&mut bb, WREN, 46_480);
    let outcome = names(&mut bb, CID, 46_480);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (oversized_request(33_520), (0, 46_480, LotState::Open))
    );
}

#[test]
fn the_p1c_s_sale_of_33520_then_opens_on_upi2_and_the_lot_is_closing() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    opens(&mut bb, WREN, 46_480);
    opens(&mut bb, CID, 33_520);
    assert_eq!(
        (open_sales(&bb), recovered_reserved_and_state(&bb)),
        (
            vec![
                on("p2-upi1@fixture", 46_480, 560_000, 8_300_000),
                on("p2-upi2@fixture", 33_520, 400_000, 8_380_000),
            ],
            (0, 80_000, LotState::Closing)
        )
    );
}

#[test]
fn the_p1_s_999_opens_no_sale_and_bb_reports_the_default_minimum_buy_of_1000() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    assert_eq!(
        names(&mut bb, WREN, 999),
        SaleOutcome::NoSale(NoSale::BelowDefaultMinimumBuy(1_000.into()))
    );
}

#[test]
fn two_free_payment_slots_of_40000_are_reported_once() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(&[40_000, 40_000]));
    assert_eq!(names(&mut bb, WREN, 2_500), no_free_payment_slot(&[40_000]));
}

#[test]
fn the_free_payment_slots_of_two_open_lots_are_reported_older_lot_first_and_each_fiat_once() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    let newer = lot_with(&[40_000, 33_520, 6_480]);
    bb.record_lot(newer, Time(0)).unwrap().unwrap();
    assert_eq!(
        names(&mut bb, WREN, 2_500),
        no_free_payment_slot(&[46_480, 33_520, 40_000, 6_480])
    );
}

#[test]
fn of_two_free_payment_slots_of_40000_a_sale_takes_the_one_p2_entered_first() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(&[40_000, 40_000]));
    opens(&mut bb, WREN, 40_000);
    assert_eq!(fiat_accounts_of_open_sales(&bb), ["p2-upi1@fixture"]);
}

#[test]
fn a_free_payment_slot_whose_price_is_below_the_base_price_is_not_reported() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(&[46_000, 24_000, 10_000]));
    assert_eq!(
        names_at_spot(&mut bb, 7_700_000, WREN, 2_500),
        no_free_payment_slot(&[24_000, 10_000])
    );
}

#[test]
fn a_free_payment_slot_whose_price_is_below_the_base_price_is_not_the_maximum_available() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(&[46_000, 24_000, 10_000]));
    assert_eq!(
        names_at_spot(&mut bb, 7_700_000, WREN, 46_000),
        oversized_request(24_000)
    );
}

#[test]
fn with_every_free_payment_slot_s_price_below_the_base_price_there_is_no_maximum_available() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    assert_eq!(
        names_at_spot(&mut bb, 7_600_000, WREN, 2_500),
        SaleOutcome::NoSale(NoSale::NoMaximumAvailable)
    );
}

#[test]
fn naming_a_payment_slot_s_fiat_whose_price_is_below_the_base_price_says_so_when_no_amount_fits() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    assert_eq!(
        names_at_spot(&mut bb, 7_600_000, WREN, 46_480),
        SaleOutcome::NoSale(NoSale::BelowBasePrice)
    );
}

#[test]
fn a_cancellation_frees_the_payment_slot_for_the_p1c_s_sale_of_46480() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    let sale = opens(&mut bb, WREN, 46_480);
    bb.cancel_sale(sale, Time(0)).unwrap();
    opens(&mut bb, CID, 46_480);
    assert_eq!(
        open_sales(&bb),
        [on("p2-upi1@fixture", 46_480, 554_653, 8_380_000)]
    );
}

#[test]
fn the_offered_slot_lot_sends_each_p1_an_offer_of_each_payment_slot_15_seconds_apart() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(offered(the_slot_lot()), Time(0)).unwrap();
    let sends = answer_sends_until(&mut bb, None, Time(30_000));
    let offer = |at, to: &str, body: &str| {
        let screenshot = Some(SendFile::Held(rate_png()));
        (Time(at), to.to_owned(), body.to_owned(), screenshot)
    };
    assert_eq!(
        (sends, recovered_reserved_and_state(&bb)),
        (
            vec![
                offer(0, WREN, OFFER_TO_WREN),
                offer(15_000, CID, OFFER_TO_CID)
            ],
            (0, 0, LotState::Offered)
        )
    );
}

#[test]
fn an_offer_prices_each_payment_slot_at_the_premium_of_its_own_fiat() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    let lot = offered(lot_with(&[46_480, 23_520, 10_000]));
    bb.record_lot(lot, Time(0)).unwrap().unwrap();
    assert_eq!(answer_sends(&mut bb), [OFFER_TO_WREN_AT_TWO_PREMIUMS]);
}

#[test]
fn the_p1_s_acceptance_of_the_46480_payment_slot_opens_the_sale_on_upi1() {
    let folder = Folder::fresh();
    let mut bb = with_offers_sent(&folder, offered(the_slot_lot()));
    accepts(&mut bb, WREN, Some(UPI1));
    assert_eq!(
        open_sales(&bb),
        [on("p2-upi1@fixture", 46_480, 560_000, 8_300_000)]
    );
}

#[test]
fn the_p1c_s_acceptance_of_the_taken_payment_slot_opens_no_sale() {
    let folder = Folder::fresh();
    let mut bb = with_offers_sent(&folder, offered(the_slot_lot()));
    accepts(&mut bb, WREN, Some(UPI1));
    let outcome = accepts(&mut bb, CID, Some(UPI1));
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (
            AcceptanceOutcome::NoSale(NoAcceptance::PaymentSlotTaken),
            (0, 46_480, LotState::Offered)
        )
    );
}

#[test]
fn after_that_the_offer_stays_and_the_p1c_s_acceptance_of_33520_opens_on_upi2_and_the_lot_is_closing()
 {
    let folder = Folder::fresh();
    let mut bb = with_offers_sent(&folder, offered(the_slot_lot()));
    accepts(&mut bb, WREN, Some(UPI1));
    accepts(&mut bb, CID, Some(UPI1));
    accepts(&mut bb, CID, Some(UPI2));
    assert_eq!(
        (open_sales(&bb), recovered_reserved_and_state(&bb)),
        (
            vec![
                on("p2-upi1@fixture", 46_480, 560_000, 8_300_000),
                on("p2-upi2@fixture", 33_520, 400_000, 8_380_000),
            ],
            (0, 80_000, LotState::Closing)
        )
    );
}

#[test]
fn an_acceptance_takes_the_payment_slot_it_names_when_another_has_the_same_fiat() {
    let folder = Folder::fresh();
    let mut bb = with_offers_sent(&folder, offered(lot_with(&[40_000, 40_000])));
    accepts(&mut bb, WREN, Some(UPI2));
    assert_eq!(fiat_accounts_of_open_sales(&bb), ["p2-upi2@fixture"]);
}

#[test]
fn an_acceptance_that_names_no_payment_slot_of_the_offer_opens_no_sale() {
    for payment_slot in [None, Some(NO_PAYMENT_SLOT_OF_THE_LOT)] {
        let folder = Folder::fresh();
        let mut bb = with_offers_sent(&folder, offered(the_slot_lot()));
        let outcome = accepts(&mut bb, WREN, payment_slot);
        assert_eq!(
            (outcome, open_sales(&bb)),
            (AcceptanceOutcome::NoOffer, vec![]),
            "{payment_slot:?}"
        );
    }
}

#[test]
fn an_acceptance_that_names_a_payment_slot_on_a_split_lot_s_offer_opens_no_sale() {
    let folder = Folder::fresh();
    let split_lot = Recorded {
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        ..offered(the_slot_lot())
    };
    let mut bb = with_offers_sent(&folder, split_lot);
    let outcome = accepts(&mut bb, WREN, Some(UPI1));
    assert_eq!(
        (outcome, open_sales(&bb)),
        (AcceptanceOutcome::NoOffer, vec![])
    );
}

#[test]
fn an_external_sale_of_46480_on_its_payment_slot_records() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    let records = records_an_external_sale(&mut bb, UPI1, 900_000, 46_480);
    assert_eq!(
        (
            records,
            recovered_reserved_and_state(&bb),
            saleable_sats(&bb)
        ),
        (true, (46_480, 0, LotState::Open), 166_666)
    );
}

#[test]
fn an_external_sale_below_the_payment_slot_s_fiat_that_leaves_saleable_sats_does_not_record() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    records_an_external_sale(&mut bb, UPI1, 900_000, 46_480);
    let records = records_an_external_sale(&mut bb, UPI2, 100_000, 13_000);
    assert_eq!(
        (records, recovered_reserved_and_state(&bb)),
        (false, (46_480, 0, LotState::Open))
    );
}

#[test]
fn an_external_sale_below_the_payment_slot_s_fiat_for_the_last_saleable_sats_closes_the_lot_at_a_loss()
 {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    records_an_external_sale(&mut bb, UPI1, 900_000, 46_480);
    let records = records_an_external_sale(&mut bb, UPI2, 166_666, 13_000);
    assert_eq!(
        (
            records,
            recovered_reserved_and_state(&bb),
            saleable_sats(&bb)
        ),
        (true, (59_480, 0, LotState::ClosedAtLoss), 0)
    );
}

#[test]
fn with_an_open_sale_an_external_sale_below_the_payment_slot_s_fiat_for_the_last_saleable_sats_does_not_record()
 {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    opens(&mut bb, WREN, 46_480);
    let before = saleable_sats(&bb);
    let records = records_an_external_sale(&mut bb, UPI2, 506_666, 33_000);
    assert_eq!(
        (before, records, recovered_reserved_and_state(&bb)),
        (506_666, false, (0, 46_480, LotState::Open))
    );
}

#[test]
fn an_external_sale_of_33000_on_the_33520_payment_slot_does_not_record() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    let records = records_an_external_sale(&mut bb, UPI2, 412_500, 33_000);
    assert_eq!(
        (records, recovered_reserved_and_state(&bb)),
        (false, (0, 0, LotState::Open))
    );
}

#[test]
fn an_external_sale_of_33520_takes_its_payment_slot_and_the_p1c_s_33520_opens_no_sale() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    let records = records_an_external_sale(&mut bb, UPI2, 419_000, 33_520);
    let outcome = names(&mut bb, CID, 33_520);
    assert_eq!(
        (records, outcome, recovered_reserved_and_state(&bb)),
        (
            true,
            no_free_payment_slot(&[46_480]),
            (33_520, 0, LotState::Open)
        )
    );
}

#[test]
fn after_an_external_sale_of_33520_the_p1_s_sale_of_46480_opens_on_upi1_and_the_lot_is_closing() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, the_slot_lot());
    records_an_external_sale(&mut bb, UPI2, 419_000, 33_520);
    opens(&mut bb, WREN, 46_480);
    assert_eq!(
        (
            fiat_accounts_of_open_sales(&bb),
            recovered_reserved_and_state(&bb)
        ),
        (
            vec!["p2-upi1@fixture".to_owned()],
            (33_520, 46_480, LotState::Closing)
        )
    );
}

fn the_lot_ledger_takes_an_acceptance_of_46480_on(account: FiatAccountId) -> bool {
    let folder = Folder::fresh();
    let mut db = Database::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    let before = [
        LotEvent::Recorded(offered(the_slot_lot())),
        LotEvent::ExternalSale(sends_later_on(UPI2, 419_000, 33_520)),
    ];
    for event in before {
        db.append(LotId(1), Time(0), event).unwrap();
    }
    let acceptance = LotEvent::SaleOpened(SaleOpened {
        opened_by: OpenedBy::OfferAcceptance,
        p1: P1Id(1),
        custody: SaleCustody::Custody,
        fiat_account: account,
        fiat: 46_480.into(),
        sats: 560_000.into(),
        price: per_bitcoin(8_300_000),
    });
    match db.append(LotId(1), Time(0), acceptance) {
        Ok(_) => true,
        Err(Error::Refused) => false,
        Err(err) => panic!("{err}"),
    }
}

#[test]
fn the_lot_ledger_refuses_an_acceptance_on_a_taken_payment_slot() {
    assert!(!the_lot_ledger_takes_an_acceptance_of_46480_on(UPI2));
}

#[test]
fn the_lot_ledger_takes_an_acceptance_on_the_free_payment_slot_of_its_fiat() {
    assert!(the_lot_ledger_takes_an_acceptance_of_46480_on(UPI1));
}

#[test]
fn a_lot_whose_stored_fiat_accounts_mix_a_payment_slot_with_another_kind_is_unreadable() {
    for other in ["", r#","cap":33520"#] {
        let folder = Folder::fresh();
        let bb = open(&folder);
        let file = Connection::open(folder.path().join("bitcoin-buddy.db")).unwrap();
        let fields = format!(
            r#"{{"net_sats":1066666,"purchase_cost":80000,"acquisition_price":[7500000,100000000],"base_price":[8000000,100000000],"fiat_accounts":[{{"name":"p2-upi1@fixture","slot":46480}},{{"name":"p2-upi2@fixture"{other}}}],"offered":false}}"#
        );
        file.execute(
            "INSERT INTO lot_event (place, lot, at, kind, fields) VALUES (1, 1, 0, 'lot recorded', ?1)",
            [fields],
        )
        .unwrap();
        let lots = bb.lots();
        assert!(matches!(lots, Err(Error::Unreadable { .. })), "{lots:?}");
    }
}
