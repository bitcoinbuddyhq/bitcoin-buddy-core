mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::sale::open_sales;
use bitcoin_buddy::domain::{File, Message, NewIntroduction, NewP1, Sender};
use onboarded::add_onboarded;
use sends::{answer_sends, answer_sends_until, answer_sends_with_recipients};
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADA: &str = "+910000000001";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const STATUS_OF_THE_WORKED_LOT_AT_8000000: &str = "\
Spot: Rs. 80,00,000 per bitcoin
Saleable sats: 1,066,666
Open sales: 0
Reserved fiat: Rs. 0
Purchase cost left: Rs. 80,000
0. Go back";

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
0. Go back";

const AFTER_THE_30_DAYS: Time = Time(31 * 24 * 60 * 60 * 1_000);

const SPOT_8000000: &str = "Spot: Rs. 80,00,000 per bitcoin";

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

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::NotOffered,
        comment: None,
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

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn recovers_78000_on_the_worked_lot(bb: &mut Bb) {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 78_000.into(),
        sats: 975_000.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .unwrap();
}

fn wren_opens_a_sale_of(bb: &mut Bb, oracle: &FixedSpot, fiat: u64) {
    let destination = Some(ADDRESS.parse().unwrap());
    let request = Request::Fiat(fiat.into());
    bb.open_sale(
        &WREN.parse().unwrap(),
        request,
        destination,
        Time(0),
        oracle,
    )
    .unwrap();
}

fn record_an_offered_lot_accepted_by(bb: &mut Bb, p1s: &[&str]) {
    record_an_offered_lot_accepted_at(bb, Time(0), p1s);
}

fn record_an_offered_lot_accepted_at(bb: &mut Bb, now: Time, p1s: &[&str]) {
    bb.record_lot(offered_lot(), now).unwrap();
    answer_sends_until(bb, None, Time(now.0 + 15_000));
    for p1 in p1s {
        let destination = Some(ADDRESS.parse().unwrap());
        bb.accept_offer(&p1.parse().unwrap(), None, destination, now)
            .unwrap();
    }
}

fn p2_confirms_the_fiat_of_every_open_sale(bb: &mut Bb, now: Time) {
    for open in open_sales(&bb.lots().unwrap()) {
        bb.confirm_fiat(open.sale, now).unwrap();
    }
}

fn desk_with(folder: &Folder, lots: &[Recorded]) -> (Bb, FixedSpot) {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    for lot in lots {
        bb.record_lot(lot.clone(), Time(0)).unwrap();
    }
    (bb, FixedSpot::new(Some(spot(8_000_000))))
}

fn send(bb: &mut Bb, oracle: &FixedSpot, text: &str) -> Option<String> {
    let message = Message {
        sender: Sender::P2(P2.parse().unwrap()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, &FakeClock::new(Time(0)), oracle)
        .unwrap();
    answer_sends(bb).pop()
}

fn status(bb: &mut Bb, oracle: &FixedSpot) -> Option<String> {
    send(bb, oracle, "menu");
    send(bb, oracle, "6");
    send(bb, oracle, "1")
}

fn status_at_8000000(
    saleable_sats: &str,
    open_sales: &str,
    reserved_fiat: &str,
    purchase_cost_left: &str,
) -> String {
    format!(
        "{SPOT_8000000}\n\
         Saleable sats: {saleable_sats}\n\
         Open sales: {open_sales}\n\
         Reserved fiat: {reserved_fiat}\n\
         Purchase cost left: {purchase_cost_left}\n\
         0. Go back"
    )
}

#[test]
fn desk_1_at_spot_8000000_with_the_worked_lot_open_and_no_sale_shows_status() {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    assert_eq!(
        status(&mut bb, &oracle).as_deref(),
        Some(STATUS_OF_THE_WORKED_LOT_AT_8000000)
    );
}

#[test]
fn when_the_oracle_has_no_spot_status_s_first_line_is_there_is_no_spot_now() {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    oracle.set(None);
    let reply = status(&mut bb, &oracle);
    let first = reply.as_deref().and_then(|reply| reply.lines().next());
    assert_eq!(first, Some("There is no spot now."));
}

#[test]
fn zero_on_status_shows_desk() {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    status(&mut bb, &oracle);
    assert_eq!(send(&mut bb, &oracle, "0").as_deref(), Some(DESK));
}

#[test]
fn nine_on_status_repeats_status() {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    status(&mut bb, &oracle);
    assert_eq!(
        send(&mut bb, &oracle, "9").as_deref(),
        Some(STATUS_OF_THE_WORKED_LOT_AT_8000000)
    );
}

#[test]
fn with_no_inventory_lot_status_shows_saleable_sats_0_open_sales_0_reserved_fiat_0_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("0", "0", "Rs. 0", "Rs. 0"))
    );
}

