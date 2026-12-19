mod batches;
mod onboarded;
mod sends;
mod support;

use batches::{batch, batches};
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::{FixedSpot, FixtureDaemon};
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, Offering, Recorded, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{NewP1, SignalNumber};
use onboarded::add_onboarded;
use support::Folder;

const WREN: &str = "+910000000011";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const LOT_1: LotId = LotId(1);
const LOT_2: LotId = LotId(2);

const THE_PURCHASE: (&str, u128) = (DESTINATION, 50_000);
const THE_SEND_NOW_SALE: (&str, u128) = (RECIPIENT, 50_000);

/// `day` March at `hour`:`minute`, from 1 March at 00:00.
const fn march(day: i64, hour: i64, minute: i64) -> Time {
    Time((((day - 1) * 24 + hour) * 60 + minute) * 60_000)
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn the_worked_lot() -> Recorded {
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

fn wren(custody_mode: CustodyMode) -> NewP1 {
    NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "2%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 4_200.into(),
        custody_mode,
    }
}

/// BB with the worked lot recorded on 1 March at 15:00.
fn the_worked_lot_recorded_on_1_march(folder: &Folder) -> Bb {
    let mut bb = open(folder);
    bb.record_lot(the_worked_lot(), march(1, 15, 0))
        .unwrap()
        .unwrap();
    bb
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

/// Wren's purchase of 50,000 sats for 4,200 fiat, confirmed at `at`.
fn wren_completes_a_purchase(bb: &mut Bb, custody_mode: CustodyMode, at: Time) {
    add_onboarded(bb, wren(custody_mode));
    let p1: SignalNumber = WREN.parse().unwrap();
    let request = Request::Fiat(4_200.into());
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let opened = bb.open_sale(&p1, request, DESTINATION.parse().ok(), at, &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("Wren's sale opens");
    };
    bb.confirm_fiat(sale, at).unwrap().unwrap();
}

fn records_the_send_now_sale(bb: &mut Bb, lot: LotId, at: Time) {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        note: None,
    };
    bb.record_external_sale(lot, sale, at).unwrap().unwrap();
}

#[test]
fn the_payout_batch_of_a_lot_recorded_on_1_march_at_1500_is_returned_at_8_march_1500_and_not_at_1459()
 {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    let returned = [march(8, 14, 59), march(8, 15, 0)].map(|now| {
        bb.payouts_due(now).unwrap();
        batches(&bb)
    });
    assert_eq!(returned, [vec![], vec![batch(LOT_1, &[THE_PURCHASE])]]);
}

#[test]
fn the_next_automatic_payout_batch_is_due_on_15_march_at_1500() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    bb.payouts_due(march(8, 15, 0)).unwrap();
    records_the_send_now_sale(&mut bb, LOT_1, march(8, 16, 0));
    let next = bb.payouts_due(march(8, 16, 0)).unwrap();
    let returned = [march(15, 14, 59), march(15, 15, 0)].map(|now| {
        bb.payouts_due(now).unwrap();
        batches(&bb)
    });
    let first = batch(LOT_1, &[THE_PURCHASE]);
    let second = batch(LOT_1, &[THE_SEND_NOW_SALE]);
    assert_eq!(
        (next, returned),
        (
            Some(march(15, 15, 0)),
            [vec![first.clone()], vec![first, second]]
        )
    );
}

#[test]
fn the_retry_at_8_march_1600_returns_the_payout_batch_due_at_1500() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    bb.payouts_due(march(8, 14, 0)).unwrap();
    bb.payouts_due(march(8, 16, 0)).unwrap();
    assert_eq!(batches(&bb), [batch(LOT_1, &[THE_PURCHASE])]);
}

#[test]
fn a_lot_with_one_unpaid_send_now_external_sale_returns_one_payout_batch_to_its_recipient() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    records_the_send_now_sale(&mut bb, LOT_1, march(7, 10, 0));
    bb.payouts_due(march(8, 15, 0)).unwrap();
    assert_eq!(batches(&bb), [batch(LOT_1, &[THE_SEND_NOW_SALE])]);
}

#[test]
fn a_lot_with_an_unpaid_purchase_and_an_unpaid_send_now_external_sale_returns_one_payout_batch_of_both()
 {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_1, march(7, 11, 0));
    bb.payouts_due(march(8, 15, 0)).unwrap();
    let both = batch(LOT_1, &[THE_PURCHASE, THE_SEND_NOW_SALE]);
    assert_eq!(batches(&bb), [both]);
}

