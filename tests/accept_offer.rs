mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::application::{Bb, Request};
use bitcoin_buddy::dev::FixedSpot;
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, LotState, Offering, Recorded, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{
    File, Message, NewIntroduction, NewP1, SendFile, Sender, SignalNumber,
};
use onboarded::add_onboarded;
use sends::{answer_sends, answer_sends_until, answer_sends_with_files};
use support::Folder;

const P2: &str = "+910000000000";
const ADA: &str = "+910000000001";
const BEA: &str = "+910000000002";
const CID: &str = "+910000000003";
const WREN: &str = "+910000000005";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const LIGHTNING_INVOICE: &str =
    "lnbc2500u1pvjluezpp5qqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqypq";

const OFFER_TO_WREN: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

const NOT_ACCEPTED_AT_THE_ADDRESS_PROMPT: &str = "\
That was not accepted.
Enter your bitcoin address.
0. Go back";

const PAY_46480: &str = "\
Pay Rs. 46,480 to p2-lot@fixture.
1. I've paid
2. Cancel";

const WREN_S_NOTICE: &str = "Wren marked I've paid on a sale of Rs. 46,480. Check p2-lot@fixture, then confirm the fiat in Open sales.";

/// An open sale as its fiat, its sale allocation, and its destination.
type OpenSale = (u64, u128, Option<String>);

/// The worked P1 of offer.md, in self-custody.
fn wren() -> NewP1 {
    NewP1 {
        signal_number: number(WREN),
        display_name: "Wren".to_owned(),
        nickname: "Wren".to_owned(),
        base_premium: "4%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 46_480.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

fn wren_in_custody() -> NewP1 {
    NewP1 {
        custody_mode: CustodyMode::Custody,
        ..wren()
    }
}

/// The P1C of offer.md, introduced by Wren.
fn cid() -> NewP1 {
    NewP1 {
        signal_number: number(CID),
        display_name: "Cid".to_owned(),
        nickname: "West".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: Some(NewIntroduction {
            referring_p1: number(WREN),
            referral_share: Some("50%".parse().unwrap()),
        }),
        default_trade_amount: 33_520.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn bea() -> NewP1 {
    NewP1 {
        signal_number: number(BEA),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    }
}

/// A third active, onboarded P1, whose offer goes out with the worked ones.
fn ada() -> NewP1 {
    NewP1 {
        signal_number: number(ADA),
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
    }
}

fn a_p1_at_5_percent_with_default_trade_amount_10000() -> NewP1 {
    NewP1 {
        introduction: None,
        default_trade_amount: 10_000.into(),
        ..cid()
    }
}

fn rate_png() -> File {
    File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    }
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

fn offered_lot() -> Recorded {
    Recorded {
        offering: Offering::Offered(Screenshot::try_from(&rate_png()).unwrap()),
        ..worked_lot()
    }
}

fn per_bitcoin(fiat: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat.into()).unwrap()
}

fn number(text: &str) -> SignalNumber {
    text.parse().unwrap()
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

/// The send-offers givens: Wren, Bea deactivated, and Cid, then `others`, each onboarded, and the
/// offered lot with every offer sent.
fn the_offers_sent(folder: &Folder, others: Vec<NewP1>) -> Bb {
    let mut bb = open(folder);
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, bea());
    bb.deactivate_p1(&number(BEA)).unwrap().unwrap();
    add_onboarded(&mut bb, cid());
    for p1 in others {
        add_onboarded(&mut bb, p1);
    }
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends_until(&mut bb, None, Time(30_000));
    bb
}

fn on_the_offer(folder: &Folder, p1: NewP1) -> Bb {
    let mut bb = open(folder);
    add_onboarded(&mut bb, p1);
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends(&mut bb);
    bb
}

/// The accept-an-offer command from `p1`, with `destination` when one is given.
fn accepts(bb: &mut Bb, p1: &str, destination: Option<&str>) {
    let destination = destination.map(|address| address.parse().unwrap());
    bb.accept_offer(&number(p1), destination, Time(0)).unwrap();
}

fn records(bb: &mut Bb, sats: u64, fiat: u64) {
    let sale = ExternalSale {
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), sale).unwrap().unwrap();
}

/// Each lot's open sales.
fn open_sales(bb: &Bb) -> Vec<Vec<OpenSale>> {
    let lots = bb.lots().unwrap();
    let sales = |lot: &bitcoin_buddy::domain::lot::Lot| {
        let open = lot.open_sales().map(|(_, sale)| {
            let destination = sale.custody.destination().map(ToString::to_string);
            (sale.fiat.get(), sale.sats.get(), destination)
        });
        open.collect()
    };
    lots.iter().map(|(_, lot)| sales(lot)).collect()
}

/// Lot 1's reserved fiat, recovered fiat, saleable sats, and state.
fn figures(bb: &Bb) -> (u64, u64, u128, LotState) {
    let (_, lot) = &bb.lots().unwrap()[0];
    (
        lot.reserved_fiat().get(),
        lot.recovered_fiat().get(),
        lot.saleable_sats().get(),
        lot.state(),
    )
}

fn reply(bb: &mut Bb, from: &str, text: &str) -> Option<(String, Option<SendFile>)> {
    let message = Message {
        sender: Sender::Other(number(from)),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &NoSpot).unwrap();
    let sent = answer_sends_with_files(bb, None).into_iter();
    let to_sender = sent.filter(|(to, ..)| to == from);
    to_sender.map(|(_, body, file)| (body, file)).next_back()
}

fn body(bb: &mut Bb, from: &str, text: &str) -> Option<String> {
    reply(bb, from, text).map(|(body, _)| body)
}

fn p2_sends(bb: &mut Bb, text: &str) {
    let message = Message {
        sender: Sender::P2(number(P2)),
        text: Some(text.to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &NoSpot).unwrap();
    answer_sends(bb);
}

#[test]
fn wren_s_acceptance_opens_a_sale_on_the_offered_lot_of_46480_for_560000_sats_reserving_46480_and_the_lot_stays_offered()
 {
    let folder = Folder::fresh();
    let mut bb = the_offers_sent(&folder, vec![]);
    accepts(&mut bb, WREN, Some(ADDRESS));
    assert_eq!(
        (open_sales(&bb), figures(&bb)),
        (
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]],
            (46_480, 0, 506_666, LotState::Offered)
        )
    );
}

#[test]
fn a_second_acceptance_by_wren_opens_no_other_sale() {
    let folder = Folder::fresh();
    let mut bb = the_offers_sent(&folder, vec![]);
    accepts(&mut bb, WREN, Some(ADDRESS));
    accepts(&mut bb, WREN, Some(ADDRESS));
    assert_eq!(
        (open_sales(&bb), figures(&bb).0),
        (
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]],
            46_480
        )
    );
}

