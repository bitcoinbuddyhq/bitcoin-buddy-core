#[expect(dead_code, reason = "these cases run with the Electrum plugin off")]
mod case_desk;
mod onboarded;
mod per_bitcoin;
mod rate_png;
mod sends;
mod support;

use std::convert::Infallible;
use std::error::Error;
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeClock, FakeSignalCli, FixedSpot};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::FiatAccountId;
use bitcoin_buddy::domain::lot::{
    ExternalSale, LotEvent, LotId, LotState, SaleState, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::{Message, Sender, SignalNumber};
use bitcoin_buddy::ports::{Clock, OffsetFromUtc, PriceOracle};
use case_desk::{Desk, P2, WREN, last_to, sent};
use per_bitcoin::per_bitcoin;
use rate_png::rate_png;
use rusqlite::Connection;
use sends::answer_sends_with_recipients;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::error::Elapsed;
use tokio::time::{sleep, timeout};

const CID: &str = "+910000000012";

const ADDRESS: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";

const WAIT: Duration = Duration::from_secs(4);
const QUIET: Duration = Duration::from_secs(2);
const SECOND: Duration = Duration::from_secs(1);
const MINUTE: Duration = Duration::from_mins(1);
const HOUR: Duration = Duration::from_hours(1);

const YOUR_SALE_EXPIRED: &str = "\
Your sale of Rs. 46,480 expired. You did not mark I've paid within 24 hours.

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const WREN_S_SALE_EXPIRED: &str =
    "Wren's sale of Rs. 46,480 expired. I've paid was not marked within 24 hours.";

const I_VE_PAID: &str = "\
⏳ Waiting for me to confirm your Rs. 46,480 to p2-lot@fixture.

This may take a few minutes to a few hours. You'll get a message when I confirm it.";

const NO_BACKUP_SENT: &str =
    "No backup sent. Set the backup key and the backup holder in Desk → Backups.";

const PAY_SCREEN: &str = "\
Pay Rs. 46,480 to p2-lot@fixture.

1. I've paid
2. Cancel";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const BUY: &str = "\
1. Rs. 2,500
2. Rs. 5,000
3. Rs. 10,000
4. Rs. 25,000
5. Other amount
0. Go back";

const ACQUISITION_PRICE_PROMPT: &str = "\
2/7 Enter the acquisition price per bitcoin, like 92,00,000.

0. Go back";

const CID_S_SALE: &str = "\
Cid — Rs. 33,520
Fiat account: p2-lot@fixture

1. Confirm fiat
2. Cancel
0. Go back";

const OPEN_SALES_WITH_CID_S: &str = "\
Choose the sale to open.

1. Cid — Rs. 33,520
0. Go back";

const LOT_SALES_WITHOUT_WREN_S: &str = "\
Sales on lot 1:
External sale — Rs. 4,000, 50,000 sats, send now

0. Go back";

const OPEN: SaleState = SaleState::Open { marked_paid: false };
const MARKED: SaleState = SaleState::Open { marked_paid: true };

const fn hours(hours: i64) -> Time {
    Time(hours * 60 * 60 * 1_000)
}

fn before_24_hours(by: Duration) -> Time {
    Time(hours(24).0 - i64::try_from(by.as_millis()).unwrap())
}

fn spot() -> FixedSpot {
    FixedSpot::new(Some(per_bitcoin(8_000_000)))
}

impl Desk {
    fn records_an_external_sale_of_4_000_fiat(&mut self, now: Time) {
        let recipient = self.cases["address"]["ar0s"].as_str().unwrap();
        let sale = ExternalSale {
            fiat_account: FiatAccountId(0),
            fiat: 4_000.into(),
            sats: 50_000.into(),
            send: Sending::Now {
                recipient: recipient.parse().unwrap(),
            },
            note: None,
        };
        let recorded = self.bb.record_external_sale(LotId(1), sale, now);
        recorded.unwrap().unwrap();
    }

    fn wren_s_sale_and_reserved_fiat(&self) -> (SaleState, u64) {
        let events = self.lot_events().into_iter();
        let mut opened = events.filter(|(.., event)| matches!(event, LotEvent::SaleOpened(_)));
        let (sale, ..) = opened.next().unwrap();
        let lot = self.lot();
        (lot.sale_state(sale).unwrap(), lot.reserved_fiat().get())
    }

    fn reserved_and_recovered_fiat_and_saleable_sats(&self) -> (LotState, u64, u64, u128) {
        let lot = self.lot();
        let (reserved, recovered) = (lot.reserved_fiat().get(), lot.recovered_fiat().get());
        (lot.state(), reserved, recovered, lot.saleable_sats().get())
    }

    fn sale_expiries(&self) -> usize {
        let events = self.lot_events().into_iter();
        let expiries = events.filter(|(.., event)| matches!(event, LotEvent::SaleExpiry { .. }));
        expiries.count()
    }

    fn wren_at_spot_8000000(&mut self, text: &str) -> Option<String> {
        let message = Message {
            sender: Sender::Other(WREN.parse().unwrap()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        let clock = FakeClock::new(self.now);
        self.bb.receive(&message, &clock, &spot()).unwrap();
        last_to(WREN, answer_sends_with_recipients(&mut self.bb))
    }
}

#[test]
fn an_hour_before_the_24_hours_end_the_clock_expires_no_sale() {
    let mut desk = Desk::at("p1_sale_open");
    let expired = desk.records("early_p1_sale_expiry");
    let (reads, expected) = desk.reads("p1_sale_open");
    assert_eq!((expired, reads), (false, expected));
}

#[test]
fn a_sale_not_marked_i_ve_paid_expires_24_hours_after_it_opened_and_releases_its_fiat_and_sats() {
    let mut desk = Desk::at("p1_sale_open");
    let expired = desk.records("p1_sale_expiry");
    let (reads, expected) = desk.reads("p1_sale_expired");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn a_sale_marked_i_ve_paid_does_not_expire() {
    let mut desk = Desk::at("p1_paid");
    let expired = desk.records("p1_sale_expiry");
    let (reads, expected) = desk.reads("p1_paid");
    assert_eq!((expired, reads), (false, expected));
}

#[test]
fn wren_s_sale_expires_an_hour_before_cid_s_which_stays_open_and_the_closing_lot_is_open() {
    let mut desk = Desk::at("both_open_with_fee");
    let expired = desk.records("p1_sale_expiry");
    let (reads, expected) = desk.reads("p1_expired_p1c_open");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn both_sales_due_at_one_clock_expire_and_the_lot_is_open_with_its_acquisition_fee() {
    let mut desk = Desk::at("both_open_with_fee");
    let expired = desk.records("both_sales_expiry");
    let (reads, expected) = desk.reads("both_expired");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn a_completed_purchase_does_not_expire() {
    let mut desk = Desk::at("p1_sale_confirmed");
    let expired = desk.records("p1_sale_expiry");
    let (reads, expected) = desk.reads("p1_sale_confirmed");
    assert_eq!((expired, reads), (false, expected));
}

#[test]
fn after_the_offer_expiry_wren_s_sale_expires_and_cid_s_stays_open_with_reserved_fiat_33520() {
    let mut desk = Desk::at("offer_window_ended_closing");
    let expired = desk.records("p1_offer_sale_expiry");
    let (reads, expected) = desk.reads("offered_p1_expired");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn cid_s_sale_of_an_accepted_offer_then_expires_too_and_all_the_net_sats_are_saleable() {
    let mut desk = Desk::at("offered_p1_expired");
    let expired = desk.records("p1c_offer_sale_expiry");
    let (reads, expected) = desk.reads("offered_both_expired");
    assert_eq!((expired, reads), (true, expected));
}

#[test]
fn a_sale_opened_when_the_lot_was_offered_expires_at_the_clock_of_the_offer_expiry_and_the_lot_is_open()
 {
    let mut desk = Desk::at("offered_sale_at_offering_closing");
    let expired = ["offer_expiry", "p1_sale_at_offering_expiry"].map(|act| desk.records(act));
    let (reads, expected) = desk.reads("offered_sale_at_offering_released");
    assert_eq!((expired, reads), ([true; 2], expected));
}

#[test]
fn once_that_sale_has_expired_the_offer_expiry_command_leaves_saleable_sats_647666() {
    let mut desk = Desk::at("offered_sale_at_offering_released");
    let expired = desk.records("offer_expiry");
    let (reads, expected) = desk.reads("offered_sale_at_offering_released");
    assert_eq!((expired, reads), (false, expected));
}

#[test]
fn a_sale_on_each_of_two_lots_expires_at_its_own_24_hours() {
    let mut desk = Desk::at("p1_sale_open");
    desk.runs(&["record_worked_lot", "add_p1c"]);
    let more_than_lot_1_has_left = Request::Fiat(40_000.into());
    let cid = CID.parse().unwrap();
    let opened = desk
        .bb
        .open_sale(&cid, more_than_lot_1_has_left, None, hours(1), &spot());
    let on_lot_2 =
        matches!(opened, Ok(Some(SaleOutcome::Opened { sale, .. })) if sale.lot == LotId(2));
    let after = [24, 25].map(|clock| {
        let next = desk.bb.sale_expiry_due(hours(clock)).unwrap();
        let lots = desk.bb.lots().unwrap();
        (
            next,
            lots.iter()
                .map(|(_, lot)| lot.reserved_fiat().get())
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(
        (on_lot_2, after),
        (
            true,
            [(Some(hours(25)), vec![0, 40_000]), (None, vec![0, 0])]
        )
    );
}

#[test]
fn the_expiry_tells_wren_above_the_p1_main_menu_and_p2_in_note_to_self() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["p1_sale_expiry"]);
    assert_eq!(
        answer_sends_with_recipients(&mut desk.bb),
        [sent(WREN, YOUR_SALE_EXPIRED), sent(P2, WREN_S_SALE_EXPIRED)]
    );
}

#[test]
fn after_the_expiry_message_wren_s_1_shows_buy() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["p1_sale_expiry"]);
    answer_sends_with_recipients(&mut desk.bb);
    assert_eq!(desk.wren_at_spot_8000000("1").as_deref(), Some(BUY));
}

#[test]
fn after_the_expiry_buy_shows_the_p1_menu_and_reserved_fiat_is_0() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["p1_sale_expiry"]);
    assert_eq!(
        (
            desk.wren("buy").as_deref(),
            desk.lot().reserved_fiat().get()
        ),
        (Some(P1_MENU), 0)
    );
}

#[test]
fn p2_s_expiry_message_leaves_p2_at_record_a_lot_s_net_sats_prompt() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    for text in ["3", "1"] {
        desk.p2(text);
    }
    desk.runs(&["p1_sale_expiry"]);
    let told = answer_sends_with_recipients(&mut desk.bb);
    let reply = desk.p2("1066666");
    assert_eq!(
        (last_to(P2, told).as_deref(), reply.as_deref()),
        (Some(WREN_S_SALE_EXPIRED), Some(ACQUISITION_PRICE_PROMPT))
    );
}

#[test]
fn after_wren_s_i_ve_paid_the_clock_tells_neither_wren_nor_p2_and_the_sale_stays_open() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.wren("1");
    let expired = desk.records("p1_sale_expiry");
    assert_eq!(
        (
            expired,
            answer_sends_with_recipients(&mut desk.bb),
            desk.wren_s_sale_and_reserved_fiat()
        ),
        (false, vec![], (MARKED, 46_480))
    );
}

#[test]
fn after_wren_s_sale_expires_lot_sales_lists_the_external_sale_and_not_wren_s() {
    let mut desk = Desk::at("p1_sale_open");
    desk.records_an_external_sale_of_4_000_fiat(desk.now);
    desk.runs(&["p1_sale_expiry"]);
    let replies = ["menu", "3", "2", "2"].map(|text| desk.p2(text));
    assert_eq!(replies[3].as_deref(), Some(LOT_SALES_WITHOUT_WREN_S));
}

#[test]
fn after_a_restart_1_on_the_pay_screen_of_the_expired_sale_shows_buy() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["p1_sale_expiry"]);
    let mut desk = desk.restart();
    answer_sends_with_recipients(&mut desk.bb);
    assert_eq!(desk.wren_at_spot_8000000("1").as_deref(), Some(BUY));
}

