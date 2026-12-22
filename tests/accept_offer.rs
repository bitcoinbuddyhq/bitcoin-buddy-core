mod onboarded;
mod sends;
mod support;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{AcceptanceOutcome, Bb, Request};
use bitcoin_buddy::dev::{FakeClock, FixedSpot};
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotEvent, LotId, LotState, NoAcceptance, Offering, Recorded,
    SaleState, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{File, Message, NewIntroduction, NewP1, SendFile, Sender};
use onboarded::add_onboarded;
use sends::{
    answer_sends, answer_sends_until, answer_sends_with_files, answer_sends_with_recipients,
};
use support::Folder;

const P2: &str = "+910000000000";
const WREN: &str = "+910000000005";
const CID: &str = "+910000000003";
const BEA: &str = "+910000000002";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const LIGHTNING_INVOICE: &str =
    "lnbc2500u1pvjluezpp5qqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqypq";
const TWENTY_FOUR_HOURS: Time = Time(24 * 60 * 60 * 1_000);

const OFFER_TO_WREN: &str = "\
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

const PAY_46480: &str = "\
Pay Rs. 46,480 to p2-lot@fixture.
1. I've paid
2. Cancel";

const PAY_33520: &str = "\
Pay Rs. 33,520 to p2-lot@fixture.
1. I've paid
2. Cancel";

const WREN_S_NOTICE: &str = "Wren marked I've paid on a sale of Rs. 46,480. Check p2-lot@fixture, then confirm the fiat in Open sales.";

type Reply = (String, Option<SendFile>);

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

fn wren_in_custody() -> NewP1 {
    NewP1 {
        custody_mode: CustodyMode::Custody,
        ..wren()
    }
}

/// The P1C of offer.md.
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

fn a_p1_at_5_percent_with_default_trade_amount_10000() -> NewP1 {
    NewP1 {
        introduction: None,
        default_trade_amount: 10_000.into(),
        ..cid()
    }
}

