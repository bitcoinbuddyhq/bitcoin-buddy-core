#[expect(dead_code, reason = "these cases run with the Electrum plugin off")]
mod case_desk;
mod onboarded;
mod sends;
mod support;

use std::convert::Infallible;
use std::error::Error;
use std::time::Duration;

use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::application::{AcceptanceOutcome, Bb};
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeClock, FakeSignalCli};
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotEvent, LotId, LotState, NoAcceptance, SaleState, Sending, Time,
};
use bitcoin_buddy::domain::{File, NewP1, SendFile, SignalNumber};
use case_desk::{Desk, P2, WREN};
use onboarded::add_onboarded;
use sends::{answer_sends_until, answer_sends_with_files};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

const CID: &str = "+910000000012";
const BEA: &str = "+910000000002";
const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const RATE_PNG_ID: &str = "9bd8f2c1.png";

const WAIT: Duration = Duration::from_secs(4);
const QUIET: Duration = Duration::from_secs(2);
const MINUTE: Duration = Duration::from_secs(60);

const ADDRESS_PROMPT: &str = "\
Enter your bitcoin address.
0. Go back";

const EXPIRED_ABOVE_WREN_S_OFFER: &str = "\
The offer has expired.
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin
1. Accept
0. Back";

const EXPIRED: Option<AcceptanceOutcome> =
    Some(AcceptanceOutcome::NoSale(NoAcceptance::OfferExpired));

type Reply = (String, Option<SendFile>);

const fn hours(hours: i64) -> Time {
    Time(hours * 60 * 60 * 1_000)
}

fn after(given: &str, acts: &[&str]) -> Desk {
    let mut desk = Desk::at(given);
    desk.runs(acts);
    desk
}

fn on_their_offers(acts: &[&str]) -> Desk {
    let mut desk = after("offered", &["release_p1c_offer"]);
    desk.runs(acts);
    desk
}

fn with_bea_on_her_offer(acts: &[&str]) -> Desk {
    let mut desk = after("desk", &["add_p1", "add_p1c"]);
    let bea = NewP1 {
        signal_number: BEA.parse().unwrap(),
        display_name: "Bea".to_owned(),
        nickname: "East".to_owned(),
        base_premium: "5%".parse().unwrap(),
        introduction: None,
        default_trade_amount: 5_000.into(),
        custody_mode: CustodyMode::SelfCustody,
    };
    add_onboarded(&mut desk.bb, bea);
    desk.runs(&["record_offered_lot"]);
    answer_sends_until(&mut desk.bb, None, Time(30_000));
    desk.runs(acts);
    desk
}

fn locked_after_send_later_of_1000000_sats() -> Desk {
    let mut desk = on_their_offers(&[]);
    let sale = ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 80_000.into(),
        sats: 1_000_000.into(),
        send: Sending::Later,
        note: None,
    };
    let recorded = desk.bb.record_external_sale(LotId(1), sale, desk.now);
    recorded.unwrap().unwrap();
    desk.runs(&[
        "give_reserve_address",
        "custody_reserve_payout",
        "acknowledge_custody_reserve_payout",
    ]);
    desk
}

impl Desk {
    fn state_and_recovered_and_reserved_fiat(&self) -> (LotState, u64, u64) {
        let lot = self.lot();
        let (recovered, reserved) = (lot.recovered_fiat(), lot.reserved_fiat());
        (lot.state(), recovered.get(), reserved.get())
    }

    fn offer_expiries(&self) -> usize {
        let events = self.lot_events().into_iter();
        let expiries = events.filter(|(.., event)| *event == LotEvent::OfferExpiry);
        expiries.count()
    }

    fn accepts(&mut self, p1: &str) -> Option<AcceptanceOutcome> {
        let (p1, address) = (p1.parse().unwrap(), ADDRESS.parse().ok());
        self.bb.accept_offer(&p1, None, address, self.now).unwrap()
    }