fn restarted_on_open_sales_with_wren_s_on_row_1_expired() -> Desk {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("both_sales_open");
    desk.p2("1");
    desk.runs(&["p1_sale_expiry"]);
    desk.restart()
}

#[test]
fn after_a_restart_on_open_sales_with_wren_s_sale_on_row_1_expired_2_opens_cid_s_and_confirm_fiat_recovers_33520()
 {
    let mut desk = restarted_on_open_sales_with_wren_s_on_row_1_expired();
    let opened = desk.p2("2");
    desk.p2("1");
    desk.p2("2");
    let lot = desk.lot();
    assert_eq!(
        (
            opened.as_deref(),
            lot.recovered_fiat().get(),
            lot.reserved_fiat().get()
        ),
        (Some(CID_S_SALE), 33_520, 0)
    );
}

#[test]
fn after_a_restart_on_open_sales_with_wren_s_sale_on_row_1_expired_1_records_nothing_and_shows_only_cid_s()
 {
    let mut desk = restarted_on_open_sales_with_wren_s_on_row_1_expired();
    let before = desk.lot_events();
    let reply = desk.p2("1");
    assert_eq!(
        (
            reply.as_deref(),
            desk.lot_events() == before,
            desk.lot().reserved_fiat().get()
        ),
        (Some(OPEN_SALES_WITH_CID_S), true, 33_520)
    );
}