fn bea() -> NewP1 {
    NewP1 {
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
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
        acquisition_price: spot(7_500_000),
        purchase_cost: 80_000.into(),
        base_price: spot(8_000_000),
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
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

fn spot(fiat_per_bitcoin: u64) -> FiatPerBitcoin {
    FiatPerBitcoin::per_bitcoin(fiat_per_bitcoin.into()).unwrap()
}

fn open(folder: &Folder) -> Bb {
    Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap()
}

fn on_their_offers(folder: &Folder, p1s: impl IntoIterator<Item = NewP1>) -> Bb {
    let mut bb = open(folder);
    for p1 in p1s {
        add_onboarded(&mut bb, p1);
    }
    record_the_offered_lot_and_answer_its_offers(&mut bb);
    bb
}

fn record_the_offered_lot_and_answer_its_offers(bb: &mut Bb) {
    bb.record_lot(offered_lot(), Time(0)).unwrap();
    answer_sends_until(bb, None, Time(30_000));
}

fn at_the_address_prompt(folder: &Folder) -> Bb {
    let mut bb = on_their_offers(folder, [wren()]);
    reply_to(&mut bb, WREN, "1");
    bb
}

fn sells_externally(bb: &mut Bb, sats: u64, fiat: u64) {
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: fiat.into(),
        sats: sats.into(),
        send: Sending::Later,
        note: None,
    };
    bb.record_external_sale(LotId(1), sale, Time(0))
        .unwrap()
        .unwrap();
}

fn closes_at_a_loss(bb: &mut Bb) {
    sells_externally(bb, 946_416, 59_151);
    sells_externally(bb, 120_250, 4_810);
}

fn accepts(bb: &mut Bb, p1: &str) -> Option<AcceptanceOutcome> {
    accepts_at(bb, p1, Time(0))
}

fn accepts_at(bb: &mut Bb, p1: &str, now: Time) -> Option<AcceptanceOutcome> {
    let address = Some(ADDRESS.parse().unwrap());
    bb.accept_offer(&p1.parse().unwrap(), None, address, now)
        .unwrap()
}

fn opens_a_sale_of_46480(bb: &mut Bb, p1: &str) {
    let request = Request::Fiat(46_480.into());
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    let destination = Some(ADDRESS.parse().unwrap());
    bb.open_sale(&p1.parse().unwrap(), request, destination, Time(0), &oracle)
        .unwrap()
        .unwrap();
}

fn reply_to(bb: &mut Bb, p1: &str, text: &str) -> Option<Reply> {
    reply_at(bb, p1, text, Time(0))
}

fn reply_at(bb: &mut Bb, p1: &str, text: &str, now: Time) -> Option<Reply> {
    bb.receive(&message(other(p1), text), &FakeClock::new(now), &NoSpot)
        .unwrap();
    let sent = answer_sends_with_files(bb, None).into_iter();
    let to_p1 = sent.filter(|(to, ..)| to == p1);
    to_p1.map(|(_, body, file)| (body, file)).next_back()
}

fn other(number: &str) -> Sender {
    Sender::Other(number.parse().unwrap())
}

fn message(sender: Sender, text: &str) -> Message {
    Message {
        sender,
        text: Some(text.to_owned()),
        files: vec![],
    }
}

fn text(body: &str) -> Reply {
    (body.to_owned(), None)
}

fn with_rate_png(body: &str) -> Reply {
    (body.to_owned(), Some(SendFile::Held(rate_png())))
}

fn above_wren_s_offer(line: &str) -> Reply {
    with_rate_png(&format!("{line}\n{OFFER_TO_WREN}"))
}

fn the_open_sale(bb: &Bb) -> Option<SaleRef> {
    let lots = bb.lots().unwrap();
    let mut open = lots.iter().flat_map(|(lot, recorded)| {
        let sales = recorded.open_sales();
        sales.map(|(sale, _)| SaleRef { lot: *lot, sale })
    });
    open.next()
}

fn open_sales(bb: &Bb) -> Vec<Vec<(u64, u128, Option<String>)>> {
    let lots = bb.lots().unwrap();
    let sales = lots.iter().map(|(_, lot)| {
        let open = lot.open_sales().map(|(_, sale)| {
            let destination = sale.custody.destination().map(ToString::to_string);
            (sale.fiat.get(), sale.sats.get(), destination)
        });
        open.collect()
    });
    sales.collect()
}

fn wren_s_sale(destination: Option<&str>) -> Vec<Vec<(u64, u128, Option<String>)>> {
    vec![vec![(46_480, 560_000, destination.map(str::to_owned))]]
}

fn recovered_reserved_and_state(bb: &Bb) -> Vec<(u64, u64, LotState)> {
    let lots = bb.lots().unwrap();
    let figures = lots.iter().map(|(_, lot)| {
        let (recovered, reserved) = (lot.recovered_fiat(), lot.reserved_fiat());
        (recovered.get(), reserved.get(), lot.state())
    });
    figures.collect()
}

fn saleable_sats(bb: &Bb) -> Vec<u128> {
    let lots = bb.lots().unwrap();
    let saleable = lots.iter().map(|(_, lot)| lot.saleable_sats().get());
    saleable.collect()
}

#[test]
fn wren_s_acceptance_opens_a_sale_of_46480_for_560000_sats_to_her_address_and_the_lot_stays_offered()
 {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    let outcome = accepts(&mut bb, WREN);
    assert_eq!(
        (outcome, open_sales(&bb), recovered_reserved_and_state(&bb)),
        (
            the_open_sale(&bb).map(AcceptanceOutcome::Opened),
            wren_s_sale(Some(ADDRESS)),
            vec![(0, 46_480, LotState::Offered)]
        )
    );
}

#[test]
fn a_second_acceptance_by_wren_opens_no_other_sale() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    accepts(&mut bb, WREN);
    let second = accepts(&mut bb, WREN);
    assert_eq!(
        (second, open_sales(&bb)),
        (
            the_open_sale(&bb).map(AcceptanceOutcome::HasOpenSale),
            wren_s_sale(Some(ADDRESS))
        )
    );
}

#[test]
fn once_wren_and_cid_accept_reserved_fiat_is_80000_and_the_lot_is_closing() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren(), cid()]);
    accepts(&mut bb, WREN);
    accepts(&mut bb, CID);
    assert_eq!(
        recovered_reserved_and_state(&bb),
        [(0, 80_000, LotState::Closing)]
    );
}

