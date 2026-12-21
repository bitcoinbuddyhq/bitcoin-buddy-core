mod batches;
mod onboarded;
mod sends;
mod support;

use std::convert::Infallible;
use std::error::Error;
use std::future::pending;
use std::time::Duration;

use batches::{Batch, batch, batches};
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::application::{Bb, Request, SaleOutcome};
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeClock, FakeSignalCli, FixedSpot, FixtureDaemon};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, LotId, Offering, Recorded, Sending, Time,
};
use bitcoin_buddy::domain::money::FiatPerBitcoin;
use bitcoin_buddy::domain::sale::SaleRef;
use bitcoin_buddy::domain::{Message, NewP1, Sender, SignalNumber};
use bitcoin_buddy::ports::{Clock, OffsetFromUtc};
use onboarded::add_onboarded;
use rusqlite::Connection;
use sends::answer_sends;
use support::Folder;
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

const P2: &str = "+910000000000";
const WREN: &str = "+910000000011";
const DESTINATION: &str = "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh";
const RECIPIENT: &str = "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq";

const WAIT: Duration = Duration::from_secs(4);
const QUIET: Duration = Duration::from_secs(2);
const MINUTE: Duration = Duration::from_secs(60);

const LOT_1: LotId = LotId(1);
const LOT_2: LotId = LotId(2);

const THE_PURCHASE: (&str, u128) = (DESTINATION, 50_000);
const THE_SEND_NOW_SALE: (&str, u128) = (RECIPIENT, 50_000);

type Bot = JoinHandle<Result<Infallible, bot::Error>>;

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

/// A desk where P2 picked rupees.
fn open(folder: &Folder) -> Bb {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db")).unwrap();
    bb.set_desk_currency(Currency::Rupees).unwrap();
    bb
}

/// Wren's purchase of 50,000 sats for 4,200 fiat, confirmed at `at`.
fn wren_completes_a_purchase(bb: &mut Bb, custody_mode: CustodyMode, at: Time) {
    let sale = wren_opens_a_sale(bb, custody_mode, at);
    bb.confirm_fiat(sale, at).unwrap().unwrap();
}