#[test]
fn a_fault_as_bb_tells_p2_leaves_the_sale_open_and_the_next_clock_expires_it_and_tells_each_once() {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let before = desk.lot_events();
    let file = Connection::open(desk.path()).unwrap();
    let fault = "CREATE TRIGGER fault BEFORE INSERT ON outbound
        WHEN NEW.recipient = '+910000000000'
        BEGIN SELECT RAISE(FAIL, 'fault'); END";
    file.execute_batch(fault).unwrap();
    let stopped = desk.bb.sale_expiry_due(hours(24)).is_err();
    let after_the_fault = desk.lot_events();
    file.execute_batch("DROP TRIGGER fault").unwrap();
    let mut desk = desk.restart();
    desk.bb.sale_expiry_due(hours(24)).unwrap();
    assert_eq!(
        (
            stopped,
            after_the_fault,
            desk.sale_expiries(),
            answer_sends_with_recipients(&mut desk.bb)
        ),
        (
            true,
            before,
            1,
            vec![sent(WREN, YOUR_SALE_EXPIRED), sent(P2, WREN_S_SALE_EXPIRED)]
        )
    );
}

type Bot = JoinHandle<Result<Infallible, bot::Error>>;

async fn until_bb_is_idle() {
    sleep(SECOND).await;
}