    fn reply_to_wren(&mut self, text: &str) -> Option<Reply> {
        self.receive(WREN, text);
        let sent = answer_sends_with_files(&mut self.bb, None).into_iter();
        let to_wren = sent.filter(|(to, ..)| to == WREN);
        to_wren.map(|(_, body, file)| (body, file)).next_back()
    }
}

fn expired_above_wren_s_offer() -> Reply {
    let rate_png = File {
        id: RATE_PNG_ID.to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    let file = Some(SendFile::Held(rate_png));
    (EXPIRED_ABOVE_WREN_S_OFFER.to_owned(), file)
}

#[test]
fn with_no_acceptance_the_offers_expire_24_hours_after_the_lot_was_offered_and_the_lot_is_open() {
    let mut desk = on_their_offers(&[]);
    let expired = desk.records("offer_expiry");
    assert_eq!(
        (expired, desk.state_and_recovered_and_reserved_fiat()),
        (true, (LotState::Open, 0, 0))
    );
}

#[test]
fn after_the_offers_expire_wren_s_acceptance_opens_no_sale() {
    let mut desk = on_their_offers(&["offer_expiry"]);
    let outcome = desk.accepts(WREN);
    assert_eq!(
        (outcome, desk.state_and_recovered_and_reserved_fiat()),
        (EXPIRED, (LotState::Open, 0, 0))
    );
}

#[test]
fn an_hour_before_the_24_hours_end_the_clock_expires_no_offer() {
    let mut desk = on_their_offers(&[]);
    let expired = desk.records("early_offer_expiry");
    assert_eq!((expired, desk.lot().state()), (false, LotState::Offered));
}

#[test]
fn a_second_offer_expiry_command_records_nothing() {
    let mut desk = on_their_offers(&["offer_expiry"]);
    let expired_again = desk.records("offer_expiry");
    assert_eq!((expired_again, desk.offer_expiries()), (false, 1));
}

#[test]
fn of_lots_offered_an_hour_apart_the_offers_of_the_first_expire_and_the_next_offer_expiry_due_is_the_second_s()
 {
    let mut desk = on_their_offers(&[]);
    let second = desk.lot().recorded().clone();
    desk.bb.record_lot(second, hours(1)).unwrap().unwrap();
    let next = desk.bb.offer_expiry_due(hours(24)).unwrap();
    let lots = desk.bb.lots().unwrap();
    let states: Vec<_> = lots.iter().map(|(_, lot)| lot.state()).collect();
    assert_eq!(
        (next, states),
        (Some(hours(25)), vec![LotState::Open, LotState::Offered])
    );
}

#[test]
fn the_offers_of_each_of_two_lots_offered_24_hours_ago_expire() {
    let mut desk = on_their_offers(&[]);
    let second = desk.lot().recorded().clone();
    desk.bb.record_lot(second, hours(0)).unwrap().unwrap();
    let next = desk.bb.offer_expiry_due(hours(24)).unwrap();
    let lots = desk.bb.lots().unwrap();
    let states: Vec<_> = lots.iter().map(|(_, lot)| lot.state()).collect();
    assert_eq!((next, states), (None, vec![LotState::Open; 2]));
}

#[test]
fn with_wren_s_offer_accepted_the_offer_expiry_leaves_her_sale_open_with_reserved_fiat_46480_and_the_lot_open()
 {
    let mut desk = Desk::at("p1_offer_accepted");
    let expired = desk.records("offer_expiry");
    let (reads, expected) = desk.reads("p1_offer_accepted_offer_expired");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn with_wren_s_offer_accepted_cid_s_acceptance_after_the_offer_expiry_opens_no_sale() {
    let mut desk = Desk::at("p1_offer_accepted_offer_expired");
    let outcome = desk.accepts(CID);
    let (reads, expected) = desk.reads("p1_offer_accepted_offer_expired");
    assert_eq!((outcome, reads), (EXPIRED, expected));
}

#[test]
fn with_both_offers_accepted_the_offer_expiry_leaves_the_lot_closing_with_reserved_fiat_80000_and_its_acquisition_fee()
 {
    let mut desk = Desk::at("both_offers_accepted_with_fee");
    let expired = desk.records("offer_expiry");
    let (reads, expected) = desk.reads("offer_window_ended_closing");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn with_both_offers_accepted_a_further_acceptance_by_bea_after_the_offer_expiry_opens_no_sale() {
    let mut desk = with_bea_on_her_offer(&["accept_p1_offer", "accept_p1c_offer", "offer_expiry"]);
    let outcome = desk.accepts(BEA);
    assert_eq!(
        (outcome, desk.state_and_recovered_and_reserved_fiat()),
        (EXPIRED, (LotState::Closing, 0, 80_000))
    );
}

#[test]
fn after_wren_s_sale_is_cancelled_the_offer_expiry_leaves_recovered_fiat_0_and_the_lot_open() {
    let mut desk = Desk::at("offered_p1_cancelled");
    let expired = desk.records("offer_expiry");
    let (reads, expected) = desk.reads("offered_p1_cancelled_offer_expired");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn after_wren_s_sale_is_cancelled_an_acceptance_by_bea_after_the_offer_expiry_opens_no_sale() {
    let mut desk = with_bea_on_her_offer(&[
        "accept_p1_offer",
        "accept_p1c_offer",
        "enter_acquisition_fee",
        "cancel_p1_offer_sale",
        "offer_expiry",
    ]);
    let outcome = desk.accepts(BEA);
    assert_eq!(
        (outcome, desk.state_and_recovered_and_reserved_fiat()),
        (EXPIRED, (LotState::Open, 0, 33_520))
    );
}

#[test]
fn a_sale_opened_when_the_lot_was_offered_is_not_released_by_the_offer_expiry_and_the_lot_stays_closing()
 {
    let mut desk = Desk::at("offered_sale_at_offering_closing");
    let expired = desk.records("offer_expiry");
    assert_eq!(
        (
            expired,
            desk.state_of("accept_p1_offer_at_offering"),
            desk.state_and_recovered_and_reserved_fiat()
        ),
        (
            true,
            SaleState::Open { marked_paid: false },
            (LotState::Closing, 33_520, 46_480)
        )
    );
}

#[test]
fn after_i_ve_paid_the_offer_expiry_leaves_that_sale_open_and_the_lot_closing() {
    let mut desk = Desk::at("offered_sale_at_offering_closing");
    let marked = desk.bb.mark_paid(&WREN.parse().unwrap(), desk.now);
    marked.unwrap().unwrap();
    let expired = desk.records("offer_expiry");
    assert_eq!(
        (
            expired,
            desk.state_of("accept_p1_offer_at_offering"),
            desk.state_and_recovered_and_reserved_fiat()
        ),
        (
            true,
            SaleState::Open { marked_paid: true },
            (LotState::Closing, 33_520, 46_480)
        )
    );
}

#[test]
fn with_both_receipts_confirmed_the_offer_expiry_leaves_the_lot_settlement_pending() {
    let mut desk = Desk::at("both_offers_accepted");
    for sale in ["accept_p1_offer", "accept_p1c_offer"] {
        desk.confirms(sale).unwrap();
    }
    let expired = desk.records("offer_expiry");
    assert_eq!(
        (expired, desk.state_and_recovered_and_reserved_fiat()),
        (true, (LotState::SettlementPending, 80_000, 0))
    );
}

#[test]
fn after_an_external_sale_of_1000000_sats_for_80000_the_offers_expire_and_the_lot_stays_settlement_pending()
 {
    let mut desk = Desk::at("send_now_recovered");
    let expired = desk.records("offer_expiry");
    let (reads, expected) = desk.reads("send_now_recovered");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn on_that_settlement_pending_lot_wren_s_acceptance_after_the_offer_expiry_opens_no_sale() {
    let mut desk = on_their_offers(&["send_now_whole", "offer_expiry"]);
    let outcome = desk.accepts(WREN);
    assert_eq!(
        (outcome, desk.state_and_recovered_and_reserved_fiat()),
        (EXPIRED, (LotState::SettlementPending, 80_000, 0))
    );
}

#[test]
fn the_offers_on_the_lot_closed_at_a_loss_expire_and_it_stays_closed_at_a_loss_with_recovered_fiat_63961()
 {
    let mut desk = on_their_offers(&["send_later_most", "send_later_rest"]);
    let expired = desk.records("offer_expiry");
    assert_eq!(
        (expired, desk.state_and_recovered_and_reserved_fiat()),
        (true, (LotState::ClosedAtLoss, 63_961, 0))
    );
}

#[test]
fn the_offers_on_the_locked_lot_expire_and_it_stays_locked() {
    let mut desk = locked_after_send_later_of_1000000_sats();
    let expired = desk.records("offer_expiry");
    assert_eq!((expired, desk.lot().state()), (true, LotState::Locked));
}

#[test]
fn on_the_locked_lot_wren_s_acceptance_after_the_offer_expiry_opens_no_sale() {
    let mut desk = locked_after_send_later_of_1000000_sats();
    desk.runs(&["offer_expiry"]);
    let outcome = desk.accepts(WREN);
    assert_eq!(
        (outcome, desk.state_and_recovered_and_reserved_fiat()),
        (EXPIRED, (LotState::Locked, 80_000, 0))
    );
}

#[test]
fn one_on_the_expired_offer_says_so_above_the_offer_and_asks_for_no_address_and_reserves_nothing() {
    let mut desk = on_their_offers(&["offer_expiry"]);
    assert_eq!(
        (
            desk.reply_to_wren("1"),
            desk.state_and_recovered_and_reserved_fiat()
        ),
        (Some(expired_above_wren_s_offer()), (LotState::Open, 0, 0))
    );
}

#[test]
fn one_on_the_expired_offer_of_the_lot_closed_at_a_loss_says_the_offer_has_expired() {
    let mut desk = on_their_offers(&["send_later_most", "send_later_rest", "offer_expiry"]);
    assert_eq!(
        (desk.reply_to_wren("1"), desk.lot().state()),
        (Some(expired_above_wren_s_offer()), LotState::ClosedAtLoss)
    );
}

#[test]
fn after_the_offer_expiry_and_a_restart_one_on_the_offer_says_it_has_expired_and_opens_no_sale() {
    let mut desk = on_their_offers(&["offer_expiry"]).restart();
    assert_eq!(
        (
            desk.reply_to_wren("1"),
            desk.state_and_recovered_and_reserved_fiat()
        ),
        (Some(expired_above_wren_s_offer()), (LotState::Open, 0, 0))
    );
}

#[test]
fn after_the_offer_expiry_and_a_restart_an_address_at_the_offer_s_address_prompt_says_it_has_expired_and_opens_no_sale()
 {
    let mut desk = on_their_offers(&[]);
    let prompt = desk.reply_to_wren("1");
    desk.runs(&["offer_expiry"]);
    let mut desk = desk.restart();
    assert_eq!(
        (
            prompt,
            desk.reply_to_wren(ADDRESS),
            desk.state_and_recovered_and_reserved_fiat()
        ),
        (
            Some((ADDRESS_PROMPT.to_owned(), None)),
            Some(expired_above_wren_s_offer()),
            (LotState::Open, 0, 0)
        )
    );
}

/// The bot also runs the backup that falls due, whose reminder goes to the number BB learned from
/// P2's first message.
fn on_their_offers_after_p2_s_menu() -> Desk {
    let mut desk = on_their_offers(&[]);
    desk.p2("menu");
    desk
}

type Bot = JoinHandle<Result<Infallible, bot::Error>>;

fn serve(signal: SignalCli, desk: &Desk, clock: &FakeClock) -> Bot {
    let bb = Bb::open(&desk.path()).unwrap();
    tokio::spawn(bot::serve(signal, bb, clock.clone(), NoSpot))
}

async fn fake_signal_cli_with_rate_png() -> Result<FakeSignalCli, Box<dyn Error>> {
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, P2.parse()?).await?;
    fake.hold_attachment(RATE_PNG_ID, b"rate");
    Ok(fake)
}

#[tokio::test]
async fn bb_stopped_from_23_to_30_hours_expires_the_offers_before_it_answers_wren_s_waiting_1_which_opens_no_sale()
-> Result<(), Box<dyn Error>> {
    let desk = on_their_offers_after_p2_s_menu();
    let fake = fake_signal_cli_with_rate_png().await?;
    let p2: SignalNumber = P2.parse()?;
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    let mut wren = SignalCli::connect_as(fake.url(), WREN.parse()?).await?;
    let signal = SignalCli::connect(fake.url()).await?;
    let bot = serve(signal, &desk, &FakeClock::new(hours(23)));
    note_to_self.send(&p2, "menu").await?;
    timeout(WAIT, note_to_self.receive()).await??;
    let at_23_hours = desk.offer_expiries();
    bot.abort();
    let _ = bot.await;

    let signal = SignalCli::connect(fake.url()).await?;
    wren.send(&p2, "1").await?;
    let _bot = serve(signal, &desk, &FakeClock::new(hours(30)));
    let reply = timeout(WAIT, wren.receive()).await??;

    assert_eq!(
        (
            at_23_hours,
            desk.offer_expiries(),
            reply.text.as_deref(),
            desk.state_and_recovered_and_reserved_fiat()
        ),
        (
            0,
            1,
            Some(EXPIRED_ABOVE_WREN_S_OFFER),
            (LotState::Open, 0, 0)
        )
    );
    Ok(())
}

#[tokio::test]
async fn at_a_start_30_hours_after_the_lot_was_offered_p2_s_waiting_3_gets_inventory_with_the_lot_open()
-> Result<(), Box<dyn Error>> {
    let desk = on_their_offers_after_p2_s_menu();
    let fake = fake_signal_cli_with_rate_png().await?;
    let p2: SignalNumber = P2.parse()?;
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    let signal = SignalCli::connect(fake.url()).await?;
    note_to_self.send(&p2, "3").await?;
    let _bot = serve(signal, &desk, &FakeClock::new(hours(30)));
    let inventory = async {
        loop {
            let text = note_to_self.receive().await?.text.unwrap_or_default();
            if text.starts_with("Lot 1: ") {
                return Ok::<_, Box<dyn Error>>(text);
            }
        }
    };
    let inventory = timeout(WAIT, inventory).await??;
    assert_eq!(inventory.lines().next(), Some("Lot 1: open"));
    Ok(())
}

#[tokio::test]
async fn with_no_message_the_offers_expire_when_the_clock_moves_from_23_hours_59_minutes_to_24_hours()
-> Result<(), Box<dyn Error>> {
    let desk = on_their_offers_after_p2_s_menu();
    let fake = fake_signal_cli_with_rate_png().await?;
    let clock = FakeClock::new(Time(hours(24).0 - 60_000));
    let _bot = serve(SignalCli::connect(fake.url()).await?, &desk, &clock);
    sleep(QUIET).await;
    let a_minute_before = desk.lot().state();

    clock.advance(MINUTE);

    let expired = async {
        while desk.offer_expiries() == 0 {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let _ = timeout(WAIT, expired).await;
    assert_eq!(
        (a_minute_before, desk.offer_expiries(), desk.lot().state()),
        (LotState::Offered, 1, LotState::Open)
    );
    Ok(())
}