#[test]
fn on_the_closing_lot_a_further_acceptance_by_bea_opens_no_sale() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren(), cid(), bea()]);
    accepts(&mut bb, WREN);
    accepts(&mut bb, CID);
    let further = accepts(&mut bb, BEA);
    assert_eq!(
        (further, recovered_reserved_and_state(&bb)),
        (
            Some(AcceptanceOutcome::NoSale(NoAcceptance::DoesNotFit)),
            vec![(0, 80_000, LotState::Closing)]
        )
    );
}

#[test]
fn after_an_external_sale_of_1000000_sats_for_40000_wren_s_acceptance_opens_no_sale_and_recovered_fiat_stays_40000()
 {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    sells_externally(&mut bb, 1_000_000, 40_000);
    let outcome = accepts(&mut bb, WREN);
    assert_eq!(
        (
            outcome,
            saleable_sats(&bb),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(AcceptanceOutcome::NoSale(NoAcceptance::DoesNotFit)),
            vec![66_666],
            vec![(40_000, 0, LotState::Offered)]
        )
    );
}

#[test]
fn with_wren_s_open_sale_of_46480_on_another_lot_her_acceptance_opens_no_sale_and_reserved_fiat_stays_46480_and_0()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    add_onboarded(&mut bb, wren());
    opens_a_sale_of_46480(&mut bb, WREN);
    record_the_offered_lot_and_answer_its_offers(&mut bb);
    let outcome = accepts(&mut bb, WREN);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (
            the_open_sale(&bb).map(AcceptanceOutcome::HasOpenSale),
            vec![(0, 46_480, LotState::Open), (0, 0, LotState::Offered)]
        )
    );
}

#[test]
fn with_119047_saleable_sats_left_an_offer_of_10000_for_119047_sats_opens_its_sale_and_leaves_0_saleable_sats()
 {
    let folder = Folder::fresh();
    let p1 = a_p1_at_5_percent_with_default_trade_amount_10000();
    let mut bb = on_their_offers(&folder, [p1]);
    sells_externally(&mut bb, 947_619, 40_000);
    let before = (saleable_sats(&bb), recovered_reserved_and_state(&bb));
    accepts(&mut bb, CID);
    assert_eq!(
        (
            before,
            open_sales(&bb),
            saleable_sats(&bb),
            recovered_reserved_and_state(&bb)
        ),
        (
            (vec![119_047], vec![(40_000, 0, LotState::Offered)]),
            vec![vec![(10_000, 119_047, None)]],
            vec![0],
            vec![(40_000, 10_000, LotState::Offered)]
        )
    );
}

#[test]
fn after_back_on_her_offer_wren_s_acceptance_opens_no_sale() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    reply_to(&mut bb, WREN, "0");
    let outcome = accepts(&mut bb, WREN);
    assert_eq!(
        (outcome, open_sales(&bb)),
        (Some(AcceptanceOutcome::NoOffer), vec![vec![]])
    );
}

#[test]
fn an_acceptance_24_hours_after_the_lot_was_offered_opens_no_sale_because_the_offer_has_expired() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    let outcome = accepts_at(&mut bb, WREN, TWENTY_FOUR_HOURS);
    assert_eq!(
        (outcome, open_sales(&bb)),
        (
            Some(AcceptanceOutcome::NoSale(NoAcceptance::OfferExpired)),
            vec![vec![]]
        )
    );
}

#[test]
fn once_the_lot_ledger_has_the_offer_expiry_an_acceptance_opens_no_sale_because_the_offer_has_expired()
 {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    let mut file = Database::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    file.append(LotId(1), TWENTY_FOUR_HOURS, LotEvent::OfferExpiry)
        .unwrap();
    drop(file);
    let outcome = accepts_at(&mut bb, WREN, TWENTY_FOUR_HOURS);
    assert_eq!(
        (outcome, open_sales(&bb)),
        (
            Some(AcceptanceOutcome::NoSale(NoAcceptance::OfferExpired)),
            vec![vec![]]
        )
    );
}

#[test]
fn on_the_lot_closed_at_a_loss_an_acceptance_opens_no_sale_because_the_lot_is_closed_at_a_loss() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    closes_at_a_loss(&mut bb);
    let outcome = accepts(&mut bb, WREN);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (
            Some(AcceptanceOutcome::NoSale(NoAcceptance::ClosedAtLoss)),
            vec![(63_961, 0, LotState::ClosedAtLoss)]
        )
    );
}

