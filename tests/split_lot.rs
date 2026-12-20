mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::sqlite::{Database, Error};
use bitcoin_buddy::application::{AcceptanceOutcome, Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FixedSpot, FixtureDaemon};
use bitcoin_buddy::domain::fiat_account::{CappedAccount, FiatAccountId, FiatAccounts, OneOrMore};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotEvent, LotId, LotState, NoAcceptance, Offering, OpenedBy,
    Recorded, SaleCustody, SaleOpened, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::pricing::NoSale;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{File, NewIntroduction, NewP1, P1Id, SendFile};
use onboarded::add_onboarded;
use sends::{answer_sends, answer_sends_until};
use support::Folder;

const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADA: &str = "+910000000001";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const DEPOSIT_ADDRESS: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const UPI1: FiatAccountId = FiatAccountId(0);
const UPI2: FiatAccountId = FiatAccountId(1);
const NO_FIAT_ACCOUNT_OF_THE_LOT: FiatAccountId = FiatAccountId(2);

const OFFER_TO_CID: &str = "\
Rs. 33,520 — 400,000 sats at Rs. 83,80,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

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
        base_premium: "5%".parse().unwrap(),
        introduction: Some(NewIntroduction {
            referring_p1: WREN.parse().unwrap(),
            referral_share: Some("50%".parse().unwrap()),
        }),
        default_trade_amount: 33_520.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn ada() -> NewP1 {
    NewP1 {
        signal_number: ADA.parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        ..wren()
    }
}

fn rate_png() -> File {
    File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
}

fn no_caps() -> FiatAccounts {
    let names = ["p2-upi1@fixture", "p2-upi2@fixture"];
    FiatAccounts::Uncapped(OneOrMore::new(names.map(str::to_owned).into()).unwrap())
}

fn caps(on_upi1: u64, on_upi2: u64) -> FiatAccounts {
    let accounts = [("p2-upi1@fixture", on_upi1), ("p2-upi2@fixture", on_upi2)];
    let accounts = accounts.map(|(name, cap)| CappedAccount {
        name: name.to_owned(),
        cap: cap.into(),
    });
    FiatAccounts::Capped(OneOrMore::new(accounts.into()).unwrap())
}

fn lot_with(fiat_accounts: FiatAccounts) -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_accounts,
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered(lot: Recorded) -> Recorded {
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png()).unwrap()),
        ..lot
    }
}

fn offered_lot_with_caps() -> Recorded {
    offered(lot_with(caps(40_000, 40_000)))
}

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn with_p1s(folder: &Folder, recorded: Recorded) -> Bb {
    let mut bb = open(folder);
    for p1 in [wren(), cid(), ada()] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    bb.record_lot(recorded, Time(0)).unwrap().unwrap();
    bb
}

fn names(bb: &mut Bb, p1: &str, fiat: u64) -> SaleOutcome {
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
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

fn the_lot(bb: &Bb) -> Lot {
    let mut lots = bb.lots().unwrap();
    lots.pop().expect("a lot is recorded").1
}

fn open_sales(bb: &Bb) -> Vec<(String, u64, u128, u64)> {
    open_sales_on(&the_lot(bb))
}

fn open_sales_on(lot: &Lot) -> Vec<(String, u64, u128, u64)> {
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

fn cap_left(bb: &Bb) -> [Option<u64>; 2] {
    let lot = the_lot(bb);
    [UPI1, UPI2].map(|account| lot.cap_left(account).map(Fiat::get))
}

fn recovered_reserved_and_state(bb: &Bb) -> (u64, u64, LotState) {
    let lot = the_lot(bb);
    let (recovered, reserved) = (lot.recovered_fiat(), lot.reserved_fiat());
    (recovered.get(), reserved.get(), lot.state())
}

fn records(fiat_accounts: FiatAccounts) -> Option<(FiatAccounts, LotState)> {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    let recorded = bb.record_lot(lot_with(fiat_accounts), Time(0)).unwrap();
    let lots = bb.lots().unwrap();
    assert_eq!(recorded.is_some(), !lots.is_empty());
    let (_, lot) = lots.into_iter().next()?;
    Some((lot.recorded().fiat_accounts.clone(), lot.state()))
}

#[test]
fn two_fiat_accounts_with_no_caps_record_an_open_split_lot() {
    assert_eq!(records(no_caps()), Some((no_caps(), LotState::Open)));
}

#[test]
fn caps_of_40000_and_40000_record_an_open_split_lot_with_those_caps() {
    let caps = caps(40_000, 40_000);
    assert_eq!(records(caps.clone()), Some((caps, LotState::Open)));
}

#[test]
fn caps_of_40000_and_39999_do_not_record_a_lot() {
    assert_eq!(records(caps(40_000, 39_999)), None);
}

#[test]
fn caps_above_the_purchase_cost_do_not_record_a_lot() {
    assert_eq!(records(caps(40_000, 40_001)), None);
}

#[test]
fn caps_of_999_and_79001_do_not_record_a_lot() {
    assert_eq!(records(caps(999, 79_001)), None);
}

#[test]
fn refused_caps_ask_the_electrum_daemon_for_no_deposit_address() {
    let folder = Folder::fresh();
    let daemon = FixtureDaemon::new(Some(DEPOSIT_ADDRESS.parse().unwrap()));
    let mut bb = open(&folder).with_electrum_plugin(daemon.clone());
    bb.record_lot(lot_with(caps(40_000, 39_999)), Time(0))
        .unwrap();
    assert_eq!(daemon.asks(), 0);
}

#[test]
fn with_no_caps_the_p1_s_sale_of_46480_opens_on_upi1() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(no_caps()));
    opens(&mut bb, WREN, 46_480);
    assert_eq!(
        open_sales(&bb),
        [on("p2-upi1@fixture", 46_480, 560_000, 8_300_000)]
    );
}