async fn stop(bot: Bot) {
    until_bb_is_idle().await;
    bot.abort();
    let _ = bot.await;
}

struct Phones {
    fake: FakeSignalCli,
    p2: SignalNumber,
    note_to_self: SignalCli,
    wren: SignalCli,
}

impl Phones {
    async fn on_signal() -> Result<Self, Box<dyn Error>> {
        let p2: SignalNumber = P2.parse()?;
        let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
        fake.hold_attachment(&rate_png().id, b"rate");
        Ok(Self {
            note_to_self: SignalCli::connect_as(fake.url(), p2.clone()).await?,
            wren: SignalCli::connect_as(fake.url(), WREN.parse()?).await?,
            p2,
            fake,
        })
    }

    async fn start_bb(
        &mut self,
        desk: &Desk,
        clock: &(impl Clock + Clone + 'static),
    ) -> Result<Bot, Box<dyn Error>> {
        let signal = SignalCli::connect(self.fake.url()).await?;
        self.serve(signal, desk, clock).await
    }

    async fn serve(
        &mut self,
        signal: SignalCli,
        desk: &Desk,
        clock: &(impl Clock + Clone + 'static),
    ) -> Result<Bot, Box<dyn Error>> {
        let bb = Bb::open(&desk.path())?;
        let bot = tokio::spawn(bot::serve(signal, bb, clock.clone(), spot()));
        self.p2_opens_the_menu().await?;
        Ok(bot)
    }

    async fn p2_opens_the_menu(&mut self) -> Result<(), Box<dyn Error>> {
        self.fake.send_from_p2s_phone(&self.p2, "menu");
        let menu = async {
            loop {
                let text = self.note_to_self.receive().await?.text.unwrap_or_default();
                if text.starts_with("1. Open sales (") {
                    return Ok::<_, Box<dyn Error>>(());
                }
            }
        };
        timeout(WAIT, menu).await?
    }

    async fn p2_s_terminal_gets_wren_s(&mut self, text: &str) -> Result<(), Box<dyn Error>> {
        let wren = Sender::Other(WREN.parse()?);
        let gets = async {
            loop {
                let message = self.note_to_self.receive().await?;
                if message.sender == wren && message.text.as_deref() == Some(text) {
                    return Ok::<_, Box<dyn Error>>(());
                }
            }
        };
        timeout(WAIT, gets).await?
    }

    async fn start_bb_and_ask_for_spot_2_seconds_before_24_hours(
        &mut self,
        desk: &Desk,
        clock: &FakeClock,
    ) -> Result<mpsc::Sender<FiatPerBitcoin>, Box<dyn Error>> {
        let mut cid = SignalCli::connect_as(self.fake.url(), CID.parse()?).await?;
        let (asked, mut asks) = unbounded_channel();
        let (answers, answer) = mpsc::channel();
        let answer = Mutex::new(answer);
        let signal = SignalCli::connect(self.fake.url()).await?;
        let oracle = SlowOracle { asked, answer };
        let bot = bot::serve(signal, Bb::open(&desk.path())?, clock.clone(), oracle);
        let runtime = Handle::current();
        let _bot_off_the_runtime_s_worker = spawn_blocking(move || runtime.block_on(bot));
        cid.send(&self.p2, "buy").await?;
        self.p2_opens_the_menu().await?;
        clock.advance(118 * SECOND);
        cid.send(&self.p2, "2").await?;
        timeout(WAIT, asks.recv()).await?;
        Ok(answers)
    }

    /// The next message to P2 that is each of `bodies`, in the order they arrive.
    async fn next_to_p2_of(&mut self, bodies: &[&str]) -> Result<Vec<String>, Box<dyn Error>> {
        let mut told = Vec::new();
        while told.len() < bodies.len() {
            let text = timeout(WAIT, self.note_to_self.receive()).await??.text;
            told.extend(text.filter(|text| bodies.contains(&text.as_str())));
        }
        Ok(told)
    }

    async fn next_to_wren(&mut self) -> Result<Option<String>, Box<dyn Error>> {
        Ok(timeout(WAIT, self.wren.receive()).await??.text)
    }

    fn how_many_sent(&self, to: &str, body: &str) -> usize {
        let sent = self.fake.sent().into_iter();
        sent.filter(|sent| sent.to.as_str() == to && sent.body == body)
            .count()
    }
}

struct SlowOracle {
    asked: UnboundedSender<()>,
    answer: Mutex<mpsc::Receiver<FiatPerBitcoin>>,
}

impl PriceOracle for SlowOracle {
    fn spot(&self, _: Time, _: Currency) -> Option<FiatPerBitcoin> {
        let _ = self.asked.send(());
        self.answer.lock().unwrap().recv().ok()
    }
}

/// A clock on which what BB does at `at` takes 2 seconds.
#[derive(Clone)]
struct SlowAt {
    at: Time,
    clock: FakeClock,
}

impl Clock for SlowAt {
    fn now(&self) -> Time {
        let now = self.clock.now();
        if now == self.at {
            self.clock.advance(2 * SECOND);
        }
        now
    }

    fn at(&self, time: Time) -> impl Future<Output = ()> + Send {
        self.clock.at(time)
    }

    fn offset_from_utc(&self, at: Time) -> OffsetFromUtc {
        self.clock.offset_from_utc(at)
    }
}

async fn wait_for(desk: &Desk, state: SaleState) -> Result<(), Elapsed> {
    let reached = async {
        while desk.wren_s_sale_and_reserved_fiat().0 != state {
            sleep(Duration::from_millis(20)).await;
        }
    };
    timeout(WAIT, reached).await
}

#[tokio::test]
async fn with_no_message_the_sale_expires_when_the_clock_moves_from_23_hours_59_minutes_to_24_hours()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let _bot = phones.start_bb(&desk, &clock).await?;
    clock.advance(MINUTE);
    phones.p2_opens_the_menu().await?;
    let a_minute_before = desk.wren_s_sale_and_reserved_fiat();
    until_bb_is_idle().await;

    clock.advance(MINUTE);

    let told = phones.next_to_wren().await?;
    assert_eq!(
        (
            a_minute_before,
            told.as_deref(),
            desk.wren_s_sale_and_reserved_fiat()
        ),
        (
            (OPEN, 46_480),
            Some(YOUR_SALE_EXPIRED),
            (SaleState::Expired, 0)
        )
    );
    Ok(())
}

#[tokio::test]
async fn bb_stopped_from_23_to_25_hours_keeps_the_sale_open_for_59_seconds_and_expires_it_at_one_minute()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    stop(phones.start_bb(&desk, &FakeClock::new(hours(23))).await?).await;
    let clock = FakeClock::new(hours(25));
    let _bot = phones.start_bb(&desk, &clock).await?;
    clock.advance(59 * SECOND);
    phones.p2_opens_the_menu().await?;
    let at_59_seconds = desk.wren_s_sale_and_reserved_fiat();
    until_bb_is_idle().await;