#[test]
fn on_the_lot_closed_at_a_loss_an_acceptance_after_24_hours_opens_no_sale_because_the_offer_has_expired()
 {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    closes_at_a_loss(&mut bb);
    assert_eq!(
        accepts_at(&mut bb, WREN, TWENTY_FOUR_HOURS),
        Some(AcceptanceOutcome::NoSale(NoAcceptance::OfferExpired))
    );
}

#[test]
fn a_bitcoin_address_at_the_offer_s_address_prompt_opens_the_sale_to_it_and_shows_the_pay_screen() {
    let folder = Folder::fresh();
    let mut bb = at_the_address_prompt(&folder);
    let reply = reply_to(&mut bb, WREN, ADDRESS);
    assert_eq!(
        (reply, open_sales(&bb), recovered_reserved_and_state(&bb)),
        (
            Some(text(PAY_46480)),
            wren_s_sale(Some(ADDRESS)),
            vec![(0, 46_480, LotState::Offered)]
        )
    );
}

#[test]
fn a_lightning_invoice_at_the_offer_s_address_prompt_is_refused_and_the_prompt_repeats() {
    let folder = Folder::fresh();
    let mut bb = at_the_address_prompt(&folder);
    let reply = reply_to(&mut bb, WREN, LIGHTNING_INVOICE);
    assert_eq!(
        (reply, open_sales(&bb)),
        (
            Some(text(&format!("That was not accepted.\n{ADDRESS_PROMPT}"))),
            vec![vec![]]
        )
    );
}

#[test]
fn in_custody_one_on_the_offer_opens_the_sale_with_no_destination_and_shows_the_pay_screen() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren_in_custody()]);
    let reply = reply_to(&mut bb, WREN, "1");
    assert_eq!(
        (reply, open_sales(&bb)),
        (Some(text(PAY_46480)), wren_s_sale(None))
    );
}

#[test]
fn i_ve_paid_after_wren_accepts_her_offer_tells_p2_and_the_sale_stays_open() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren_in_custody()]);
    let menu = message(Sender::P2(P2.parse().unwrap()), "menu");
    bb.receive(&menu, &FakeClock::new(Time(0)), &NoSpot)
        .unwrap();
    answer_sends(&mut bb);
    reply_to(&mut bb, WREN, "1");
    bb.receive(
        &message(other(WREN), "1"),
        &FakeClock::new(Time(0)),
        &NoSpot,
    )
    .unwrap();
    let mut sent = answer_sends_with_recipients(&mut bb);
    sent.retain(|(to, _)| to == P2);
    let (_, lot) = &bb.lots().unwrap()[0];
    let states: Vec<_> = lot
        .open_sales()
        .map(|(id, _)| lot.sale_state(id).unwrap())
        .collect();
    assert_eq!(
        (sent, states),
        (
            vec![(P2.to_owned(), WREN_S_NOTICE.to_owned())],
            vec![SaleState::Open { marked_paid: true }]
        )
    );
}

#[test]
fn zero_on_the_offer_s_address_prompt_shows_the_offer_with_rate_png_and_reserves_nothing() {
    let folder = Folder::fresh();
    let mut bb = at_the_address_prompt(&folder);
    assert_eq!(
        (
            reply_to(&mut bb, WREN, "0"),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(with_rate_png(OFFER_TO_WREN)),
            vec![(0, 0, LotState::Offered)]
        )
    );
}

#[test]
fn after_an_external_sale_of_1000000_sats_for_40000_one_on_the_offer_says_it_does_not_fit_and_the_offer_stays()
 {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    sells_externally(&mut bb, 1_000_000, 40_000);
    assert_eq!(
        (
            reply_to(&mut bb, WREN, "1"),
            reply_to(&mut bb, WREN, "9"),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(above_wren_s_offer("The fiat or the sats do not fit.")),
            Some(with_rate_png(OFFER_TO_WREN)),
            vec![(40_000, 0, LotState::Offered)]
        )
    );
}