#[test]
fn when_cid_accepts_after_wren_reserved_fiat_is_80000_and_the_lot_is_closing() {
    let folder = Folder::fresh();
    let mut bb = the_offers_sent(&folder, vec![]);
    accepts(&mut bb, WREN, Some(ADDRESS));
    accepts(&mut bb, CID, None);
    assert_eq!(
        (open_sales(&bb), figures(&bb)),
        (
            vec![vec![
                (46_480, 560_000, Some(ADDRESS.to_owned())),
                (33_520, 400_000, None)
            ]],
            (80_000, 0, 106_666, LotState::Closing)
        )
    );
}

#[test]
fn with_both_worked_offers_accepted_and_the_lot_closing_a_further_acceptance_opens_no_sale() {
    let folder = Folder::fresh();
    let mut bb = the_offers_sent(&folder, vec![ada()]);
    accepts(&mut bb, WREN, Some(ADDRESS));
    accepts(&mut bb, CID, None);
    accepts(&mut bb, ADA, None);
    assert_eq!(
        (open_sales(&bb)[0].len(), figures(&bb)),
        (2, (80_000, 0, 106_666, LotState::Closing))
    );
}

#[test]
fn after_an_external_sale_of_1000000_sats_for_40000_fiat_wren_s_acceptance_opens_no_sale_and_recovered_fiat_stays_40000()
 {
    let folder = Folder::fresh();
    let mut bb = the_offers_sent(&folder, vec![]);
    records(&mut bb, 1_000_000, 40_000);
    accepts(&mut bb, WREN, Some(ADDRESS));
    assert_eq!(
        (open_sales(&bb), figures(&bb)),
        (vec![vec![]], (0, 40_000, 66_666, LotState::Offered))
    );
}

#[test]
fn with_wren_s_open_sale_of_46480_on_another_open_lot_her_acceptance_opens_no_sale_on_the_offered_lot()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    add_onboarded(&mut bb, wren());
    add_onboarded(&mut bb, cid());
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let request = Request::Fiat(46_480.into());
    let destination = Some(ADDRESS.parse().unwrap());
    bb.open_sale(&number(WREN), request, destination, Time(0), &oracle)
        .unwrap()
        .unwrap();
    answer_sends_until(&mut bb, None, Time(15_000));
    accepts(&mut bb, WREN, Some(ADDRESS));
    let reserved: Vec<_> = bb
        .lots()
        .unwrap()
        .iter()
        .map(|(_, lot)| lot.reserved_fiat().get())
        .collect();
    assert_eq!(
        (open_sales(&bb), reserved),
        (
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))], vec![]],
            vec![46_480, 0]
        )
    );
}

