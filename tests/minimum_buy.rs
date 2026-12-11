mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{File, Message, NewP1, Sender};
use onboarded::add_onboarded;
use sends::answer_sends;
use support::Folder;

const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";
const WREN: &str = "+910000000005";

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn fresh() -> (Folder, Bb) {
    let folder = Folder::fresh();
    let bb = open(&folder);
    (folder, bb)
}

fn p1(number: &str, name: &str, nickname: &str, default_trade_amount: u64) -> NewP1 {
    NewP1 {
        signal_number: number.parse().unwrap(),
        display_name: name.to_owned(),
        nickname: nickname.to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: default_trade_amount.into(),
        custody_mode: CustodyMode::Custody,
    }
}

/// A P1 who is not deactivated with default trade amount 1000, a deactivated P1 with default trade
/// amount 1000, and a P1 with default trade amount 5000, in that order.
fn the_three_p1s(bb: &mut Bb) {
    for p1 in [
        p1(ADA, "Ada", "North", 1_000),
        p1(BEA, "Bea", "East", 1_000),
        p1("+910000000004", "Dee", "South", 5_000),
    ] {
        bb.add_p1(p1).unwrap().unwrap();
    }
    bb.deactivate_p1(&BEA.parse().unwrap()).unwrap().unwrap();
    answer_sends(bb);
}

/// The worked self-custody P1 of sale.md, whose default trade amount is 46,480.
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

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn worked_lot() -> Recorded {
    Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_account: "p2-lot@fixture".to_owned(),
        offering: Offering::NotOffered,
        comment: None,
    }
}

fn offered_lot() -> Recorded {
    let rate_png = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png).unwrap()),
        ..worked_lot()
    }
}

/// An open sale on a closing lot, so no lot is open: the worked lot with a send-later external
/// sale of 975,000 sats for 78,000 fiat, then Ada's sale of the 2,000 fiat left.
fn an_open_sale_and_no_open_lot(bb: &mut Bb) {
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let external_sale = ExternalSale {
        fiat: 78_000.into(),
        sats: 975_000.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), external_sale)
        .unwrap()
        .unwrap();
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let request = Request::Fiat(2_000.into());
    bb.open_sale(&ADA.parse().unwrap(), request, None, Time(0), &oracle)
        .unwrap()
        .unwrap();
}

fn confirms(bb: &mut Bb, minimum: u64) -> Option<u64> {
    let set = bb.set_default_minimum_buy(minimum.into()).unwrap();
    set.map(|minimum| minimum.get().get())
}

fn default_minimum_buy(bb: &Bb) -> u64 {
    bb.default_minimum_buy().unwrap().get().get()
}

fn amounts(bb: &Bb) -> Vec<u64> {
    let p1s = bb.p1s().unwrap();
    let amount = |(_, p1): &(_, bitcoin_buddy::domain::P1)| p1.default_trade_amount.get().get();
    p1s.iter().map(amount).collect()
}

/// The fiat of the offer `p1` holds, from the offer BB shows again on a digit not on it.
fn offer_fiat(bb: &mut Bb, p1: &str) -> Option<u64> {
    let message = Message {
        sender: Sender::Other(p1.parse().unwrap()),
        text: Some("9".to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &NoSpot).unwrap();
    let offer = answer_sends(bb).pop()?;
    let fiat = offer.strip_prefix("Rs. ")?.split(' ').next()?;
    fiat.replace(',', "").parse().ok()
}

#[test]
fn before_any_confirm_the_default_minimum_buy_is_1000() {
    let (_folder, bb) = fresh();
    assert_eq!(default_minimum_buy(&bb), 1_000);
}

#[test]
fn confirming_999_leaves_the_default_minimum_buy_1000() {
    let (_folder, mut bb) = fresh();
    let set = confirms(&mut bb, 999);
    assert_eq!((set, default_minimum_buy(&bb)), (None, 1_000));
}

#[test]
fn with_an_offer_of_46480_sent_confirming_50000_leaves_the_default_minimum_buy_1000_and_the_offer_46480()
 {
    let (_folder, mut bb) = fresh();
    add_onboarded(&mut bb, wren());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends(&mut bb);
    let set = confirms(&mut bb, 50_000);
    assert_eq!(
        (set, default_minimum_buy(&bb), offer_fiat(&mut bb, WREN)),
        (None, 1_000, Some(46_480))
    );
}

#[test]
fn with_nothing_for_sale_confirming_2500_raises_the_active_1000_and_leaves_the_deactivated_1000_and_the_5000()
 {
    let (_folder, mut bb) = fresh();
    the_three_p1s(&mut bb);
    let set = confirms(&mut bb, 2_500);
    assert_eq!(
        (set, default_minimum_buy(&bb), amounts(&bb)),
        (Some(2_500), 2_500, vec![2_500, 1_000, 5_000])
    );
}

#[test]
fn confirming_1000_again_sets_1000_and_leaves_the_2500() {
    let (_folder, mut bb) = fresh();
    the_three_p1s(&mut bb);
    confirms(&mut bb, 2_500).unwrap();
    let set = confirms(&mut bb, 1_000);
    assert_eq!(
        (set, default_minimum_buy(&bb), amounts(&bb)),
        (Some(1_000), 1_000, vec![2_500, 1_000, 5_000])
    );
}

#[test]
fn given_an_open_sale_confirming_2500_leaves_the_default_minimum_buy_1000_and_the_amounts() {
    let (_folder, mut bb) = fresh();
    the_three_p1s(&mut bb);
    an_open_sale_and_no_open_lot(&mut bb);
    let set = confirms(&mut bb, 2_500);
    assert_eq!(
        (set, default_minimum_buy(&bb), amounts(&bb)),
        (None, 1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn given_an_open_lot_confirming_2500_leaves_the_default_minimum_buy_1000_and_the_amounts() {
    let (_folder, mut bb) = fresh();
    the_three_p1s(&mut bb);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    let set = confirms(&mut bb, 2_500);
    assert_eq!(
        (set, default_minimum_buy(&bb), amounts(&bb)),
        (None, 1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn given_an_offered_lot_and_no_offer_confirming_2500_leaves_the_default_minimum_buy_1000_and_the_amounts()
 {
    let (_folder, mut bb) = fresh();
    the_three_p1s(&mut bb);
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    let set = confirms(&mut bb, 2_500);
    assert_eq!(
        (set, default_minimum_buy(&bb), amounts(&bb)),
        (None, 1_000, vec![1_000, 1_000, 5_000])
    );
}

#[test]
fn confirming_50001_leaves_the_default_minimum_buy_1000_and_the_amounts() {
    let (_folder, mut bb) = fresh();
    the_three_p1s(&mut bb);
    let set = confirms(&mut bb, 50_001);
    assert_eq!(
        (set, default_minimum_buy(&bb), amounts(&bb)),
        (None, 1_000, vec![1_000, 1_000, 5_000])
    );
}