#[test]
fn after_an_external_sale_of_1000000_sats_for_40000_an_address_at_the_offer_s_address_prompt_gets_that_same_reply_and_the_offer_stays()
 {
    let folder = Folder::fresh();
    let mut bb = at_the_address_prompt(&folder);
    sells_externally(&mut bb, 1_000_000, 40_000);
    assert_eq!(
        (
            reply_to(&mut bb, WREN, ADDRESS),
            reply_to(&mut bb, WREN, "9"),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(above_wren_s_offer("The fiat or the sats do not fit.")),
            Some(with_rate_png(OFFER_TO_WREN)),
            vec![(40_000, 0, LotState::Offered)]
        )
    );
}

#[test]
fn one_on_the_offer_24_hours_after_the_lot_was_offered_says_it_has_expired_above_the_offer_and_the_offer_stays()
 {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    assert_eq!(
        (
            reply_at(&mut bb, WREN, "1", TWENTY_FOUR_HOURS),
            reply_at(&mut bb, WREN, "9", TWENTY_FOUR_HOURS),
            open_sales(&bb)
        ),
        (
            Some(above_wren_s_offer("The offer has expired.")),
            Some(with_rate_png(OFFER_TO_WREN)),
            vec![vec![]]
        )
    );
}

#[test]
fn one_on_the_offer_of_the_lot_closed_at_a_loss_says_so_above_the_offer_and_the_offer_stays() {
    let folder = Folder::fresh();
    let mut bb = on_their_offers(&folder, [wren()]);
    closes_at_a_loss(&mut bb);
    assert_eq!(
        (
            reply_to(&mut bb, WREN, "1"),
            reply_to(&mut bb, WREN, "9"),
            open_sales(&bb),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(above_wren_s_offer("The lot is closed at a loss.")),
            Some(with_rate_png(OFFER_TO_WREN)),
            vec![vec![]],
            vec![(63_961, 0, LotState::ClosedAtLoss)]
        )
    );
}

#[test]
fn a_sale_of_46480_on_another_lot_drops_wren_s_offer_at_its_address_prompt_and_her_address_gets_no_reply()
 {
    let folder = Folder::fresh();
    let mut bb = open(&folder);
    bb.record_lot(worked_lot(), Time(0)).unwrap();
    add_onboarded(&mut bb, wren());
    record_the_offered_lot_and_answer_its_offers(&mut bb);
    let prompt = reply_to(&mut bb, WREN, "1");
    opens_a_sale_of_46480(&mut bb, WREN);
    assert_eq!(
        (
            prompt,
            reply_to(&mut bb, WREN, ADDRESS),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(text(ADDRESS_PROMPT)),
            None,
            vec![(0, 46_480, LotState::Open), (0, 0, LotState::Offered)]
        )
    );
}

fn with_two_offered_lots_after_wren_names_2500(folder: &Folder) -> Bb {
    let mut bb = on_their_offers(folder, [wren(), cid()]);
    record_the_offered_lot_and_answer_its_offers(&mut bb);
    let oracle = FixedSpot::new(Some(spot(8_000_000)));
    for text in ["trade", "1", "5", "2500"] {
        bb.receive(
            &message(other(WREN), text),
            &FakeClock::new(Time(0)),
            &oracle,
        )
        .unwrap();
        answer_sends(&mut bb);
    }
    bb
}

#[test]
fn with_two_offered_lots_after_wren_names_2500_her_acceptance_opens_no_sale_on_either_lot() {
    let folder = Folder::fresh();
    let mut bb = with_two_offered_lots_after_wren_names_2500(&folder);
    let outcome = accepts(&mut bb, WREN);
    assert_eq!(
        (outcome, recovered_reserved_and_state(&bb)),
        (
            Some(AcceptanceOutcome::NoOffer),
            vec![(0, 0, LotState::Offered), (0, 0, LotState::Offered)]
        )
    );
}

#[test]
fn with_two_offered_lots_after_wren_names_2500_cid_s_offer_on_the_newer_lot_still_accepts() {
    let folder = Folder::fresh();
    let mut bb = with_two_offered_lots_after_wren_names_2500(&folder);
    assert_eq!(
        (
            reply_to(&mut bb, CID, "1"),
            recovered_reserved_and_state(&bb)
        ),
        (
            Some(text(PAY_33520)),
            vec![(0, 0, LotState::Offered), (0, 33_520, LotState::Offered)]
        )
    );
}