#[test]
fn with_no_caps_the_p1c_s_sale_of_33520_then_opens_on_upi2_and_the_lot_is_closing() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(no_caps()));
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
fn with_caps_the_p1_s_46480_opens_no_sale_and_the_maximum_available_is_40000() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    let outcome = names(&mut bb, WREN, 46_480);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (oversized_request(40_000), (0, 0, LotState::Open))
    );
}

#[test]
fn with_caps_the_p1_s_sale_of_40000_opens_on_upi1() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    opens(&mut bb, WREN, 40_000);
    assert_eq!(
        open_sales(&bb),
        [on("p2-upi1@fixture", 40_000, 481_927, 8_300_000)]
    );
}

#[test]
fn with_caps_the_p1c_s_sale_of_33520_then_opens_on_upi2_and_leaves_cap_left_0_and_6480_on_the_open_lot()
 {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    opens(&mut bb, WREN, 40_000);
    opens(&mut bb, CID, 33_520);
    assert_eq!(
        (
            open_sales(&bb),
            cap_left(&bb),
            recovered_reserved_and_state(&bb)
        ),
        (
            vec![
                on("p2-upi1@fixture", 40_000, 481_927, 8_300_000),
                on("p2-upi2@fixture", 33_520, 400_000, 8_380_000),
            ],
            [Some(0), Some(6_480)],
            (0, 73_520, LotState::Open)
        )
    );
}

#[test]
fn with_cap_left_0_and_6480_another_p1_s_6481_opens_no_sale_and_the_maximum_available_is_6480() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    opens(&mut bb, WREN, 40_000);
    opens(&mut bb, CID, 33_520);
    let outcome = names(&mut bb, ADA, 6_481);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (oversized_request(6_480), (0, 73_520, LotState::Open))
    );
}

#[test]
fn a_cancellation_gives_upi1_its_cap_left_of_40000_back() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    let sale = opens(&mut bb, WREN, 40_000);
    bb.cancel_sale(sale, Time(0)).unwrap();
    assert_eq!(cap_left(&bb), [Some(40_000), Some(40_000)]);
}

#[test]
fn after_the_cancellation_the_p1_s_sale_of_40000_opens_on_upi1_again() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    let sale = opens(&mut bb, WREN, 40_000);
    bb.cancel_sale(sale, Time(0)).unwrap();
    opens(&mut bb, WREN, 40_000);
    assert_eq!(fiat_accounts_of_open_sales(&bb), ["p2-upi1@fixture"]);
}

#[test]
fn a_fiat_confirmation_recovers_40000_on_upi1_and_its_cap_left_stays_0() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    let sale = opens(&mut bb, WREN, 40_000);
    bb.confirm_fiat(sale, Time(0)).unwrap();
    assert_eq!(
        (recovered_reserved_and_state(&bb), cap_left(&bb)),
        ((40_000, 0, LotState::Open), [Some(0), Some(40_000)])
    );
}