#[test]
fn with_the_worked_lot_and_a_newer_open_lot_status_shows_saleable_sats_1333332_and_purchase_cost_left_100000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot(), newer_lot()]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("1,333,332", "0", "Rs. 0", "Rs. 1,00,000"))
    );
}

#[test]
fn with_the_open_sale_of_46480_on_the_worked_lot_status_shows_saleable_sats_506666_one_open_sale_reserved_fiat_46480_and_purchase_cost_left_33520()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    bb.add_p1(wren()).unwrap().unwrap();
    wren_opens_a_sale_of(&mut bb, &oracle, 46_480);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000(
            "506,666",
            "1",
            "Rs. 46,480",
            "Rs. 33,520"
        ))
    );
}

#[test]
fn with_recovered_fiat_78000_on_the_worked_lot_and_a_newer_open_lot_status_shows_saleable_sats_358332_and_purchase_cost_left_22000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot(), newer_lot()]);
    recovers_78000_on_the_worked_lot(&mut bb);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("358,332", "0", "Rs. 0", "Rs. 22,000"))
    );
}

#[test]
fn with_a_sale_of_10000_on_the_newer_lot_beside_recovered_fiat_78000_on_the_worked_lot_status_shows_saleable_sats_238140_one_open_sale_reserved_fiat_10000_and_purchase_cost_left_12000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot(), newer_lot()]);
    recovers_78000_on_the_worked_lot(&mut bb);
    bb.add_p1(wren()).unwrap().unwrap();
    wren_opens_a_sale_of(&mut bb, &oracle, 10_000);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000(
            "238,140",
            "1",
            "Rs. 10,000",
            "Rs. 12,000"
        ))
    );
}

#[test]
fn with_the_worked_lot_offered_and_no_acceptance_and_no_other_lot_status_shows_saleable_sats_1066666_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[offered_lot()]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("1,066,666", "0", "Rs. 0", "Rs. 0"))
    );
}

#[test]
fn with_the_worked_lot_open_and_a_newer_offered_lot_whose_offer_was_sent_and_not_accepted_status_shows_saleable_sats_1066666_and_purchase_cost_left_80000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    add_onboarded(&mut bb, wren());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    let sent = answer_sends_with_recipients(&mut bb).into_iter();
    let recipients: Vec<_> = sent.map(|(to, _)| to).collect();
    assert_eq!(
        (recipients, status(&mut bb, &oracle)),
        (
            vec![WREN.to_owned()],
            Some(status_at_8000000("1,066,666", "0", "Rs. 0", "Rs. 80,000"))
        )
    );
}

#[test]
fn with_two_offered_lots_and_no_acceptance_status_shows_saleable_sats_2133332_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[offered_lot(), offered_lot()]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("2,133,332", "0", "Rs. 0", "Rs. 0"))
    );
}

#[test]
fn with_the_worked_lot_offered_and_wren_s_offer_accepted_status_shows_saleable_sats_506666_one_open_sale_reserved_fiat_46480_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[]);
    add_onboarded(&mut bb, wren());
    record_an_offered_lot_accepted_by(&mut bb, &[WREN]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("506,666", "1", "Rs. 46,480", "Rs. 0"))
    );
}

#[test]
fn with_both_worked_offers_accepted_status_shows_saleable_sats_106666_two_open_sales_reserved_fiat_80000_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[]);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    record_an_offered_lot_accepted_by(&mut bb, &[WREN, CID]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("106,666", "2", "Rs. 80,000", "Rs. 0"))
    );
}

