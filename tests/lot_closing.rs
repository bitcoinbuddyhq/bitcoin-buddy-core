mod support;

use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotId, LotState, Offering, Recorded, Sending, Time,
};
use bitcoin_buddy::domain::money::{Fiat, FiatPerBitcoin};
use bitcoin_buddy::domain::pricing::{NoSale, Priced};
use bitcoin_buddy::domain::{NewIntroduction, NewP1};
use support::Folder;

const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const ADA: &str = "+910000000001";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

/// Past the 5 minutes a kept spot is used, so the P1C's sale fetches spot again.
const AN_HOUR_LATER: Time = Time(60 * 60 * 1_000);

/// The worked self-custody P1 of sale.md.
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

/// The P1C of sale.md, introduced by Wren.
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
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

/// Another P1, with no open sale in any case here.
fn ada() -> NewP1 {
    NewP1 {
        signal_number: ADA.parse().unwrap(),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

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

fn send_now(sats: u64, fiat: u64) -> ExternalSale {
    ExternalSale {
        fiat_account: FiatAccountId(0),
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

/// The P1 with Signal number `p1` names `fiat` at `now`, when a fetch gives `spot` per bitcoin. A
/// custody P1 keeps no destination.
fn names(bb: &mut Bb, p1: &str, fiat: u64, spot: u64, now: Time) -> Option<SaleOutcome> {
    let oracle = FixedSpot::new(Some(per_bitcoin(spot)));
    let destination = Some(DESTINATION.parse().unwrap());
    let request = Request::Fiat(fiat.into());
    bb.open_sale(&p1.parse().unwrap(), request, destination, now, &oracle)
        .unwrap()
}

fn records(bb: &mut Bb, sale: ExternalSale) -> bool {
    bb.record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .is_some()
}

/// The worked lot, and Wren, Cid, and Ada with no sale.
fn the_worked_lot(bb: &mut Bb) {
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    for p1 in [wren(), cid(), ada()] {
        bb.add_p1(p1).unwrap().unwrap();
    }
}

/// Wren names 46,480 at spot 8,000,000 per bitcoin, which reserves 46,480 and takes 560,000 sats.
fn the_open_p1_sale(bb: &mut Bb) {
    the_worked_lot(bb);
    names(bb, WREN, 46_480, 8_000_000, Time(0));
}

/// Then Cid names 33,520 at spot 10,000,000 per bitcoin, which reserves 33,520 and takes 320,000
/// sats.
fn both_sales_open(bb: &mut Bb) {
    the_open_p1_sale(bb);
    names(bb, CID, 33_520, 10_000_000, AN_HOUR_LATER);
}

fn the_send_later_external_sale(bb: &mut Bb) {
    the_worked_lot(bb);
    records(bb, send_later(419_000, 33_520));
}

/// Then Wren names 46,480 at spot 8,000,000 per bitcoin.
fn the_external_sale_and_the_open_p1_sale(bb: &mut Bb) {
    the_send_later_external_sale(bb);
    names(bb, WREN, 46_480, 8_000_000, Time(0));
}

/// What `act` returns, standing alone after `given`, and lot 1 after it.
fn after<T>(given: fn(&mut Bb), act: impl FnOnce(&mut Bb) -> T) -> (T, Lot) {
    let folder = Folder::fresh();
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    given(&mut bb);
    let answer = act(&mut bb);
    (answer, bb.lots().unwrap().swap_remove(0).1)
}

fn premium_and_price(outcome: Option<&SaleOutcome>) -> (String, Option<u64>) {
    let Some(SaleOutcome::Opened { priced, .. }) = outcome else {
        panic!("no sale opened: {outcome:?}");
    };
    let Priced { premium, price, .. } = priced;
    let price = price.whole_per_bitcoin().map(Fiat::get);
    (premium.to_string(), price)
}

/// Each open sale's fiat and sale allocation, then reserved fiat, recovered fiat, and the state.
fn sales_and_state(lot: &Lot) -> (Vec<(u64, u128)>, u64, u64, LotState) {
    let open = lot
        .open_sales()
        .map(|(_, sale)| (sale.fiat.get(), sale.sats.get()));
    let (reserved, recovered) = (lot.reserved_fiat().get(), lot.recovered_fiat().get());
    (open.collect(), reserved, recovered, lot.state())
}

#[test]
fn given_the_open_p1_sale_the_p1c_naming_33520_at_spot_10000000_opens_320000_sats_at_premium_4_75_percent_and_price_10475000_and_the_lot_is_closing()
 {
    let (outcome, lot) = after(the_open_p1_sale, |bb| {
        names(bb, CID, 33_520, 10_000_000, AN_HOUR_LATER)
    });
    assert_eq!(
        (premium_and_price(outcome.as_ref()), sales_and_state(&lot)),
        (
            ("4.75%".to_owned(), Some(10_475_000)),
            (
                vec![(46_480, 560_000), (33_520, 320_000)],
                80_000,
                0,
                LotState::Closing
            )
        )
    );
}

#[test]
fn with_both_sales_open_another_p1_with_no_open_sale_naming_2500_opens_no_sale_and_the_lot_stays_closing()
 {
    let (outcome, lot) = after(both_sales_open, |bb| {
        names(bb, ADA, 2_500, 10_000_000, AN_HOUR_LATER)
    });
    assert_eq!(
        (outcome, sales_and_state(&lot)),
        (
            Some(SaleOutcome::NoSale(NoSale::LotNotOpen)),
            (
                vec![(46_480, 560_000), (33_520, 320_000)],
                80_000,
                0,
                LotState::Closing
            )
        )
    );
}

#[test]
fn after_a_send_later_external_sale_of_419000_sats_for_33520_the_p1_naming_46480_opens_560000_sats_at_premium_3_75_percent_and_price_8300000_and_the_lot_is_closing()
 {
    let (outcome, lot) = after(the_send_later_external_sale, |bb| {
        names(bb, WREN, 46_480, 8_000_000, Time(0))
    });
    assert_eq!(
        (premium_and_price(outcome.as_ref()), sales_and_state(&lot)),
        (
            ("3.75%".to_owned(), Some(8_300_000)),
            (vec![(46_480, 560_000)], 46_480, 33_520, LotState::Closing)
        )
    );
}

#[test]
fn with_that_external_sale_and_the_open_p1_sale_another_p1_with_no_open_sale_naming_2500_opens_no_sale_and_the_lot_stays_closing()
 {
    let (outcome, lot) = after(the_external_sale_and_the_open_p1_sale, |bb| {
        names(bb, CID, 2_500, 8_000_000, Time(0))
    });
    assert_eq!(
        (outcome, sales_and_state(&lot)),
        (
            Some(SaleOutcome::NoSale(NoSale::LotNotOpen)),
            (vec![(46_480, 560_000)], 46_480, 33_520, LotState::Closing)
        )
    );
}

#[test]
fn with_the_open_p1_sale_reserving_46480_each_way_records_419000_sats_for_33520_fiat_and_the_lot_is_closing()
 {
    let recordings = each_way(419_000, 33_520).map(|sale| {
        let (recorded, lot) = after(the_open_p1_sale, |bb| records(bb, sale));
        (recorded, lot.state())
    });
    assert_eq!(recordings, [(true, LotState::Closing); 2]);
}

#[test]
fn with_both_sales_open_and_the_lot_closing_neither_way_records_50000_sats_for_4000_fiat_and_recovered_and_reserved_fiat_stay_0_and_80000()
 {
    let recordings = each_way(50_000, 4_000).map(|sale| {
        let (recorded, lot) = after(both_sales_open, |bb| records(bb, sale));
        (
            recorded,
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get(),
        )
    });
    assert_eq!(recordings, [(false, 0, 80_000); 2]);
}