#[test]
fn after_the_fiat_confirmation_another_p1_s_sale_of_40000_opens_on_upi2() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    let sale = opens(&mut bb, WREN, 40_000);
    bb.confirm_fiat(sale, Time(0)).unwrap();
    opens(&mut bb, ADA, 40_000);
    assert_eq!(fiat_accounts_of_open_sales(&bb), ["p2-upi2@fixture"]);
}

#[test]
fn with_no_caps_and_46480_recovered_on_upi1_the_p1c_s_sale_of_33520_opens_on_upi2() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(no_caps()));
    let sale = opens(&mut bb, WREN, 46_480);
    bb.confirm_fiat(sale, Time(0)).unwrap();
    opens(&mut bb, CID, 33_520);
    assert_eq!(fiat_accounts_of_open_sales(&bb), ["p2-upi2@fixture"]);
}

#[test]
fn the_offered_lot_with_caps_sends_one_offer_the_p1c_s_at_once_and_none_to_the_p1() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(offered_lot_with_caps(), Time(0)).unwrap();
    let sends = answer_sends_until(&mut bb, None, Time(30_000));
    assert_eq!(
        (sends, recovered_reserved_and_state(&bb)),
        (
            vec![(
                Time(0),
                CID.to_owned(),
                OFFER_TO_CID.to_owned(),
                Some(SendFile::Held(rate_png()))
            )],
            (0, 0, LotState::Offered)
        )
    );
}

#[test]
fn the_p1c_s_acceptance_opens_the_sale_of_33520_on_upi1_and_the_lot_stays_offered() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(offered_lot_with_caps(), Time(0)).unwrap();
    answer_sends_until(&mut bb, None, Time(30_000));
    let outcome = bb.accept_offer(&CID.parse().unwrap(), None, None, Time(0));
    assert!(matches!(
        outcome.unwrap(),
        Some(AcceptanceOutcome::Opened(_))
    ));
    assert_eq!(
        (
            open_sales(&bb),
            cap_left(&bb),
            recovered_reserved_and_state(&bb)
        ),
        (
            vec![on("p2-upi1@fixture", 33_520, 400_000, 8_380_000)],
            [Some(6_480), Some(40_000)],
            (0, 33_520, LotState::Offered)
        )
    );
}

#[test]
fn with_cap_left_32000_on_each_fiat_account_the_p1c_s_acceptance_of_33520_opens_no_sale() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(offered_lot_with_caps(), Time(0)).unwrap();
    answer_sends_until(&mut bb, None, Time(30_000));
    for account in [UPI1, UPI2] {
        assert!(records_an_external_sale(&mut bb, account, 100_000, 8_000));
    }
    let outcome = bb.accept_offer(&CID.parse().unwrap(), None, None, Time(0));
    assert_eq!(
        (outcome.unwrap(), recovered_reserved_and_state(&bb)),
        (
            Some(AcceptanceOutcome::NoSale(NoAcceptance::DoesNotFit)),
            (16_000, 0, LotState::Offered)
        )
    );
}

#[test]
fn a_p1_who_gets_no_offer_on_a_newer_lot_with_caps_still_opens_a_sale_on_the_earlier_lot_s_offer() {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    add_onboarded(&mut bb, wren());
    let earlier = offered(lot_with(FiatAccounts::one("p2-lot@fixture")));
    bb.record_lot(earlier, Time(0)).unwrap().unwrap();
    answer_sends(&mut bb);
    bb.record_lot(offered_lot_with_caps(), Time(0))
        .unwrap()
        .unwrap();
    let offers_on_the_newer_lot = answer_sends(&mut bb);
    let destination = ADDRESS.parse().ok();
    bb.accept_offer(&WREN.parse().unwrap(), None, destination, Time(0))
        .unwrap();
    let lots = bb.lots().unwrap();
    let open_sales: Vec<_> = lots.iter().map(|(_, lot)| open_sales_on(lot)).collect();
    assert_eq!(
        (offers_on_the_newer_lot, open_sales),
        (
            vec![],
            vec![
                vec![on("p2-lot@fixture", 46_480, 560_000, 8_300_000)],
                vec![]
            ]
        )
    );
}