    clock.advance(SECOND);

    let told = phones.next_to_wren().await?;
    assert_eq!(
        (
            at_59_seconds,
            told.as_deref(),
            desk.wren_s_sale_and_reserved_fiat().0,
            desk.reserved_and_recovered_fiat_and_saleable_sats()
        ),
        (
            (OPEN, 46_480),
            Some(YOUR_SALE_EXPIRED),
            SaleState::Expired,
            (LotState::Open, 0, 0, 1_066_666)
        )
    );
    Ok(())
}

#[tokio::test]
async fn an_i_ve_paid_that_waited_at_signal_past_the_24_hours_keeps_the_sale_open()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    stop(phones.start_bb(&desk, &FakeClock::new(hours(23))).await?).await;
    let signal = SignalCli::connect(phones.fake.url()).await?;
    phones.wren.send(&phones.p2, "1").await?;
    let clock = FakeClock::new(hours(25));
    let _bot = phones.serve(signal, &desk, &clock).await?;

    clock.advance(MINUTE);
    phones.p2_opens_the_menu().await?;

    assert_eq!(desk.wren_s_sale_and_reserved_fiat(), (MARKED, 46_480));
    Ok(())
}

#[tokio::test]
async fn an_i_ve_paid_sent_at_23_hours_59_minutes_while_p2_s_menu_waits_for_its_answer_holds_the_sale_over_a_restart()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    let bot = phones
        .start_bb(&desk, &FakeClock::new(before_24_hours(MINUTE)))
        .await?;
    phones.fake.hold_answers_to_p2_sends_to(&phones.p2);
    phones.p2_opens_the_menu().await?;
    phones.wren.send(&phones.p2, "1").await?;
    wait_for(&desk, MARKED).await?;
    stop(bot).await;
    phones.fake.answer_held_sends();
    let clock = FakeClock::new(hours(25));
    let _bot = phones.start_bb(&desk, &clock).await?;
    let at_start = desk.wren_s_sale_and_reserved_fiat();

    clock.advance(MINUTE);
    phones.p2_opens_the_menu().await?;

    assert_eq!(
        (at_start, desk.wren_s_sale_and_reserved_fiat()),
        ((MARKED, 46_480), (MARKED, 46_480))
    );
    Ok(())
}