fn wren_opens_a_sale(bb: &mut Bb, custody_mode: CustodyMode, at: Time) -> SaleRef {
    add_onboarded(bb, wren(custody_mode));
    let p1: SignalNumber = WREN.parse().unwrap();
    let request = Request::Fiat(4_200.into());
    let oracle = FixedSpot::new(Some(per_bitcoin(8_000_000)));
    let opened = bb.open_sale(&p1, request, DESTINATION.parse().ok(), at, &oracle);
    let Some(SaleOutcome::Opened { sale, .. }) = opened.unwrap() else {
        panic!("Wren's sale opens");
    };
    sale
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
fn a_purchase_whose_sale_opened_at_8_march_1400_and_was_confirmed_at_1600_is_in_the_payout_batch_due_on_15_march()
 {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    let sale = wren_opens_a_sale(&mut bb, CustodyMode::SelfCustody, march(8, 14, 0));
    bb.confirm_fiat(sale, march(8, 16, 0)).unwrap().unwrap();
    let returned = [march(8, 16, 0), march(15, 15, 0)].map(|now| {
        bb.payouts_due(now).unwrap();
        batches(&bb)
    });
    assert_eq!(returned, [vec![], vec![batch(LOT_1, &[THE_PURCHASE])]]);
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
fn after_a_payout_batch_of_three_sale_allocations_the_clock_returns_none_of_them_again() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, march(7, 10, 0));
    records_the_send_now_sale(&mut bb, LOT_1, march(7, 11, 0));
    records_the_send_now_sale(&mut bb, LOT_1, march(7, 12, 0));
    bb.pay_now(LOT_1, march(7, 13, 0)).unwrap();
    bb.payouts_due(march(8, 15, 0)).unwrap();
    let all_three = [THE_PURCHASE, THE_SEND_NOW_SALE, THE_SEND_NOW_SALE];
    assert_eq!(batches(&bb), [batch(LOT_1, &all_three)]);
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
fn of_lots_recorded_on_1_and_2_march_the_next_payout_batch_due_is_the_second_lots_on_9_march() {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    bb.record_lot(the_worked_lot(), march(2, 15, 0)).unwrap();
    for lot in [LOT_1, LOT_2] {
        records_the_send_now_sale(&mut bb, lot, march(8, 16, 0));
    }
    let next = bb.payouts_due(march(8, 16, 0)).unwrap();
    bb.payouts_due(march(9, 15, 0)).unwrap();
    assert_eq!(
        (next, batches(&bb)),
        (
            Some(march(9, 15, 0)),
            vec![batch(LOT_2, &[THE_SEND_NOW_SALE])]
        )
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

/// A fake signal-cli, and BB stopped with that lot and Wren's purchase confirmed at `confirmed`.
async fn stopped_after_a_purchase(
    confirmed: Time,
) -> Result<(FakeSignalCli, Folder), Box<dyn Error>> {
    let folder = Folder::fresh();
    let mut bb = the_worked_lot_recorded_on_1_march(&folder);
    wren_completes_a_purchase(&mut bb, CustodyMode::SelfCustody, confirmed);
    let menu = Message {
        sender: Sender::P2(P2.parse()?),
        text: Some("menu".to_owned()),
        files: vec![],
    };
    bb.receive(&menu, &FakeClock::new(confirmed), &NoSpot)?;
    answer_sends(&mut bb);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, P2.parse()?).await?;
    Ok((fake, folder))
}

async fn start(
    fake: &FakeSignalCli,
    folder: &Folder,
    clock: &FakeClock,
) -> Result<Bot, Box<dyn Error>> {
    let signal = SignalCli::connect(fake.url()).await?;
    Ok(tokio::spawn(bot::serve(
        signal,
        open(folder),
        clock.clone(),
        NoSpot,
    )))
}

/// The payout batches once BB sends P2 a message, which it does after each due clock command.
async fn batches_after_menu(
    fake: &FakeSignalCli,
    folder: &Folder,
) -> Result<Vec<Batch>, Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    note_to_self.send(&p2, "menu").await?;
    timeout(WAIT, note_to_self.receive()).await??;
    Ok(batches(&open(folder)))
}

/// The payout batches once there is one, with no message to BB.
async fn batches_once_returned(folder: &Folder) -> Vec<Batch> {
    let returned = async {
        while batches(&open(folder)).is_empty() {
            sleep(Duration::from_millis(20)).await;
        }
    };
    let _ = timeout(WAIT, returned).await;
    batches(&open(folder))
}

#[tokio::test]
async fn with_no_message_the_payout_batch_is_returned_when_the_clock_moves_from_1459_to_1500_on_8_march()
-> Result<(), Box<dyn Error>> {
    let (fake, folder) = stopped_after_a_purchase(march(7, 10, 0)).await?;
    let clock = FakeClock::new(march(8, 14, 59));
    let _bot = start(&fake, &folder, &clock).await?;
    sleep(QUIET).await;
    let at_1459 = batches(&open(&folder));

    clock.advance(MINUTE);

    assert_eq!(
        (at_1459, batches_once_returned(&folder).await),
        (vec![], vec![batch(LOT_1, &[THE_PURCHASE])])
    );
    Ok(())
}

/// The clock port after a suspended phone wakes: the time has moved, and the sleep has not ended.
struct SuspendedClock(FakeClock);

impl Clock for SuspendedClock {
    fn now(&self) -> Time {
        self.0.now()
    }

    fn at(&self, _: Time) -> impl Future<Output = ()> + Send {
        pending()
    }

    fn offset_from_utc(&self, at: Time) -> OffsetFromUtc {
        self.0.offset_from_utc(at)
    }
}

#[tokio::test]
async fn a_payout_batch_that_fell_due_while_the_phone_was_suspended_is_returned_before_p2_s_next_message_is_answered()
-> Result<(), Box<dyn Error>> {
    let (fake, folder) = stopped_after_a_purchase(march(7, 10, 0)).await?;
    let clock = FakeClock::new(march(8, 14, 59));
    let signal = SignalCli::connect(fake.url()).await?;
    let suspended = SuspendedClock(clock.clone());
    let _bot = tokio::spawn(bot::serve(signal, open(&folder), suspended, NoSpot));
    sleep(QUIET).await;
    clock.advance(MINUTE);

    let p2: SignalNumber = P2.parse()?;
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    note_to_self.send(&p2, "menu").await?;
    let menu = timeout(WAIT, note_to_self.receive()).await??;

    let menu = menu.text.unwrap_or_default();
    assert_eq!(menu.lines().nth(1), Some("2. Payouts (1)"));
    Ok(())
}

#[tokio::test]
async fn a_message_read_as_bb_stops_in_the_payout_batch_s_write_is_answered_at_the_next_start()
-> Result<(), Box<dyn Error>> {
    let (fake, folder) = stopped_after_a_purchase(march(7, 10, 0)).await?;
    let clock = FakeClock::new(march(8, 14, 59));
    let signal = SignalCli::connect(fake.url()).await?;
    let suspended = SuspendedClock(clock.clone());
    let bot = tokio::spawn(bot::serve(signal, open(&folder), suspended, NoSpot));
    sleep(QUIET).await;
    let database = Connection::open(folder.path().join("bitcoin-buddy.db"))?;
    let fault = "CREATE TRIGGER fault BEFORE INSERT ON lot_event
        BEGIN SELECT RAISE(FAIL, 'fault'); END";
    database.execute_batch(fault)?;
    clock.advance(MINUTE);
    let p2: SignalNumber = P2.parse()?;
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    note_to_self.send(&p2, "menu").await?;
    let stopped = timeout(WAIT, bot).await??;
    database.execute_batch("DROP TRIGGER fault")?;

    let _bot = start(&fake, &folder, &clock).await?;
    let menu = timeout(WAIT, note_to_self.receive()).await??;

    let menu = menu.text.unwrap_or_default();
    assert_eq!(
        (stopped.is_err(), menu.lines().next()),
        (true, Some("1. Open sales (0)"))
    );
    Ok(())
}

#[tokio::test]
async fn bb_stopped_from_8_to_16_march_returns_the_payout_batch_at_that_start_and_none_at_the_next()
-> Result<(), Box<dyn Error>> {
    let (fake, folder) = stopped_after_a_purchase(march(7, 10, 0)).await?;
    let mut returned = vec![];
    for started in [march(8, 14, 0), march(16, 10, 0), march(16, 11, 0)] {
        let bot = start(&fake, &folder, &FakeClock::new(started)).await?;
        returned.push(batches_after_menu(&fake, &folder).await?);
        bot.abort();
        let _ = bot.await;
    }
    let one = vec![batch(LOT_1, &[THE_PURCHASE])];
    assert_eq!(returned, [vec![], one.clone(), one]);
    Ok(())
}

#[tokio::test]
async fn a_purchase_confirmed_on_9_march_is_in_no_payout_batch_at_a_start_that_day_and_in_the_one_on_15_march()
-> Result<(), Box<dyn Error>> {
    let (fake, folder) = stopped_after_a_purchase(march(9, 10, 0)).await?;
    let clock = FakeClock::new(march(9, 12, 0));
    let _bot = start(&fake, &folder, &clock).await?;
    let at_the_start = batches_after_menu(&fake, &folder).await?;

    clock.advance(MINUTE * ((6 * 24 + 3) * 60));

    assert_eq!(
        (at_the_start, batches_once_returned(&folder).await),
        (vec![], vec![batch(LOT_1, &[THE_PURCHASE])])
    );
    Ok(())
}