#[test]
fn an_external_sale_of_39500_on_upi1_records_and_leaves_it_cap_left_500() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    let records = records_an_external_sale(&mut bb, UPI1, 493_750, 39_500);
    assert_eq!(
        (records, recovered_reserved_and_state(&bb), cap_left(&bb)),
        (true, (39_500, 0, LotState::Open), [Some(500), Some(40_000)])
    );
}

#[test]
fn an_external_sale_of_501_on_upi1_with_cap_left_500_does_not_record() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    records_an_external_sale(&mut bb, UPI1, 493_750, 39_500);
    let records = records_an_external_sale(&mut bb, UPI1, 6_262, 501);
    assert_eq!(
        (records, recovered_reserved_and_state(&bb)),
        (false, (39_500, 0, LotState::Open))
    );
}

#[test]
fn an_external_sale_of_500_on_upi1_with_cap_left_500_records_and_the_lot_stays_open() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(caps(40_000, 40_000)));
    records_an_external_sale(&mut bb, UPI1, 493_750, 39_500);
    let records = records_an_external_sale(&mut bb, UPI1, 6_250, 500);
    assert_eq!(
        (records, recovered_reserved_and_state(&bb), cap_left(&bb)),
        (true, (40_000, 0, LotState::Open), [Some(0), Some(40_000)])
    );
}

#[test]
fn with_no_caps_and_an_external_sale_of_8000_on_upi1_the_p1_s_sale_of_46480_opens_on_upi2() {
    let folder = Folder::fresh();
    let mut bb = with_p1s(&folder, lot_with(no_caps()));
    assert!(records_an_external_sale(&mut bb, UPI1, 100_000, 8_000));
    opens(&mut bb, WREN, 46_480);
    assert_eq!(fiat_accounts_of_open_sales(&bb), ["p2-upi2@fixture"]);
}

fn a_sale_on(account: FiatAccountId, sats: u64, fiat: u64) -> LotEvent {
    LotEvent::SaleOpened(SaleOpened {
        opened_by: OpenedBy::P1,
        p1: P1Id(1),
        custody: SaleCustody::Custody,
        fiat_account: account,
        fiat: fiat.into(),
        sats: sats.into(),
        price: spot(8_000_000),
    })
}

fn is_appended(event: LotEvent) -> bool {
    let folder = Folder::fresh();
    let mut db = Database::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    let before = [
        LotEvent::Recorded(lot_with(caps(40_000, 40_000))),
        LotEvent::ExternalSale(sends_later_on(UPI1, 493_750, 39_500)),
    ];
    for event in before {
        db.append(LotId(1), Time(0), event).unwrap();
    }
    match db.append(LotId(1), Time(0), event) {
        Ok(_) => true,
        Err(Error::Refused) => false,
        Err(err) => panic!("{err}"),
    }
}

#[test]
fn the_lot_ledger_refuses_a_sale_on_no_fiat_account_of_the_lot() {
    assert!(!is_appended(a_sale_on(
        NO_FIAT_ACCOUNT_OF_THE_LOT,
        6_250,
        500
    )));
}

#[test]
fn the_lot_ledger_refuses_an_external_sale_on_no_fiat_account_of_the_lot() {
    let sale = sends_later_on(NO_FIAT_ACCOUNT_OF_THE_LOT, 6_250, 500);
    assert!(!is_appended(LotEvent::ExternalSale(sale)));
}

#[test]
fn the_lot_ledger_refuses_a_sale_above_its_fiat_account_s_cap_left() {
    assert!(!is_appended(a_sale_on(UPI1, 6_262, 501)));
}

#[test]
fn the_lot_ledger_refuses_an_external_sale_above_its_fiat_account_s_cap_left() {
    let sale = sends_later_on(UPI1, 6_262, 501);
    assert!(!is_appended(LotEvent::ExternalSale(sale)));
}

#[test]
fn the_lot_ledger_takes_a_sale_of_its_fiat_account_s_exact_cap_left() {
    assert!(is_appended(a_sale_on(UPI1, 6_250, 500)));
}

#[test]
fn the_lot_ledger_takes_an_external_sale_of_its_fiat_account_s_exact_cap_left() {
    let sale = sends_later_on(UPI1, 6_250, 500);
    assert!(is_appended(LotEvent::ExternalSale(sale)));
}