#[tokio::test]
async fn an_i_ve_paid_sent_5_seconds_before_the_24_hours_end_while_p2_s_menu_waits_for_its_answer_keeps_the_sale_open()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let _bot = phones.start_bb(&desk, &clock).await?;
    phones.fake.hold_answers_to_p2_sends_to(&phones.p2);
    phones.p2_opens_the_menu().await?;
    clock.advance(115 * SECOND);
    phones.wren.send(&phones.p2, "1").await?;
    wait_for(&desk, MARKED).await?;

    clock.advance(5 * SECOND);
    sleep(QUIET).await;

    assert_eq!(desk.wren_s_sale_and_reserved_fiat(), (MARKED, 46_480));
    Ok(())
}

#[tokio::test]
async fn an_i_ve_paid_read_while_bb_checks_p2_s_file_as_the_24_hours_end_keeps_the_sale_open()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let _bot = phones.start_bb(&desk, &clock).await?;
    clock.advance(118 * SECOND);
    phones.p2_opens_the_menu().await?;
    let file = rate_png();
    let (id, name, content_type) = (&file.id, &file.name, &file.content_type);
    phones.fake.leave_get_attachment_unanswered();
    phones
        .fake
        .send_file_in_note_to_self_from_p2s_phone(id, Some(name), content_type);
    phones.wren.send(&phones.p2, "1").await?;
    sleep(SECOND).await;

    clock.advance(4 * SECOND);
    phones.fake.answer_get_attachment(id);

    let reply = phones.next_to_wren().await?;
    assert_eq!(
        (reply.as_deref(), desk.wren_s_sale_and_reserved_fiat()),
        (Some(I_VE_PAID), (MARKED, 46_480))
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn an_i_ve_paid_that_waits_for_bb_while_cid_s_spot_is_fetched_as_the_24_hours_end_keeps_the_sale_open()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["add_p1c"]);
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let answers = phones
        .start_bb_and_ask_for_spot_2_seconds_before_24_hours(&desk, &clock)
        .await?;
    phones.wren.send(&phones.p2, "1").await?;
    phones.p2_s_terminal_gets_wren_s("1").await?;

    clock.advance(4 * SECOND);
    answers.send(per_bitcoin(8_000_000))?;

    let reply = phones.next_to_wren().await?;
    assert_eq!(
        (reply.as_deref(), desk.wren_s_sale_and_reserved_fiat()),
        (Some(I_VE_PAID), (MARKED, 46_480))
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn a_backup_that_falls_due_with_the_sale_expiry_while_p2_s_menu_waits_for_cid_s_spot_is_made_after_it()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["add_p1c"]);
    desk.bb.backup_due(before_24_hours(2 * HOUR))?;
    answer_sends_with_recipients(&mut desk.bb);
    desk.records_an_external_sale_of_4_000_fiat(before_24_hours(HOUR));
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let answers = phones
        .start_bb_and_ask_for_spot_2_seconds_before_24_hours(&desk, &clock)
        .await?;

    phones.fake.send_from_p2s_phone(&phones.p2, "menu");

    clock.advance(4 * SECOND);
    answers.send(per_bitcoin(8_000_000))?;

    let told = phones
        .next_to_p2_of(&[WREN_S_SALE_EXPIRED, NO_BACKUP_SENT])
        .await?;
    assert_eq!(told, [WREN_S_SALE_EXPIRED, NO_BACKUP_SENT]);
    Ok(())
}