#[test]
fn after_an_external_sale_leaves_119047_saleable_sats_the_offer_of_119047_sats_for_10000_opens_and_saleable_sats_are_0()
 {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, a_p1_at_5_percent_with_default_trade_amount_10000());
    records(&mut bb, 947_619, 40_000);
    let before = figures(&bb);
    accepts(&mut bb, CID, None);
    assert_eq!(
        (before, open_sales(&bb), figures(&bb)),
        (
            (0, 40_000, 119_047, LotState::Offered),
            vec![vec![(10_000, 119_047, None)]],
            (10_000, 40_000, 0, LotState::Offered)
        )
    );
}

#[test]
fn one_on_wren_s_offer_prompts_for_one_mainnet_address_and_reserves_nothing() {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren());
    assert_eq!(
        (reply(&mut bb, WREN, "1"), figures(&bb).0),
        (Some((ADDRESS_PROMPT.to_owned(), None)), 0)
    );
}

#[test]
fn the_address_prompt_accepts_bc1qxy2_which_opens_the_sale_of_46480_for_560000_sats_with_that_destination_and_shows_its_pay_screen()
 {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren());
    body(&mut bb, WREN, "1");
    assert_eq!(
        (body(&mut bb, WREN, ADDRESS), open_sales(&bb), figures(&bb)),
        (
            Some(PAY_46480.to_owned()),
            vec![vec![(46_480, 560_000, Some(ADDRESS.to_owned()))]],
            (46_480, 0, 506_666, LotState::Offered)
        )
    );
}

#[test]
fn a_lightning_invoice_at_the_address_prompt_repeats_it_with_that_was_not_accepted_and_opens_no_sale()
 {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren());
    body(&mut bb, WREN, "1");
    assert_eq!(
        (body(&mut bb, WREN, LIGHTNING_INVOICE), open_sales(&bb)),
        (
            Some(NOT_ACCEPTED_AT_THE_ADDRESS_PROMPT.to_owned()),
            vec![vec![]]
        )
    );
}

#[test]
fn in_custody_one_on_the_offer_opens_the_sale_with_no_destination_and_shows_the_pay_screen_of_46480_to_p2_lot_at_fixture()
 {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren_in_custody());
    assert_eq!(
        (body(&mut bb, WREN, "1"), open_sales(&bb)),
        (
            Some(PAY_46480.to_owned()),
            vec![vec![(46_480, 560_000, None)]]
        )
    );
}

#[test]
fn i_ve_paid_on_the_pay_screen_of_the_accepted_offer_tells_p2_and_the_sale_stays_open() {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren_in_custody());
    p2_sends(&mut bb, "menu");
    body(&mut bb, WREN, "1");
    let message = Message {
        sender: Sender::Other(number(WREN)),
        text: Some("1".to_owned()),
        files: vec![],
    };
    bb.receive(&message, Time(0), &NoSpot).unwrap();
    let sent = answer_sends_with_files(&mut bb, None).into_iter();
    let to_p2: Vec<_> = sent
        .filter(|(to, ..)| to == P2)
        .map(|(_, body, _)| body)
        .collect();
    assert_eq!(
        (to_p2, open_sales(&bb), figures(&bb).0),
        (
            vec![WREN_S_NOTICE.to_owned()],
            vec![vec![(46_480, 560_000, None)]],
            46_480
        )
    );
}

#[test]
fn zero_on_the_address_prompt_returns_to_the_offer_with_rate_png_and_reserves_nothing() {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren());
    body(&mut bb, WREN, "1");
    assert_eq!(
        (reply(&mut bb, WREN, "0"), figures(&bb).0),
        (
            Some((OFFER_TO_WREN.to_owned(), Some(SendFile::Held(rate_png())))),
            0
        )
    );
}

#[test]
fn after_an_external_sale_of_1000000_sats_for_40000_fiat_one_on_the_offer_says_the_fiat_or_the_sats_do_not_fit_above_it_and_the_offer_stays()
 {
    let folder = Folder::fresh();
    let mut bb = on_the_offer(&folder, wren());
    records(&mut bb, 1_000_000, 40_000);
    assert_eq!(
        (
            body(&mut bb, WREN, "1"),
            body(&mut bb, WREN, "9"),
            open_sales(&bb),
            figures(&bb)
        ),
        (
            Some(format!("The fiat or the sats do not fit.\n{OFFER_TO_WREN}")),
            Some(OFFER_TO_WREN.to_owned()),
            vec![vec![]],
            (0, 40_000, 66_666, LotState::Offered)
        )
    );
}
