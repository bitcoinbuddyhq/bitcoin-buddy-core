mod batches;
mod onboarded;
mod sends;
mod support;

use batches::{batch, batches};
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotEventId, LotId, LotState, Offering, Recorded, Screenshot,
    Sending, Time,
};
use bitcoin_buddy::domain::money::{FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{File, NewP1, SignalNumber};
use onboarded::add_onboarded;
use support::Folder;

const WREN: &str = "+910000000011";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const LOT_1: LotId = LotId(1);
const LOT_2: LotId = LotId(2);

const THE_PURCHASE: (&str, u128) = (DESTINATION, 50_000);

const WHILE_THE_OFFER_LASTS: Time = Time(60 * 60 * 1000);
const TWENTY_FOUR_HOURS: Time = Time(24 * 60 * 60 * 1000);

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn the_worked_lot(folder: &Folder, offering: Offering) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    records_the_worked_lot(&mut bb, offering);
    bb
}

fn records_the_worked_lot(bb: &mut Bb, offering: Offering) {
    let lot = Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: per_bitcoin(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: per_bitcoin(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering,
        comment: None,
    };
    bb.record_lot(lot, Time(0)).unwrap().unwrap();
}

fn the_returned_batch_of_wren_s_purchase(bb: &mut Bb) -> LotEventId {
    let wren = NewP1 {
        signal_number: WREN.parse().unwrap(),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "2%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 4_200.into(),
        custody_mode: CustodyMode::SelfCustody,
    };
    add_onboarded(bb, wren);
    let p1: SignalNumber = WREN.parse().unwrap();
    let request = Request::Fiat(4_200.into());
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let opened = bb.open_sale(&p1, request, DESTINATION.parse().ok(), Time(0), &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("Wren's sale opens");
    };
    bb.confirm_fiat(sale, Time(0)).unwrap().unwrap();
    bb.pay_now(LOT_1, Time(0)).unwrap().unwrap()
}

fn the_returned_batch_of_the_send_now_sale(bb: &mut Bb) -> LotEventId {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: RECIPIENT.parse().unwrap(),
        },
        note: None,
    };
    bb.record_external_sale(LOT_1, sale, Time(0))
        .unwrap()
        .unwrap();
    bb.pay_now(LOT_1, Time(0)).unwrap().unwrap()
}

fn acknowledges(bb: &mut Bb, lot: LotId, batch: LotEventId, fee: Option<u64>) -> bool {
    let fee = fee.map(Sats::from);
    let acknowledged = bb.acknowledge_payout(lot, batch, fee, WHILE_THE_OFFER_LASTS);
    acknowledged.unwrap().is_some()
}

fn lot_1(bb: &Bb) -> Lot {
    bb.lots().unwrap().swap_remove(0).1
}

fn onchain_fee(bb: &Bb, batch: LotEventId) -> Option<Sats> {
    lot_1(bb).payout(batch).unwrap().onchain_fee()
}

fn screenshot() -> Screenshot {
    let file = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Screenshot::try_from(&file).unwrap()
}

#[test]
fn acknowledging_the_returned_payout_batch_with_2000_sats_records_that_fee_and_the_lot_stays_open()
{
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::NotOffered);
    let batch = the_returned_batch_of_wren_s_purchase(&mut bb);
    let acknowledged = acknowledges(&mut bb, LOT_1, batch, Some(2_000));
    assert_eq!(
        (
            acknowledged,
            onchain_fee(&bb, batch),
            batches(&bb),
            lot_1(&bb).state()
        ),
        (true, Some(2_000.into()), vec![], LotState::Open)
    );
}

#[test]
fn acknowledging_the_send_now_batch_leaves_the_self_custody_batch_unacknowledged() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::NotOffered);
    let self_custody = the_returned_batch_of_wren_s_purchase(&mut bb);
    let send_now = the_returned_batch_of_the_send_now_sale(&mut bb);
    acknowledges(&mut bb, LOT_1, send_now, Some(2_000));
    let fees = [send_now, self_custody].map(|batch| onchain_fee(&bb, batch));
    assert_eq!(
        (fees, batches(&bb), lot_1(&bb).state()),
        (
            [Some(2_000.into()), None],
            vec![batch(LOT_1, &[THE_PURCHASE])],
            LotState::Open
        )
    );
}

#[test]
fn omitting_the_fee_acknowledges_nothing_and_records_no_fee_and_the_lot_stays_open() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::NotOffered);
    let self_custody = the_returned_batch_of_wren_s_purchase(&mut bb);
    let acknowledged = acknowledges(&mut bb, LOT_1, self_custody, None);
    assert_eq!(
        (
            acknowledged,
            onchain_fee(&bb, self_custody),
            batches(&bb),
            lot_1(&bb).state()
        ),
        (
            false,
            None,
            vec![batch(LOT_1, &[THE_PURCHASE])],
            LotState::Open
        )
    );
}

#[test]
fn acknowledging_an_offered_lots_batch_keeps_it_offered_with_recovered_fiat_4000_and_its_offers_not_expired()
 {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::Offered(screenshot()));
    let batch = the_returned_batch_of_the_send_now_sale(&mut bb);
    acknowledges(&mut bb, LOT_1, batch, Some(2_000));
    let lot = lot_1(&bb);
    assert_eq!(
        (
            onchain_fee(&bb, batch),
            lot.state(),
            lot.recovered_fiat().get(),
            lot.has_expired_offers(WHILE_THE_OFFER_LASTS)
        ),
        (Some(2_000.into()), LotState::Offered, 4_000, false)
    );
}

#[test]
fn after_that_acknowledgement_the_offers_expire_24_hours_after_the_lot_was_offered_and_it_is_open_with_recovered_fiat_4000()
 {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::Offered(screenshot()));
    let batch = the_returned_batch_of_the_send_now_sale(&mut bb);
    acknowledges(&mut bb, LOT_1, batch, Some(2_000));
    bb.offer_expiry_due(TWENTY_FOUR_HOURS).unwrap();
    let lot = lot_1(&bb);
    assert_eq!(
        (lot.state(), lot.recovered_fiat().get()),
        (LotState::Open, 4_000)
    );
}

#[test]
fn a_second_acknowledgement_does_not_record_and_the_fee_entered_first_stays() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::NotOffered);
    let batch = the_returned_batch_of_wren_s_purchase(&mut bb);
    acknowledges(&mut bb, LOT_1, batch, Some(2_000));
    let second = acknowledges(&mut bb, LOT_1, batch, Some(3_000));
    assert_eq!(
        (second, onchain_fee(&bb, batch)),
        (false, Some(2_000.into()))
    );
}

#[test]
fn acknowledging_lot_1_s_batch_on_lot_2_records_nothing() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot(&folder, Offering::NotOffered);
    records_the_worked_lot(&mut bb, Offering::NotOffered);
    let batch = the_returned_batch_of_wren_s_purchase(&mut bb);
    let before = bb.lots().unwrap();
    let acknowledged = acknowledges(&mut bb, LOT_2, batch, Some(2_000));
    assert_eq!((acknowledged, bb.lots().unwrap()), (false, before));
}