#[tokio::test]
async fn an_i_ve_paid_whose_reply_fails_on_the_network_a_minute_before_the_24_hours_end_keeps_the_sale_open()
-> Result<(), Box<dyn Error>> {
    let desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let _bot = phones.start_bb(&desk, &clock).await?;
    phones.fake.fail_p2_sends_on_the_network(&WREN.parse()?);
    clock.advance(MINUTE);
    phones.wren.send(&phones.p2, "1").await?;
    phones.p2_opens_the_menu().await?;

    clock.advance(MINUTE);
    phones.p2_opens_the_menu().await?;

    assert_eq!(desk.wren_s_sale_and_reserved_fiat(), (MARKED, 46_480));
    Ok(())
}

#[tokio::test]
async fn a_sale_whose_pay_screen_failed_on_the_network_expires_and_wren_gets_the_expiry_message_and_no_pay_screen()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::at("recorded");
    desk.runs(&["add_p1"]);
    desk.p2("menu");
    for text in ["buy", "1", "5", "46480", "1"] {
        desk.wren_at_spot_8000000(text);
    }
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(Time(0));
    let _bot = phones.start_bb(&desk, &clock).await?;
    phones.fake.fail_p2_sends_on_the_network(&WREN.parse()?);
    phones.wren.send(&phones.p2, ADDRESS).await?;
    phones.p2_opens_the_menu().await?;
    let opened = desk.wren_s_sale_and_reserved_fiat();
    let pay_screens = phones.how_many_sent(WREN, PAY_SCREEN);

    clock.advance(24 * HOUR);
    wait_for(&desk, SaleState::Expired).await?;
    phones.fake.stop_failing_p2_sends();
    clock.advance(MINUTE);

    let told = phones.next_to_wren().await?;
    assert_eq!(
        (
            opened,
            pay_screens,
            desk.wren_s_sale_and_reserved_fiat(),
            told.as_deref(),
            phones.how_many_sent(WREN, PAY_SCREEN)
        ),
        (
            (OPEN, 46_480),
            1,
            (SaleState::Expired, 0),
            Some(YOUR_SALE_EXPIRED),
            1
        )
    );
    Ok(())
}