#[test]
fn a_send_now_external_sale_recorded_at_8_march_1500_is_in_the_payout_batch_due_on_15_march() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_1, march(8, 15, 0));
    let returned = [march(8, 15, 0), march(15, 15, 0)].map(|now| {
        bb.payouts_due(now).unwrap();
        batches(&bb)
    });
    let first = batch(LOT_1, &[THE_PURCHASE]);
    let second = batch(LOT_1, &[THE_SEND_NOW_SALE]);
    assert_eq!(returned, [vec![first.clone()], vec![first, second]]);
}

#[test]
fn the_retry_returns_the_sale_allocation_that_fell_due_and_not_the_one_not_yet_due() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_1, march(9, 10, 0));
    let next = bb.payouts_due(march(9, 12, 0)).unwrap();
    assert_eq!(
        (batches(&bb), next),
        (vec![batch(LOT_1, &[THE_PURCHASE])], Some(march(15, 15, 0)))
    );
}

#[test]
fn pay_now_before_8_march_1500_returns_the_payout_batch_of_the_unpaid_purchase() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    let returned = bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    assert_eq!(
        (returned.is_some(), batches(&bb)),
        (true, vec![batch(LOT_1, &[THE_PURCHASE])])
    );
}

#[test]
fn pay_now_takes_an_unpaid_purchase_and_an_unpaid_send_now_external_sale_into_one_payout_batch() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_1, march(9, 10, 0));
    bb.pay_now(LOT_1, march(9, 12, 0)).unwrap();
    let both = batch(LOT_1, &[THE_PURCHASE, THE_SEND_NOW_SALE]);
    assert_eq!(batches(&bb), [both]);
}

#[test]
fn after_pay_now_the_clock_returns_only_the_send_now_external_sale_recorded_since() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    records_the_send_now_sale(&mut bb, LOT_1, march(7, 13, 0));
    bb.payouts_due(march(8, 15, 0)).unwrap();
    let paid_now = batch(LOT_1, &[THE_PURCHASE]);
    let automatic = batch(LOT_1, &[THE_SEND_NOW_SALE]);
    assert_eq!(batches(&bb), [paid_now, automatic]);
}

#[test]
fn pay_now_on_a_lot_with_nothing_unpaid_returns_no_payout_batch() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    let returned = bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    assert_eq!((returned, batches(&bb)), (None, vec![]));
}

#[test]
fn of_pay_now_and_the_clock_at_8_march_1500_only_the_first_returns_the_payout_batch() {
    let at_1500 = march(8, 15, 0);
    let returned = [true, false].map(|pay_now_is_first| {
        let folder = Folder::fresh();
        let mut bb = the_worked_lot_recorded_on_1_march(&folder);
        wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
        if pay_now_is_first {
            bb.pay_now(LOT_1, at_1500).unwrap();
            bb.payouts_due(at_1500).unwrap();
        } else {
            bb.payouts_due(at_1500).unwrap();
            bb.pay_now(LOT_1, at_1500).unwrap();
        }
        batches(&bb)
    });
    let one = vec![batch(LOT_1, &[THE_PURCHASE])];
    assert_eq!(returned, [one.clone(), one]);
}

#[test]
fn a_second_pay_now_returns_no_payout_batch() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    let second = bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    assert_eq!(
        (second, batches(&bb)),
        (None, vec![batch(LOT_1, &[THE_PURCHASE])])
    );
}

#[test]
fn pay_now_on_one_lot_leaves_another_lots_sale_allocation_unpaid() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    bb.record_lot(the_worked_lot(), march(1, 15, 0)).unwrap();
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_2, march(7, 10, 0));
    bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    assert_eq!(batches(&bb), [batch(LOT_1, &[THE_PURCHASE])]);
}

#[test]
fn the_clock_returns_one_payout_batch_for_each_of_two_lots() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    bb.record_lot(the_worked_lot(), march(1, 15, 0)).unwrap();
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_2, march(7, 10, 0));
    bb.payouts_due(march(8, 15, 0)).unwrap();
    assert_eq!(
        batches(&bb),
        [
            batch(LOT_1, &[THE_PURCHASE]),
            batch(LOT_2, &[THE_SEND_NOW_SALE])
        ]
    );
}

#[test]
fn a_custody_purchase_is_in_no_payout_batch() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::Custody, march(7, 10, 0));
    bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    bb.payouts_due(march(8, 15, 0)).unwrap();
    assert_eq!(batches(&bb), []);
}

#[test]
fn with_the_electrum_plugin_on_pay_now_and_the_clock_return_no_manual_payout_batch() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    let mut bb = bb.with_electrum_plugin(FixtureDaemon::new(None));
    let returned = bb.pay_now(LOT_1, march(7, 12, 0)).unwrap();
    let next = bb.payouts_due(march(8, 15, 0)).unwrap();
    assert_eq!((returned, next, batches(&bb)), (None, None, vec![]));
}