#[test]
fn with_the_worked_lot_open_and_a_newer_offered_lot_whose_offer_wren_accepted_status_shows_saleable_sats_1573332_one_open_sale_reserved_fiat_46480_and_purchase_cost_left_80000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    add_onboarded(&mut bb, wren());
    record_an_offered_lot_accepted_by(&mut bb, &[WREN]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000(
            "1,573,332",
            "1",
            "Rs. 46,480",
            "Rs. 80,000"
        ))
    );
}

#[test]
fn with_a_sale_of_10000_on_the_newer_of_two_open_lots_and_a_third_offered_lot_whose_offer_ada_accepted_status_shows_saleable_sats_744806_two_open_sales_reserved_fiat_56480_and_purchase_cost_left_12000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot(), newer_lot()]);
    recovers_78000_on_the_worked_lot(&mut bb);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, ada());
    wren_opens_a_sale_of(&mut bb, &oracle, 10_000);
    record_an_offered_lot_accepted_by(&mut bb, &[ADA]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000(
            "744,806",
            "2",
            "Rs. 56,480",
            "Rs. 12,000"
        ))
    );
}

#[test]
fn with_both_worked_offers_accepted_and_a_newer_open_lot_status_shows_saleable_sats_373332_two_open_sales_reserved_fiat_80000_and_purchase_cost_left_20000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[]);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    record_an_offered_lot_accepted_by(&mut bb, &[WREN, CID]);
    bb.record_lot(newer_lot(), Time(0)).unwrap();
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000(
            "373,332",
            "2",
            "Rs. 80,000",
            "Rs. 20,000"
        ))
    );
}

#[test]
fn with_wren_s_sale_of_46480_on_the_worked_lot_and_a_newer_offered_lot_whose_offer_ada_accepted_status_shows_saleable_sats_1013332_two_open_sales_reserved_fiat_92960_and_purchase_cost_left_33520()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, ada());
    wren_opens_a_sale_of(&mut bb, &oracle, 46_480);
    record_an_offered_lot_accepted_by(&mut bb, &[ADA]);
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000(
            "1,013,332",
            "2",
            "Rs. 92,960",
            "Rs. 33,520"
        ))
    );
}

#[test]
fn with_both_worked_offers_accepted_and_both_receipts_confirmed_status_shows_saleable_sats_106666_no_open_sale_reserved_fiat_0_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[]);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    record_an_offered_lot_accepted_by(&mut bb, &[WREN, CID]);
    p2_confirms_the_fiat_of_every_open_sale(&mut bb, Time(0));
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("106,666", "0", "Rs. 0", "Rs. 0"))
    );
}

#[test]
fn with_the_worked_lot_open_and_a_newer_offered_lot_whose_accepted_sale_is_confirmed_status_shows_saleable_sats_1066666_no_open_sale_reserved_fiat_0_and_purchase_cost_left_80000()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[worked_lot()]);
    add_onboarded(&mut bb, wren());
    record_an_offered_lot_accepted_by(&mut bb, &[WREN]);
    p2_confirms_the_fiat_of_every_open_sale(&mut bb, Time(0));
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("1,066,666", "0", "Rs. 0", "Rs. 80,000"))
    );
}

#[test]
fn with_two_settlement_pending_lots_whose_receipts_are_all_confirmed_status_shows_saleable_sats_213332_no_open_sale_reserved_fiat_0_and_purchase_cost_left_0()
 {
    let folder = Folder::fresh();
    let (mut bb, oracle) = desk_with(&folder, &[]);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    for now in [Time(0), AFTER_THE_30_DAYS] {
        record_an_offered_lot_accepted_at(&mut bb, now, &[WREN, CID]);
        p2_confirms_the_fiat_of_every_open_sale(&mut bb, now);
    }
    assert_eq!(
        status(&mut bb, &oracle),
        Some(status_at_8000000("213,332", "0", "Rs. 0", "Rs. 0"))
    );
}