#[tokio::test]
async fn a_pay_screen_due_a_second_before_the_24_hours_end_does_not_go_when_that_clock_step_takes_2_seconds()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::at("recorded");
    desk.runs(&["add_p1"]);
    desk.p2("menu");
    for text in ["buy", "1", "5", "46480", "1"] {
        desk.wren_at_spot_8000000(text);
    }
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(Time(0));
    let slow = SlowAt {
        at: before_24_hours(SECOND),
        clock: clock.clone(),
    };
    let _bot = phones.start_bb(&desk, &slow).await?;
    phones.fake.fail_p2_sends_on_the_network(&WREN.parse()?);
    phones.wren.send(&phones.p2, ADDRESS).await?;
    phones.p2_opens_the_menu().await?;
    clock.advance(23 * HOUR + 58 * MINUTE + 59 * SECOND);
    until_bb_is_idle().await;
    let tries = phones.how_many_sent(WREN, PAY_SCREEN);
    phones.fake.stop_failing_p2_sends();

    clock.advance(MINUTE);

    let told = phones.next_to_wren().await?;
    assert_eq!(
        (
            tries,
            told.as_deref(),
            phones.how_many_sent(WREN, PAY_SCREEN)
        ),
        (2, Some(YOUR_SALE_EXPIRED), 2)
    );
    Ok(())
}

#[tokio::test]
async fn a_backup_due_a_second_before_the_24_hours_end_is_made_after_the_sale_expiry_when_that_clock_step_takes_2_seconds()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.bb.backup_due(before_24_hours(2 * HOUR))?;
    answer_sends_with_recipients(&mut desk.bb);
    desk.records_an_external_sale_of_4_000_fiat(before_24_hours(HOUR + SECOND));
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(before_24_hours(2 * MINUTE));
    let slow = SlowAt {
        at: before_24_hours(SECOND),
        clock: clock.clone(),
    };
    let _bot = phones.start_bb(&desk, &slow).await?;
    until_bb_is_idle().await;

    clock.advance(MINUTE + 59 * SECOND);

    let told = phones
        .next_to_p2_of(&[WREN_S_SALE_EXPIRED, NO_BACKUP_SENT])
        .await?;
    assert_eq!(told, [WREN_S_SALE_EXPIRED, NO_BACKUP_SENT]);
    Ok(())
}

#[tokio::test]
async fn after_a_stop_right_after_the_expiry_s_write_there_is_one_expiry_and_one_message_to_wren_and_one_to_p2()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::with_wren_on_the_pay_screen_of("p1_sale_open");
    desk.runs(&["p1_sale_expiry"]);
    let desk = desk.restart();
    let mut phones = Phones::on_signal().await?;
    let clock = FakeClock::new(hours(24));
    let _bot = phones.start_bb(&desk, &clock).await?;

    clock.advance(MINUTE);
    phones.p2_opens_the_menu().await?;

    assert_eq!(
        (
            desk.sale_expiries(),
            desk.reserved_and_recovered_fiat_and_saleable_sats(),
            phones.how_many_sent(WREN, YOUR_SALE_EXPIRED),
            phones.how_many_sent(P2, WREN_S_SALE_EXPIRED)
        ),
        (1, (LotState::Open, 0, 0, 1_066_666), 1, 1)
    );
    Ok(())
}

#[tokio::test]
async fn bb_started_25_hours_after_the_lot_was_offered_expires_the_offers_at_once_and_the_sale_opened_then_at_one_minute()
-> Result<(), Box<dyn Error>> {
    let mut desk = Desk::at("offered_sale_at_offering_closing");
    desk.p2("menu");
    let mut phones = Phones::on_signal().await?;
    stop(phones.start_bb(&desk, &FakeClock::new(hours(23))).await?).await;
    let clock = FakeClock::new(hours(25));
    let bot = phones.start_bb(&desk, &clock).await?;
    let offers_expired = desk.lot().has_expired_offers(Time(0));
    let at_start = (desk.lot().state(), desk.lot().reserved_fiat().get());
    clock.advance(MINUTE);
    phones.p2_opens_the_menu().await?;
    let at_one_minute = desk.reserved_and_recovered_fiat_and_saleable_sats();
    stop(bot).await;

    let _bot = phones.start_bb(&desk, &clock).await?;
    clock.advance(2 * MINUTE);
    phones.p2_opens_the_menu().await?;

    let released = (LotState::Open, 0, 33_520, 647_666);
    assert_eq!(
        (
            offers_expired,
            at_start,
            at_one_minute,
            desk.reserved_and_recovered_fiat_and_saleable_sats()
        ),
        (true, (LotState::Closing, 46_480), released, released)
    );
    Ok(())
}
