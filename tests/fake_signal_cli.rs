mod onboarded;
mod sends;
mod support;
mod wren;

use std::convert::Infallible;
use std::error::Error;
use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use age::secrecy::ExposeSecret;
use bitcoin_buddy::adapters::clock::SystemClock;
use bitcoin_buddy::adapters::price_oracle::NoSpot;
use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::adapters::sqlite::Database;
use bitcoin_buddy::application::{BackupHolder, BackupKey, Bb, restore};
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeClock, FakeSignalCli, FixedSpot, Sent, terminal};
use bitcoin_buddy::domain::currency::Currency;
use bitcoin_buddy::domain::fiat_account::{FiatAccountId, FiatAccounts};
use bitcoin_buddy::domain::lot::{
    CustodyMode, ExternalSale, Lot, LotId, Offering, Recorded, SaleState, Screenshot, Sending, Time,
};
use bitcoin_buddy::domain::money::{FiatPerBitcoin, Sats};
use bitcoin_buddy::domain::{Attachment, File, Message, NewP1, Sender, SignalNumber};
use bitcoin_buddy::ports::{Clock, OffsetFromUtc, PriceOracle};
use onboarded::{add_onboarded, finish_onboarding};
use sends::answer_sends;
use support::Folder;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, duplex};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout};
use wren::{WREN, wren};

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const P1_WHO_LEAVES_SIGNAL: &str = "+910000000002";
const HOLDER: &str = "+910000000005";
const NEITHER_P2_NOR_A_P1: &str = "+910000000009";
const SCREEN_WAIT: Duration = Duration::from_secs(4);
const QUIET: Duration = Duration::from_secs(2);
const WITHIN_5_TO_7_SECONDS: RangeInclusive<Duration> =
    Duration::from_secs(5)..=Duration::from_secs(7);

const P1_MENU_THEN_BLANK_LINE: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat

";

const P2_MAIN_MENU: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const P2_MAIN_MENU_THEN_BLANK_LINE: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk

";

const TO_BE_IMPLEMENTED_ON_P2_MAIN: &str = "\
To be implemented.

1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk";

const P1_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const MORE_MENU: &str = "\
1. Refer a friend
0. Go back";

const COMMENT_MENU: &str = "\
6/7 Add a comment? You can skip it.

1. Enter
2. Skip
0. Go back";

const SCREENSHOT_PROMPT_AGAIN: &str = "\
That was not accepted.
5/7 Send a screenshot of the base price.

0. Go back";

const FILE_PROMPT_AGAIN: &str = "\
That was not accepted.
2/3 Send the file.

0. Go back";

const WELCOME: &str = "\
Hi Ada,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 3%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and I hold your sats until you ask for them. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.";

const ADA_S_FIRST_STEP: &str = "\
Ada, welcome to bitcoin.

1/5 Buy the same amount every month (a SIP). Don't time the market: buying low to sell high usually ends the other way round.
Reply: SIP";

const MARKED_I_VE_PAID_46480: &str = "\
⏳ Waiting for me to confirm your Rs. 46,480 to p2-lot@fixture.

This may take a few minutes to a few hours. You'll get a message when I confirm it.";

const WREN_S_ALERT: &str = "\
Wren marked Rs. 46,480 as paid.
Check p2-lot@fixture.

1. Confirm fiat
2. Cancel
0. Go back";

const OPEN_SALES: &str = "\
Choose the sale to open.

1. Wren — Rs. 46,480
0. Go back";

const PAY_10000: &str = "\
Pay Rs. 10,000 to p2-lot@fixture.

1. I've paid
2. Cancel";

const MARKED_I_VE_PAID_10000: &str = "\
⏳ Waiting for me to confirm your Rs. 10,000 to p2-lot@fixture.

This may take a few minutes to a few hours. You'll get a message when I confirm it.";

const I_CANCELLED_10000: &str = "\
I cancelled your sale of Rs. 10,000. Do not pay it. If you already paid, message me.
trade or buy opens the menu";

const SENDING_TO_2_FRIENDS: &str = "\
Sending to 2 friends. The result comes when the last one is done.
Total friends: 2

1. Add
2. Open a friend
3. Announce
0. Go back";

const SET_THE_HOLDER: &str = "No backup sent. Set the backup holder in Desk → Backups.";
const MAY_BE_DELETED: &str = "Backup sent, but Signal may delete it. Turn off disappearing messages in the backup holder's chat, then back up again in Desk → Backups.";

const ADD_ADA: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1 1";
const ADD_ADA_AND_BEA: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1 1 \
    1 +910000000002 Bea East 5 2 5000 2 1";

const ADA_BEA_AND_CID_WITH_BEA_DEACTIVATED: &str = "menu 4 1 +910000000001 Ada North 3 2 10000 1 1 \
    1 +910000000002 Bea East 5 2 5000 2 1 \
    1 +910000000003 Cid West 3 1 2 50% 10000 1 1 2 2 2 1";

const RATE_PNG: &[u8] = b"\x89PNG\r\n\x1a\nrate";
const NOTE_PNG: &[u8] = b"\x89PNG\r\n\x1a\nnote";
const RATES_PDF: &[u8] = b"%PDF-1.7\nrates";

const TO_THE_SCREENSHOT_PROMPT: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 1";
const TO_THE_CONFIRM: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2";
const WORKED_LOT_RECORDED: &str = "menu 3 1 1066666 7500000 8000000 1 p2-lot@fixture 2 2 1";
const TO_THE_SECOND_LOTS_CONFIRM: &str = "menu 3 1 266666 7500000 8000000 1 p2-lot@fixture 2 2";

const LOT_1_RECORDED: &str = "\
Lot 1 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back";

type Bot = JoinHandle<Result<Infallible, bot::Error>>;

/// The desk in `folder`, where P2 picked rupees.
fn desk(folder: &Folder) -> Result<Bb, Box<dyn Error>> {
    let mut bb = Bb::open(&folder.path().join("bitcoin-buddy.db"))?;
    bb.set_desk_currency(Currency::Rupees)?;
    Ok(bb)
}

async fn start(fake: &FakeSignalCli, folder: &Folder) -> Result<Bot, Box<dyn Error>> {
    start_on(fake, folder, SystemClock, NoSpot).await
}

async fn start_on(
    fake: &FakeSignalCli,
    folder: &Folder,
    clock: impl Clock + 'static,
    oracle: impl PriceOracle + 'static,
) -> Result<Bot, Box<dyn Error>> {
    let bb = desk(folder)?;
    let signal = SignalCli::connect(fake.url()).await?;
    Ok(tokio::spawn(bot::serve(signal, bb, clock, oracle)))
}

/// 1 March at `hour`:`minute`.
fn at(hour: i64, minute: i64) -> Time {
    Time((hour * 60 + minute) * 60_000)
}

/// A backup key, backup holder `+910000000005`, a backup made at 1 March 14:00 and sent, and the
/// worked lot recorded at 1 March 15:00, with BB stopped.
fn the_worked_lot_recorded_at_1500_after_a_backup_sent_at_1400(
    folder: &Folder,
    p2: &SignalNumber,
) -> Result<age::x25519::Identity, Box<dyn Error>> {
    let mut bb = desk(folder)?;
    let secret = age::x25519::Identity::generate();
    bb.set_backup_key(&secret.to_public().to_string().parse::<BackupKey>().unwrap())?;
    bb.set_backup_holder(&BackupHolder::new(HOLDER.parse()?, p2).unwrap())?;
    bb.backup_due(at(14, 0))?;
    answer_sends(&mut bb);
    p2_wrote_at(&mut bb, p2, WORKED_LOT_RECORDED, at(15, 0))?;
    Ok(secret)
}

fn a_send_now_sale() -> ExternalSale {
    ExternalSale {
        fiat_account: FiatAccountId(0),
        fiat: 4_000.into(),
        sats: 50_000.into(),
        send: Sending::Now {
            recipient: "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"
                .parse()
                .unwrap(),
        },
        note: None,
    }
}

fn p2_wrote_at(
    bb: &mut Bb,
    p2: &SignalNumber,
    messages: &str,
    now: Time,
) -> Result<(), Box<dyn Error>> {
    for text in messages.split(' ') {
        let message = Message {
            sender: Sender::P2(p2.clone()),
            text: Some(text.to_owned()),
            files: vec![],
        };
        bb.receive(&message, &FakeClock::new(now), &NoSpot)?;
        answer_sends(bb);
    }
    Ok(())
}

/// Wren on the pay screen of an open sale of fiat 46,480 on the worked lot, with BB stopped.
fn wren_on_the_pay_screen_of_46480(
    folder: &Folder,
    p2: &SignalNumber,
) -> Result<(), Box<dyn Error>> {
    let mut bb = desk(folder)?;
    bb.add_p1(wren())?.ok_or("Wren is not added")?;
    p2_wrote_at(&mut bb, p2, WORKED_LOT_RECORDED, Time(0))?;
    let oracle = FixedSpot::new(Some(FiatPerBitcoin::per_bitcoin(8_000_000.into())?));
    let onboarding = [
        "trade",
        "sip",
        "4 years",
        "Bitcoin only",
        "Signal only",
        "I hold it",
    ];
    let sale = [
        "trade",
        "1",
        "5",
        "46480",
        "1",
        "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh",
    ];
    for text in onboarding.into_iter().chain(sale) {
        let message = Message {
            sender: Sender::Other(WREN.parse()?),
            text: Some(text.to_owned()),
            files: vec![],
        };
        bb.receive(&message, &FakeClock::new(Time(0)), &oracle)?;
        answer_sends(&mut bb);
    }
    Ok(())
}

/// Ada, in custody mode, on an offer of fiat 10,000, with BB stopped. P2 has written to BB, so an
/// I've-paid alert has a recipient.
fn ada_on_an_offer_of_10000(folder: &Folder, p2: &SignalNumber) -> Result<(), Box<dyn Error>> {
    let mut bb = desk(folder)?;
    p2_wrote_at(&mut bb, p2, "menu", Time(0))?;
    let ada = NewP1 {
        signal_number: P1.parse()?,
        display_name: "Ada".to_owned(),
        nickname: "North".to_owned(),
        base_premium: "3%".parse().unwrap(),
        default_trade_amount: 10_000.into(),
        custody_mode: CustodyMode::Custody,
        ..wren()
    };
    add_onboarded(&mut bb, ada);
    let rate_png = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    let offered_lot = Recorded {
        net_sats: 1_066_666.into(),
        acquisition_price: FiatPerBitcoin::per_bitcoin(7_500_000.into())?,
        purchase_cost: 80_000.into(),
        base_price: FiatPerBitcoin::per_bitcoin(8_000_000.into())?,
        fiat_accounts: FiatAccounts::one("p2-lot@fixture"),
        offering: Offering::Offered(Screenshot::try_from(&rate_png).unwrap()),
        comment: None,
    };
    bb.record_lot(offered_lot, Time(0))?;
    answer_sends(&mut bb);
    Ok(())
}

fn open_sales_and_sends_to_p2(
    folder: &Folder,
    fake: &FakeSignalCli,
    p2: &SignalNumber,
) -> Result<(Vec<SaleState>, Vec<String>), Box<dyn Error>> {
    let file = Database::open(&folder.path().join("bitcoin-buddy.db"))?;
    let lot = file.lot(LotId(1))?.ok_or("lot 1 is recorded")?;
    let open = lot.open_sales();
    let states = open.filter_map(|(id, _)| lot.sale_state(id)).collect();
    let sent = fake.sent().into_iter();
    let to_p2 = sent.filter(|sent| sent.from == *p2 && sent.to == *p2);
    Ok((states, to_p2.map(|sent| sent.body).collect()))
}

fn ada_bea_and_cid_with_bea_deactivated(
    folder: &Folder,
    p2: &SignalNumber,
) -> Result<(), Box<dyn Error>> {
    let mut bb = desk(folder)?;
    p2_wrote_at(&mut bb, p2, ADA_BEA_AND_CID_WITH_BEA_DEACTIVATED, Time(0))
}

/// The lots that the first backup sent to `holder` holds.
fn restored_from_the_backup(
    fake: &FakeSignalCli,
    holder: &SignalNumber,
    secret: &age::x25519::Identity,
) -> Result<Vec<(LotId, Lot)>, Box<dyn Error>> {
    let sent = fake.sent().into_iter().find(|sent| sent.to == *holder);
    let backup = sent.ok_or("no send to the backup holder")?;
    let [file] = backup.files.as_slice() else {
        return Err("the backup has one file".into());
    };
    let restored = Folder::fresh();
    let database = restored.path().join("bitcoin-buddy.db");
    let secret_key = secret.to_string();
    restore(
        &database,
        &file.bytes,
        secret_key.expose_secret().as_bytes(),
    )?;
    Ok(Bb::open(&database)?.lots()?)
}

async fn stop(bot: Bot) {
    bot.abort();
    let _ = bot.await;
}

async fn next_body(signal: &mut SignalCli) -> Result<String, Box<dyn Error>> {
    let message = timeout(SCREEN_WAIT, signal.receive()).await??;
    Ok(message.text.unwrap_or_default())
}

async fn next_in_note_to_self(signal: &mut SignalCli) -> Result<Message, Box<dyn Error>> {
    loop {
        let message = signal.receive().await?;
        if matches!(message.sender, Sender::P2(_)) {
            return Ok(message);
        }
    }
}

async fn note_to_self_after(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
    messages: &str,
) -> Result<SignalCli, Box<dyn Error>> {
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    for text in messages.split(' ') {
        note_to_self.send(p2, text).await?;
        next_body(&mut note_to_self).await?;
    }
    Ok(note_to_self)
}

async fn p2_adds(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
    messages: &str,
) -> Result<(), Box<dyn Error>> {
    note_to_self_after(fake, p2, messages).await.map(drop)
}

async fn finishes_onboarding(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
    number: &str,
    fifth: &str,
) -> Result<(), Box<dyn Error>> {
    let mut p1 = SignalCli::connect_as(fake.url(), number.parse()?).await?;
    for text in [
        "trade",
        "sip",
        "4 years",
        "Bitcoin only",
        "Signal only",
        fifth,
    ] {
        p1.send(p2, text).await?;
        next_body(&mut p1).await?;
    }
    Ok(())
}

async fn p2_adds_ada_onboarded(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
) -> Result<(), Box<dyn Error>> {
    p2_adds(fake, p2, ADD_ADA).await?;
    finishes_onboarding(fake, p2, P1, "You hold it").await
}

async fn note_to_self_at_the_screenshot_prompt(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
) -> Result<SignalCli, Box<dyn Error>> {
    note_to_self_after(fake, p2, TO_THE_SCREENSHOT_PROMPT).await
}

/// Both files have bytes. Returns when the message was delivered.
fn deliver_spot_png_and_rate_png(fake: &FakeSignalCli) -> Instant {
    fake.hold_attachment("3e6a90d4.png", RATE_PNG);
    fake.hold_attachment("9bd8f2c1.png", RATE_PNG);
    let delivered = Instant::now();
    fake.send_files_in_note_to_self_from_p2s_phone(&[
        ("3e6a90d4.png", Some("spot.png"), "image/png"),
        ("9bd8f2c1.png", Some("rate.png"), "image/png"),
    ]);
    delivered
}

/// The screen after P2's message with files, and how long after `delivered` it came.
async fn next_screen_after_the_files(
    note_to_self: &mut SignalCli,
    delivered: Instant,
) -> Result<(String, Duration), Box<dyn Error>> {
    next_body(note_to_self).await?;
    let within = Duration::from_secs(9);
    let screen = timeout(within, note_to_self.receive()).await??;
    Ok((screen.text.unwrap_or_default(), delivered.elapsed()))
}

async fn screenshot_on_the_confirm(
    note_to_self: &mut SignalCli,
    p2: &SignalNumber,
) -> Result<String, Box<dyn Error>> {
    note_to_self.send(p2, "2").await?;
    let confirm = next_body(note_to_self).await?;
    let screenshot = confirm.lines().find(|line| line.starts_with("Screenshot"));
    Ok(screenshot.unwrap_or_default().to_owned())
}

async fn note_to_self_at_announce_s_file_prompt(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
) -> Result<SignalCli, Box<dyn Error>> {
    let mut note_to_self = note_to_self_after(fake, p2, "menu 4 3").await?;
    for text in ["Desk note", "1"] {
        note_to_self.send(p2, text).await?;
        next_body(&mut note_to_self).await?;
    }
    Ok(note_to_self)
}

async fn nothing_within_quiet(signal: &mut SignalCli) -> bool {
    timeout(QUIET, signal.receive()).await.is_err()
}

async fn type_on_p2s_phone(
    fake: &FakeSignalCli,
    note_to_self: &mut SignalCli,
    p2: &SignalNumber,
    text: &str,
) -> Result<(), Box<dyn Error>> {
    fake.send_from_p2s_phone(p2, text);
    next_body(note_to_self).await?;
    Ok(())
}

#[tokio::test]
async fn trade_from_a_p1_terminal_shows_the_p1_menu() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    let (mut keyboard, stdin) = duplex(64);
    let (stdout, mut screen) = duplex(1024);
    let _terminal = tokio::spawn(terminal::run(p1, p2, BufReader::new(stdin), stdout));

    keyboard.write_all(b"trade\n").await?;
    drop(keyboard);

    let mut shown = String::new();
    timeout(SCREEN_WAIT, screen.read_to_string(&mut shown)).await??;
    assert_eq!(shown, P1_MENU_THEN_BLANK_LINE);
    Ok(())
}

#[tokio::test]
async fn trade_posted_in_a_signal_group_chat_gets_no_reply() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    let (mut keyboard, stdin) = duplex(64);
    let (stdout, mut screen) = duplex(1024);
    let _terminal = tokio::spawn(terminal::run(p1, p2, BufReader::new(stdin), stdout));

    fake.post_in_signal_group_chat(&P1.parse()?, "trade");
    keyboard.write_all(b"trade\n").await?;
    drop(keyboard);

    let mut shown = String::new();
    timeout(SCREEN_WAIT, screen.read_to_string(&mut shown)).await??;
    assert_eq!(shown, P1_MENU_THEN_BLANK_LINE);
    Ok(())
}

#[tokio::test]
async fn messages_that_reach_p2_before_signal_cli_answers_the_send_that_showed_the_menu_are_skipped()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    fake.hold_answers_to_p2_sends();
    p1.send(&p2, "trade").await?;
    next_body(&mut p1).await?;

    p1.send(&p2, "5").await?;
    p1.send(&p2, "1").await?;
    fake.answer_held_sends();

    let skipped = nothing_within_quiet(&mut p1).await;
    p1.send(&p2, "5").await?;
    assert_eq!(
        (skipped, next_body(&mut p1).await?.as_str()),
        (true, MORE_MENU)
    );
    Ok(())
}

#[tokio::test]
async fn a_rejected_send_does_not_stop_the_bot() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    p2_adds(&fake, &p2, ADD_ADA_AND_BEA).await?;
    finishes_onboarding(&fake, &p2, P1, "You hold it").await?;
    finishes_onboarding(&fake, &p2, P1_WHO_LEAVES_SIGNAL, "I hold it").await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    let leaver: SignalNumber = P1_WHO_LEAVES_SIGNAL.parse()?;
    let mut p1_who_leaves = SignalCli::connect_as(fake.url(), leaver.clone()).await?;
    fake.hold_answers_to_p2_sends();
    p1.send(&p2, "trade").await?;
    next_body(&mut p1).await?;
    p1_who_leaves.send(&p2, "trade").await?;
    fake.leave_signal(&leaver);
    fake.answer_held_sends();

    p1.send(&p2, "5").await?;

    let reply = next_body(&mut p1).await?;
    assert_eq!(
        (fake.sent_off_signal(), reply.as_str()),
        (
            vec![Sent {
                from: p2,
                to: leaver,
                body: P1_MENU.to_owned(),
                files: vec![],
            }],
            MORE_MENU
        )
    );
    Ok(())
}

#[tokio::test]
async fn trade_from_a_terminal_subscribed_as_910000000009_gets_no_reply()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let neither = SignalCli::connect_as(fake.url(), NEITHER_P2_NOR_A_P1.parse()?).await?;
    let (mut keyboard, stdin) = duplex(64);
    let (stdout, mut screen) = duplex(1024);
    let _terminal = tokio::spawn(terminal::run(neither, p2, BufReader::new(stdin), stdout));

    keyboard.write_all(b"trade\n").await?;
    drop(keyboard);

    let mut shown = String::new();
    timeout(SCREEN_WAIT, screen.read_to_string(&mut shown)).await??;
    assert_eq!(shown, "");
    Ok(())
}

#[tokio::test]
async fn menu_from_a_p2_terminal_in_note_to_self_shows_the_p2_main_menu()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    let (mut keyboard, stdin) = duplex(64);
    let (stdout, mut screen) = duplex(1024);
    let _terminal = tokio::spawn(terminal::run(
        note_to_self,
        p2,
        BufReader::new(stdin),
        stdout,
    ));

    keyboard.write_all(b"menu\n").await?;
    drop(keyboard);

    let mut shown = String::new();
    timeout(SCREEN_WAIT, screen.read_to_string(&mut shown)).await??;
    assert_eq!(shown, P2_MAIN_MENU_THEN_BLANK_LINE);
    Ok(())
}

#[tokio::test]
async fn a_message_p2_sent_another_number_from_p2s_phone_gets_no_reply()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    let (mut keyboard, stdin) = duplex(64);
    let (stdout, mut screen) = duplex(1024);
    let _terminal = tokio::spawn(terminal::run(
        note_to_self,
        p2,
        BufReader::new(stdin),
        stdout,
    ));

    fake.send_from_p2s_phone(&P1.parse()?, "1");
    keyboard.write_all(b"menu\n").await?;
    drop(keyboard);

    let mut shown = String::new();
    timeout(SCREEN_WAIT, screen.read_to_string(&mut shown)).await??;
    assert_eq!(shown, P2_MAIN_MENU_THEN_BLANK_LINE);
    Ok(())
}

#[tokio::test]
async fn a_data_message_from_p2s_own_number_gets_no_reply_and_leaves_p2s_screen()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    note_to_self.send(&p2, "menu").await?;
    next_body(&mut note_to_self).await?;

    fake.deliver_data_message_from_p2s_own_number("trade");
    note_to_self.send(&p2, "5").await?;

    assert_eq!(
        next_body(&mut note_to_self).await?,
        TO_BE_IMPLEMENTED_ON_P2_MAIN
    );
    Ok(())
}

#[tokio::test]
async fn a_reply_signal_cli_had_not_answered_is_sent_again_after_a_restart()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    fake.hold_answers_to_p2_sends();
    p1.send(&p2, "trade").await?;
    next_body(&mut p1).await?;
    stop(bot).await;
    fake.answer_held_sends();

    let bot = start(&fake, &folder).await?;
    let again = next_body(&mut p1).await?;
    p1.send(&p2, "5").await?;
    let more = next_body(&mut p1).await?;
    sleep(QUIET).await;
    stop(bot).await;
    let _bot = start(&fake, &folder).await?;
    let nothing_more = timeout(QUIET, p1.receive()).await.is_err();

    assert_eq!(
        (again.as_str(), more.as_str(), nothing_more),
        (P1_MENU, MORE_MENU, true)
    );
    Ok(())
}

#[tokio::test]
async fn an_image_p2_sent_in_note_to_self_from_p2s_phone_at_the_screenshot_prompt_shows_the_comment_menu()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    fake.hold_attachment("9bd8f2c1.png", RATE_PNG);

    fake.send_file_in_note_to_self_from_p2s_phone("9bd8f2c1.png", Some("rate.png"), "image/png");

    let file_message = timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    let next = next_body(&mut note_to_self).await?;
    let rate_png = File {
        id: "9bd8f2c1.png".to_owned(),
        name: "rate.png".to_owned(),
        content_type: "image/png".to_owned(),
    };
    let sent = Message {
        sender: Sender::P2(p2),
        text: None,
        files: vec![rate_png],
    };
    assert_eq!((file_message, next.as_str()), (sent, COMMENT_MENU));
    Ok(())
}

#[tokio::test]
async fn an_image_with_no_file_name_is_named_by_its_id_on_the_confirm() -> Result<(), Box<dyn Error>>
{
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    fake.hold_attachment("9bd8f2c1.png", RATE_PNG);
    fake.send_file_in_note_to_self_from_p2s_phone("9bd8f2c1.png", None, "image/png");
    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    next_body(&mut note_to_self).await?;

    note_to_self.send(&p2, "2").await?;

    let confirm = next_body(&mut note_to_self).await?;
    let screenshot = confirm.lines().find(|line| line.starts_with("Screenshot"));
    assert_eq!(screenshot, Some("Screenshot: 9bd8f2c1.png"));
    Ok(())
}

#[tokio::test]
async fn an_image_signal_cli_holds_no_bytes_for_repeats_the_screenshot_prompt()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;

    fake.send_file_in_note_to_self_from_p2s_phone("9bd8f2c1.png", Some("rate.png"), "image/png");

    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    assert_eq!(next_body(&mut note_to_self).await?, SCREENSHOT_PROMPT_AGAIN);
    Ok(())
}

#[tokio::test]
async fn of_spot_png_and_rate_png_in_one_message_the_confirm_names_rate_png_the_one_signal_cli_holds()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    fake.hold_attachment("9bd8f2c1.png", RATE_PNG);
    fake.send_files_in_note_to_self_from_p2s_phone(&[
        ("3e6a90d4.png", Some("spot.png"), "image/png"),
        ("9bd8f2c1.png", Some("rate.png"), "image/png"),
    ]);
    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    next_body(&mut note_to_self).await?;

    note_to_self.send(&p2, "2").await?;

    let confirm = next_body(&mut note_to_self).await?;
    let screenshot = confirm.lines().find(|line| line.starts_with("Screenshot"));
    assert_eq!(screenshot, Some("Screenshot: rate.png"));
    Ok(())
}

#[tokio::test]
async fn rate_png_shows_the_comment_menu_after_5_seconds_when_spot_png_before_it_gets_no_answer()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    fake.leave_get_attachment_unanswered();
    fake.answer_get_attachment("9bd8f2c1.png");

    let delivered = deliver_spot_png_and_rate_png(&fake);

    let (menu, waited) = next_screen_after_the_files(&mut note_to_self, delivered).await?;
    let screenshot = screenshot_on_the_confirm(&mut note_to_self, &p2).await?;
    assert_eq!(
        (menu.as_str(), WITHIN_5_TO_7_SECONDS.contains(&waited)),
        (COMMENT_MENU, true),
        "{waited:?}"
    );
    assert_eq!(screenshot, "Screenshot: rate.png");
    Ok(())
}

#[tokio::test]
async fn the_files_of_one_message_share_5_seconds_when_spot_png_is_answered_late_and_rate_png_never()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    fake.leave_get_attachment_unanswered();

    let delivered = deliver_spot_png_and_rate_png(&fake);
    sleep(Duration::from_secs(3)).await;
    fake.answer_get_attachment("3e6a90d4.png");

    let (menu, waited) = next_screen_after_the_files(&mut note_to_self, delivered).await?;
    let screenshot = screenshot_on_the_confirm(&mut note_to_self, &p2).await?;
    assert_eq!(
        (menu.as_str(), WITHIN_5_TO_7_SECONDS.contains(&waited)),
        (COMMENT_MENU, true),
        "{waited:?}"
    );
    assert_eq!(screenshot, "Screenshot: spot.png");
    Ok(())
}

#[tokio::test]
async fn spot_png_answered_after_rate_png_is_still_the_first_file_of_the_message()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    fake.leave_get_attachment_unanswered();
    fake.answer_get_attachment("9bd8f2c1.png");

    let delivered = deliver_spot_png_and_rate_png(&fake);
    sleep(Duration::from_secs(1)).await;
    fake.answer_get_attachment("3e6a90d4.png");

    let (menu, waited) = next_screen_after_the_files(&mut note_to_self, delivered).await?;
    let screenshot = screenshot_on_the_confirm(&mut note_to_self, &p2).await?;
    assert_eq!(
        (menu.as_str(), waited <= SCREEN_WAIT),
        (COMMENT_MENU, true),
        "{waited:?}"
    );
    assert_eq!(screenshot, "Screenshot: spot.png");
    Ok(())
}

#[tokio::test]
async fn two_images_signal_cli_gives_no_answer_for_repeat_the_screenshot_prompt_after_5_seconds_and_a_p1s_5_sent_meanwhile_is_answered()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let mut note_to_self = note_to_self_at_the_screenshot_prompt(&fake, &p2).await?;
    let ada_number: SignalNumber = P1.parse()?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    fake.hold_answers_to_p2_sends_to(&ada_number);
    fake.leave_get_attachment_unanswered();
    ada.send(&p2, "trade").await?;
    next_body(&mut ada).await?;

    let delivered = Instant::now();
    fake.send_files_in_note_to_self_from_p2s_phone(&[
        ("3e6a90d4.png", Some("spot.png"), "image/png"),
        ("9bd8f2c1.png", Some("rate.png"), "image/png"),
    ]);
    fake.answer_held_sends();
    ada.send(&p2, "5").await?;

    timeout(SCREEN_WAIT, next_in_note_to_self(&mut note_to_self)).await??;
    let within = Duration::from_secs(9);
    let prompt = timeout(within, next_in_note_to_self(&mut note_to_self)).await??;
    let waited = delivered.elapsed();
    let more = next_body(&mut ada).await?;
    assert_eq!(
        (
            (Duration::from_secs(5)..=within).contains(&waited),
            prompt.text.as_deref(),
            more.as_str()
        ),
        (true, Some(SCREENSHOT_PROMPT_AGAIN), MORE_MENU)
    );
    Ok(())
}

#[tokio::test]
async fn a_file_from_910000000009_signal_cli_gives_no_answer_for_does_not_delay_the_p1_menu()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let mut ada = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    fake.leave_get_attachment_unanswered();

    let neither = NEITHER_P2_NOR_A_P1.parse()?;
    fake.send_file_to_p2(&neither, "9bd8f2c1.png", "rate.png", "image/png");
    ada.send(&p2, "trade").await?;

    assert_eq!(next_body(&mut ada).await?, P1_MENU);
    Ok(())
}

#[tokio::test]
async fn a_reply_failed_on_the_network_goes_again_after_60_seconds_and_the_next_1_gets_no_reply()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let mut note_to_self = note_to_self_after(&fake, &p2, TO_THE_CONFIRM).await?;
    fake.fail_p2_sends_on_the_network(&p2);

    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "1").await?;
    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "1").await?;
    sleep(QUIET).await;
    fake.stop_failing_p2_sends();
    clock.advance(Duration::from_secs(60));

    let inventory = next_body(&mut note_to_self).await?;
    let nothing_more = nothing_within_quiet(&mut note_to_self).await;
    assert_eq!((inventory.as_str(), nothing_more), (LOT_1_RECORDED, true));
    Ok(())
}

#[tokio::test]
async fn after_a_reply_signal_cli_rejected_the_next_1_gets_no_reply_and_menu_shows_the_p2_main_menu()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_after(&fake, &p2, TO_THE_CONFIRM).await?;
    fake.leave_signal(&p2);

    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "1").await?;
    sleep(QUIET).await;
    fake.put_back_on_signal(&p2);
    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "1").await?;
    let skipped = nothing_within_quiet(&mut note_to_self).await;
    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "menu").await?;

    let menu = next_body(&mut note_to_self).await?;
    let with_the_lot = P2_MAIN_MENU.replace("Inventory (0)", "Inventory (1)");
    assert_eq!((skipped, menu), (true, with_the_lot));
    Ok(())
}

#[tokio::test]
async fn a_p1_already_subscribed_receives_the_welcome_when_p2_adds_them()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut ada = SignalCli::connect_as(fake.url(), P1.parse()?).await?;

    let _note_to_self = note_to_self_after(&fake, &p2, ADD_ADA).await?;

    assert_eq!(next_body(&mut ada).await?, WELCOME);
    Ok(())
}

#[tokio::test]
async fn a_stop_right_after_the_write_that_adds_ada_sends_the_welcome_once_after_a_restart()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    let mut bb = desk(&folder)?;
    let from_p2 = |text: &str| Message {
        sender: Sender::P2(p2.clone()),
        text: Some(text.to_owned()),
        files: vec![],
    };
    let (to_the_confirm, confirm) = ADD_ADA.rsplit_once(' ').ok_or("no confirm")?;
    for text in to_the_confirm.split(' ') {
        bb.receive(&from_p2(text), &FakeClock::new(Time(0)), &NoSpot)?;
        answer_sends(&mut bb);
    }
    bb.receive(&from_p2(confirm), &FakeClock::new(Time(0)), &NoSpot)?;
    drop(bb);

    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let welcome = next_body(&mut ada).await?;
    next_body(&mut note_to_self).await?;
    let to_ada: Vec<_> = fake
        .sent()
        .into_iter()
        .filter(|sent| sent.to == ada_number)
        .collect();
    let sent = Sent {
        from: p2,
        to: ada_number,
        body: WELCOME.to_owned(),
        files: vec![],
    };
    assert_eq!((welcome.as_str(), to_ada), (WELCOME, vec![sent]));
    Ok(())
}

#[tokio::test]
async fn a_welcome_failed_on_the_network_is_kept_and_goes_before_the_first_onboarding_step_trade_shows()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    fake.fail_p2_sends_on_the_network(&ada_number);
    let mut note_to_self = note_to_self_after(&fake, &p2, ADD_ADA).await?;

    note_to_self.send(&p2, "menu").await?;
    let menu = next_body(&mut note_to_self).await?;
    ada.send(&p2, "trade").await?;
    fake.stop_failing_p2_sends();
    clock.advance(Duration::from_secs(59));
    let nothing_yet = nothing_within_quiet(&mut ada).await;
    clock.advance(Duration::from_secs(1));

    let (welcome, step) = (next_body(&mut ada).await?, next_body(&mut ada).await?);
    let welcomes = fake
        .sent()
        .into_iter()
        .filter(|sent| sent.to == ada_number && sent.body == WELCOME);
    assert_eq!(
        (
            menu.as_str(),
            nothing_yet,
            welcome.as_str(),
            step.as_str(),
            welcomes.count()
        ),
        (
            P2_MAIN_MENU.replace("Friends (0)", "Friends (1)").as_str(),
            true,
            WELCOME,
            ADA_S_FIRST_STEP,
            2
        )
    );
    Ok(())
}

#[tokio::test]
async fn the_bot_with_the_fixed_spot_fake_at_8000000_shows_that_spot_on_a_p1s_check_bitcoin_price()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let wren_number: SignalNumber = WREN.parse()?;
    let folder = Folder::fresh();
    add_onboarded(&mut desk(&folder)?, wren());
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut wren = SignalCli::connect_as(fake.url(), wren_number).await?;
    let oracle = FixedSpot::new(Some(FiatPerBitcoin::per_bitcoin(8_000_000.into())?));
    let _bot = start_on(&fake, &folder, FakeClock::new(Time(0)), oracle).await?;
    wren.send(&p2, "trade").await?;
    next_body(&mut wren).await?;

    wren.send(&p2, "2").await?;

    let reply = next_body(&mut wren).await?;
    assert_eq!(
        reply.lines().next(),
        Some("Spot: Rs. 80,00,000 per bitcoin")
    );
    Ok(())
}

#[tokio::test]
async fn a_backup_reaches_the_backup_holder_as_its_file_and_p2_gets_the_warning_when_that_chat_has_disappearing_messages_on()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let holder: SignalNumber = HOLDER.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    fake.set_message_timer(&holder, 86_400);
    let _bot = start(&fake, &folder).await?;
    let secret = age::x25519::Identity::generate();
    let mut note_to_self = note_to_self_after(&fake, &p2, "menu 6 5 1").await?;

    note_to_self
        .send(&p2, &secret.to_public().to_string())
        .await?;
    next_body(&mut note_to_self).await?;
    let reminder = next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, "2").await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, HOLDER).await?;
    next_body(&mut note_to_self).await?;
    let warning = next_body(&mut note_to_self).await?;

    let sent = fake.sent().into_iter().find(|sent| sent.to == holder);
    let backup = sent.ok_or("no send to the backup holder")?;
    let [file] = backup.files.as_slice() else {
        return Err("the backup has one file".into());
    };
    let database = age::decrypt(&secret, &file.bytes)?;
    assert_eq!(
        (
            reminder.as_str(),
            backup.body.as_str(),
            file.name.as_str(),
            database.starts_with(b"SQLite format 3"),
            warning.as_str()
        ),
        (
            SET_THE_HOLDER,
            "Backup",
            "bitcoin-buddy-backup.age",
            true,
            MAY_BE_DELETED
        )
    );
    Ok(())
}

#[tokio::test]
async fn a_rejected_read_of_the_backup_holders_chat_timer_sends_p2_no_warning_and_leaves_the_backup_sent()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let holder: SignalNumber = HOLDER.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    fake.set_message_timer(&holder, 86_400);
    fake.reject_list_contacts();
    let bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let secret = age::x25519::Identity::generate();
    let key = secret.to_public().to_string();
    let mut note_to_self = note_to_self_after(&fake, &p2, &format!("menu 6 5 1 {key}")).await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, "2").await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, HOLDER).await?;
    next_body(&mut note_to_self).await?;
    let warned = !nothing_within_quiet(&mut note_to_self).await;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;

    p1.send(&p2, "trade").await?;
    let menu = next_body(&mut p1).await?;
    stop(bot).await;
    let _bot = start(&fake, &folder).await?;
    p1.send(&p2, "trade").await?;
    next_body(&mut p1).await?;
    let backups = fake.sent().iter().filter(|sent| sent.to == holder).count();
    assert_eq!((menu.as_str(), warned, backups), (P1_MENU, false, 1));
    Ok(())
}

#[tokio::test]
async fn a_trade_that_reaches_bb_during_the_timer_read_gets_the_p1_menu_after_the_connection_closes_and_bb_starts_again()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    fake.hold_list_contacts();
    let bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let key = age::x25519::Identity::generate().to_public().to_string();
    let mut note_to_self = note_to_self_after(&fake, &p2, &format!("menu 6 5 1 {key}")).await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, "2").await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, HOLDER).await?;
    next_body(&mut note_to_self).await?;
    timeout(SCREEN_WAIT, async {
        while !fake.holds_list_contacts() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    p1.send(&p2, "trade").await?;
    next_body(&mut note_to_self).await?;

    drop(fake);
    let _ = timeout(SCREEN_WAIT, bot).await;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    let _bot = start(&fake, &folder).await?;
    assert_eq!(next_body(&mut p1).await?, P1_MENU);
    Ok(())
}

#[tokio::test]
async fn a_trade_that_reaches_bb_during_the_timer_read_gets_the_p1_menu_after_bb_is_killed_and_starts_again()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    fake.hold_list_contacts();
    let bot = start(&fake, &folder).await?;
    p2_adds_ada_onboarded(&fake, &p2).await?;
    let key = age::x25519::Identity::generate().to_public().to_string();
    let mut note_to_self = note_to_self_after(&fake, &p2, &format!("menu 6 5 1 {key}")).await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, "2").await?;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, HOLDER).await?;
    next_body(&mut note_to_self).await?;
    timeout(SCREEN_WAIT, async {
        while !fake.holds_list_contacts() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    p1.send(&p2, "trade").await?;
    next_body(&mut note_to_self).await?;
    sleep(Duration::from_millis(200)).await;

    stop(bot).await;
    let _bot = start(&fake, &folder).await?;
    assert_eq!(next_body(&mut p1).await?, P1_MENU);
    Ok(())
}

#[tokio::test]
async fn with_no_message_a_backup_goes_to_the_backup_holder_when_the_clock_moves_from_1559_to_1600()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    the_worked_lot_recorded_at_1500_after_a_backup_sent_at_1400(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2).await?;
    let mut holder = SignalCli::connect_as(fake.url(), HOLDER.parse()?).await?;
    let clock = FakeClock::new(at(15, 59));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let nothing_at_1559 = nothing_within_quiet(&mut holder).await;

    clock.advance(Duration::from_secs(60));

    let backup = timeout(SCREEN_WAIT, holder.receive())
        .await
        .ok()
        .transpose()?;
    let body = backup.and_then(|message| message.text);
    assert_eq!((nothing_at_1559, body.as_deref()), (true, Some("Backup")));
    Ok(())
}

#[tokio::test]
async fn a_backup_goes_to_the_backup_holder_when_it_falls_due_while_a_kept_send_waits_to_go_again()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    the_worked_lot_recorded_at_1500_after_a_backup_sent_at_1400(&folder, &p2)?;
    let mut bb = desk(&folder)?;
    p2_wrote_at(&mut bb, &p2, ADD_ADA, at(15, 0))?;
    drop(bb);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    let mut holder = SignalCli::connect_as(fake.url(), HOLDER.parse()?).await?;
    fake.fail_p2_sends_on_the_network(&ada_number);
    let clock = FakeClock::new(at(15, 59));
    clock.advance(Duration::from_secs(30));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    ada.send(&p2, "trade").await?;
    let nothing_at_155930 = nothing_within_quiet(&mut holder).await;

    clock.advance(Duration::from_secs(30));

    let backup = timeout(SCREEN_WAIT, holder.receive())
        .await
        .ok()
        .transpose()?;
    let body = backup.and_then(|message| message.text);
    assert_eq!((nothing_at_155930, body.as_deref()), (true, Some("Backup")));
    Ok(())
}

#[tokio::test]
async fn a_backup_falling_due_while_another_send_waits_for_signal_clis_answer_gives_the_worked_lot_and_not_the_second_lot_when_restored()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let holder_number: SignalNumber = HOLDER.parse()?;
    let folder = Folder::fresh();
    let secret = the_worked_lot_recorded_at_1500_after_a_backup_sent_at_1400(&folder, &p2)?;
    let mut bb = desk(&folder)?;
    let to_the_confirm = format!("{ADD_ADA} {TO_THE_SECOND_LOTS_CONFIRM}");
    p2_wrote_at(&mut bb, &p2, &to_the_confirm, at(15, 0))?;
    drop(bb);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    let mut holder = SignalCli::connect_as(fake.url(), holder_number.clone()).await?;
    let clock = FakeClock::new(at(15, 59));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    fake.hold_answers_to_p2_sends();
    ada.send(&p2, "trade").await?;
    next_body(&mut ada).await?;

    clock.advance(Duration::from_secs(60));
    sleep(QUIET).await;
    clock.advance(Duration::from_secs(60));
    fake.send_from_p2s_phone(&p2, "1");
    sleep(QUIET).await;
    clock.advance(Duration::from_secs(60));
    fake.answer_held_sends();

    next_body(&mut holder).await?;
    let lots = restored_from_the_backup(&fake, &holder_number, &secret)?;
    let net_sats: Vec<_> = lots.iter().map(|(_, lot)| lot.net_sats()).collect();
    assert_eq!(net_sats, [Sats::from(1_066_666)]);
    Ok(())
}

#[tokio::test]
async fn a_backup_due_with_a_payout_batch_holds_that_batch() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let holder_number: SignalNumber = HOLDER.parse()?;
    let folder = Folder::fresh();
    let secret = the_worked_lot_recorded_at_1500_after_a_backup_sent_at_1400(&folder, &p2)?;
    let mut bb = desk(&folder)?;
    bb.record_external_sale(LotId(1), a_send_now_sale(), at(16, 0))?;
    drop(bb);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2).await?;
    let mut holder = SignalCli::connect_as(fake.url(), holder_number.clone()).await?;
    let on_8_march_at_1500 = FakeClock::new(at(7 * 24 + 15, 0));
    let _bot = start_on(&fake, &folder, on_8_march_at_1500, NoSpot).await?;
    next_body(&mut holder).await?;

    let lots = restored_from_the_backup(&fake, &holder_number, &secret)?;
    let batches = lots[0].1.unacknowledged_payout_batches();
    assert_eq!(batches.count(), 1);
    Ok(())
}

/// A clock that moves one millisecond each time BB reads it.
struct MovesAtEachRead(AtomicI64);

impl Clock for MovesAtEachRead {
    fn now(&self) -> Time {
        Time(self.0.fetch_add(1, Ordering::Relaxed))
    }

    fn at(&self, _: Time) -> impl Future<Output = ()> + Send {
        sleep(Duration::from_millis(1))
    }

    fn offset_from_utc(&self, _: Time) -> OffsetFromUtc {
        OffsetFromUtc::from_seconds((5 * 60 + 30) * 60)
    }
}

#[tokio::test]
async fn a_backup_and_a_payout_batch_that_fall_due_at_1500_go_in_that_order_whenever_bb_reads_the_clock()
-> Result<(), Box<dyn Error>> {
    let on_8_march = 7 * 24;
    for reads_before_1500 in 1..=4 {
        let p2: SignalNumber = P2.parse()?;
        let holder_number: SignalNumber = HOLDER.parse()?;
        let folder = Folder::fresh();
        let secret = the_worked_lot_recorded_at_1500_after_a_backup_sent_at_1400(&folder, &p2)?;
        let mut bb = desk(&folder)?;
        bb.backup_due(at(16, 0))?;
        answer_sends(&mut bb);
        bb.record_external_sale(LotId(1), a_send_now_sale(), at(on_8_march + 14, 0))?;
        drop(bb);
        let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2).await?;
        let mut holder = SignalCli::connect_as(fake.url(), holder_number.clone()).await?;
        let start = at(on_8_march + 15, 0).0 - reads_before_1500;
        let clock = MovesAtEachRead(AtomicI64::new(start));
        let _bot = start_on(&fake, &folder, clock, NoSpot).await?;
        next_body(&mut holder).await?;

        let lots = restored_from_the_backup(&fake, &holder_number, &secret)?;
        let batches = lots[0].1.unacknowledged_payout_batches();
        assert_eq!(batches.count(), 1, "{reads_before_1500} reads before 15:00");
    }
    Ok(())
}

#[tokio::test]
async fn p2s_0_on_the_i_ve_paid_alert_gets_no_reply_until_signal_cli_answers_the_alert_and_then_shows_open_sales()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    wren_on_the_pay_screen_of_46480(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut wren = SignalCli::connect_as(fake.url(), WREN.parse()?).await?;
    let mut note_to_self = note_to_self_after(&fake, &p2, "menu").await?;
    fake.hold_answers_to_p2_sends_to(&p2);

    wren.send(&p2, "1").await?;
    let alert = timeout(SCREEN_WAIT, next_in_note_to_self(&mut note_to_self)).await??;
    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "0").await?;
    let no_reply = nothing_within_quiet(&mut note_to_self).await;
    fake.answer_held_sends();
    type_on_p2s_phone(&fake, &mut note_to_self, &p2, "0").await?;

    assert_eq!(
        (
            alert.text.as_deref(),
            no_reply,
            next_body(&mut note_to_self).await?.as_str()
        ),
        (Some(WREN_S_ALERT), true, OPEN_SALES)
    );
    Ok(())
}

#[tokio::test]
async fn an_announcement_failed_on_the_network_is_kept_and_the_self_custody_p1s_1_on_the_pay_screen_is_answered_after_it()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let wren_number: SignalNumber = WREN.parse()?;
    let folder = Folder::fresh();
    wren_on_the_pay_screen_of_46480(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let mut wren = SignalCli::connect_as(fake.url(), wren_number.clone()).await?;
    fake.fail_p2_sends_on_the_network(&wren_number);
    let mut note_to_self = note_to_self_after(&fake, &p2, "menu 4 3").await?;
    for text in ["Desk note", "2", "1"] {
        note_to_self.send(&p2, text).await?;
        next_body(&mut note_to_self).await?;
    }

    wren.send(&p2, "1").await?;
    fake.stop_failing_p2_sends();
    clock.advance(Duration::from_secs(60));

    let (announcement, reply) = (next_body(&mut wren).await?, next_body(&mut wren).await?);
    assert_eq!(
        (announcement.as_str(), reply.as_str()),
        ("Desk note", MARKED_I_VE_PAID_46480)
    );
    Ok(())
}

#[tokio::test]
async fn a_second_1_after_ada_accepts_an_offer_whose_pay_screen_failed_on_the_network_marks_no_i_ve_paid()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    ada_on_an_offer_of_10000(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    fake.fail_p2_sends_on_the_network(&ada_number);
    let _bot = start_on(&fake, &folder, FakeClock::new(Time(0)), NoSpot).await?;

    ada.send(&p2, "1").await?;
    ada.send(&p2, "1").await?;

    let no_reply = nothing_within_quiet(&mut ada).await;
    assert_eq!(
        (no_reply, open_sales_and_sends_to_p2(&folder, &fake, &p2)?),
        (true, (vec![SaleState::Open { marked_paid: false }], vec![]))
    );
    Ok(())
}

#[tokio::test]
async fn a_second_1_after_ada_accepts_an_offer_marks_i_ve_paid_only_once_signal_cli_answers_the_pay_screen()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    ada_on_an_offer_of_10000(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    fake.hold_answers_to_p2_sends_to(&ada_number);
    let _bot = start_on(&fake, &folder, FakeClock::new(Time(0)), NoSpot).await?;

    ada.send(&p2, "1").await?;
    let pay = next_body(&mut ada).await.ok();
    ada.send(&p2, "1").await?;
    let no_reply = nothing_within_quiet(&mut ada).await;
    let while_held = open_sales_and_sends_to_p2(&folder, &fake, &p2)?;
    fake.answer_held_sends();
    ada.send(&p2, "1").await?;
    let marked = next_body(&mut ada).await.ok();

    assert_eq!(
        (pay.as_deref(), no_reply, while_held, marked.as_deref()),
        (
            Some(PAY_10000),
            true,
            (vec![SaleState::Open { marked_paid: false }], vec![]),
            Some(MARKED_I_VE_PAID_10000)
        )
    );
    Ok(())
}

#[tokio::test]
async fn after_signal_cli_rejects_the_pay_screen_of_an_offer_ada_accepted_1_marks_no_i_ve_paid_until_trade_shows_it()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    ada_on_an_offer_of_10000(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    fake.leave_signal(&ada_number);
    let _bot = start_on(&fake, &folder, FakeClock::new(Time(0)), NoSpot).await?;

    ada.send(&p2, "1").await?;
    sleep(QUIET).await;
    ada.send(&p2, "1").await?;
    sleep(QUIET).await;
    fake.put_back_on_signal(&ada_number);
    ada.send(&p2, "1").await?;
    let no_reply = nothing_within_quiet(&mut ada).await;
    let before_trade = open_sales_and_sends_to_p2(&folder, &fake, &p2)?;
    ada.send(&p2, "trade").await?;
    let pay = next_body(&mut ada).await?;
    ada.send(&p2, "1").await?;

    assert_eq!(
        (
            no_reply,
            before_trade,
            pay.as_str(),
            next_body(&mut ada).await?.as_str()
        ),
        (
            true,
            (vec![SaleState::Open { marked_paid: false }], vec![]),
            PAY_10000,
            MARKED_I_VE_PAID_10000
        )
    );
    Ok(())
}

#[tokio::test]
async fn after_p2_cancels_a_sale_whose_pay_screens_failed_on_the_network_ada_is_told_that_first_and_no_pay_screen_goes()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let ada_number: SignalNumber = P1.parse()?;
    let folder = Folder::fresh();
    ada_on_an_offer_of_10000(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut ada = SignalCli::connect_as(fake.url(), ada_number.clone()).await?;
    fake.fail_p2_sends_on_the_network(&ada_number);
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let pay_screens = || {
        let sent = fake.sent();
        sent.iter().filter(|sent| sent.body == PAY_10000).count()
    };
    for text in ["1", "trade"] {
        ada.send(&p2, text).await?;
    }
    let mut note_to_self = note_to_self_after(&fake, &p2, "menu 1 1 2").await?;
    let before_the_cancel = pay_screens();

    note_to_self.send(&p2, "1").await?;
    next_body(&mut note_to_self).await?;
    fake.stop_failing_p2_sends();
    clock.advance(Duration::from_secs(60));

    let first = next_body(&mut ada).await?;
    let nothing_after = nothing_within_quiet(&mut ada).await;
    assert_eq!(
        (
            before_the_cancel,
            first.as_str(),
            nothing_after,
            pay_screens()
        ),
        (1, I_CANCELLED_10000, true, 1)
    );
    Ok(())
}

/// P2 announces `Desk note` with file `name` of type `content_type`, whose `bytes` signal-cli holds
/// under `id`. The fake's sends to anyone but P2.
async fn announce_desk_note_with(
    id: &str,
    name: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<Vec<Sent>, Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    ada_bea_and_cid_with_bea_deactivated(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    fake.hold_attachment(id, bytes);
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let mut cid = SignalCli::connect_as(fake.url(), "+910000000003".parse()?).await?;
    let mut note_to_self = note_to_self_at_announce_s_file_prompt(&fake, &p2).await?;
    fake.send_file_in_note_to_self_from_p2s_phone(id, Some(name), content_type);
    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, "1").await?;
    next_body(&mut note_to_self).await?;
    clock.advance(Duration::from_secs(15));
    timeout(SCREEN_WAIT, cid.receive()).await??;
    let sent = fake.sent().into_iter();
    Ok(sent.filter(|sent| sent.to != p2).collect())
}

fn desk_note_to_910000000001_then_910000000003(name: &str, bytes: &[u8]) -> Vec<Sent> {
    let file = Attachment {
        name: name.to_owned(),
        bytes: bytes.to_vec(),
    };
    let to = |number: &str| Sent {
        from: P2.parse().unwrap(),
        to: number.parse().unwrap(),
        body: "Desk note".to_owned(),
        files: vec![file.clone()],
    };
    vec![to("+910000000001"), to("+910000000003")]
}

#[tokio::test]
async fn an_announcement_with_note_png_reaches_910000000001_then_910000000003_with_that_file_s_name_and_bytes_and_910000000002_gets_none()
-> Result<(), Box<dyn Error>> {
    let announced =
        announce_desk_note_with("5c1e0b7a.png", "note.png", "image/png", NOTE_PNG).await?;
    assert_eq!(
        announced,
        desk_note_to_910000000001_then_910000000003("note.png", NOTE_PNG)
    );
    Ok(())
}

#[tokio::test]
async fn an_announcement_s_file_named_rates_comma_december_pdf_reaches_910000000001_then_910000000003_with_that_name_and_its_bytes()
-> Result<(), Box<dyn Error>> {
    let name = "Rates, December.pdf";
    let announced =
        announce_desk_note_with("7d2f4c1e.pdf", name, "application/pdf", RATES_PDF).await?;
    assert_eq!(
        announced,
        desk_note_to_910000000001_then_910000000003(name, RATES_PDF)
    );
    Ok(())
}

#[tokio::test]
async fn an_announcement_s_file_named_rates_100_percent_pdf_reaches_910000000001_then_910000000003_with_that_name_and_its_bytes()
-> Result<(), Box<dyn Error>> {
    let name = "Rates 100%.pdf";
    let announced =
        announce_desk_note_with("7d2f4c1e.pdf", name, "application/pdf", RATES_PDF).await?;
    assert_eq!(
        announced,
        desk_note_to_910000000001_then_910000000003(name, RATES_PDF)
    );
    Ok(())
}

#[tokio::test]
async fn an_announcement_s_file_named_rates_plus_fees_pdf_reaches_910000000001_then_910000000003_with_that_name_and_its_bytes()
-> Result<(), Box<dyn Error>> {
    let name = "Rates+Fees.pdf";
    let announced =
        announce_desk_note_with("7d2f4c1e.pdf", name, "application/pdf", RATES_PDF).await?;
    assert_eq!(
        announced,
        desk_note_to_910000000001_then_910000000003(name, RATES_PDF)
    );
    Ok(())
}

#[tokio::test]
async fn with_disappearing_messages_on_in_p2s_chats_with_910000000001_and_910000000003_an_announcement_with_note_png_gets_p2_only_the_reply_and_the_result()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    ada_bea_and_cid_with_bea_deactivated(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    fake.hold_attachment("5c1e0b7a.png", NOTE_PNG);
    for number in ["+910000000001", "+910000000003"] {
        fake.set_message_timer(&number.parse()?, 604_800);
    }
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let mut note_to_self = note_to_self_at_announce_s_file_prompt(&fake, &p2).await?;
    fake.send_file_in_note_to_self_from_p2s_phone("5c1e0b7a.png", Some("note.png"), "image/png");
    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    next_body(&mut note_to_self).await?;
    note_to_self.send(&p2, "1").await?;

    let reply = next_body(&mut note_to_self).await?;

    clock.advance(Duration::from_secs(15));
    let result = timeout(SCREEN_WAIT, next_body(&mut note_to_self)).await??;
    let no_other_message = nothing_within_quiet(&mut note_to_self).await;
    assert_eq!(
        (reply.as_str(), result.as_str(), no_other_message),
        (
            SENDING_TO_2_FRIENDS,
            "Announcement sent to 2 friends.",
            true
        )
    );
    Ok(())
}

#[tokio::test]
async fn announce_s_file_prompt_repeats_on_a_file_signal_cli_holds_no_bytes_for()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    ada_bea_and_cid_with_bea_deactivated(&folder, &p2)?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut note_to_self = note_to_self_at_announce_s_file_prompt(&fake, &p2).await?;

    fake.send_file_in_note_to_self_from_p2s_phone("5c1e0b7a.png", Some("note.png"), "image/png");

    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    assert_eq!(next_body(&mut note_to_self).await?, FILE_PROMPT_AGAIN);
    Ok(())
}

#[tokio::test]
async fn an_announcement_whose_file_signal_cli_no_longer_holds_bytes_for_fails_for_each_friend_and_p2s_menu_and_910000000001_s_trade_still_get_their_menus()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    ada_bea_and_cid_with_bea_deactivated(&folder, &p2)?;
    finish_onboarding(&mut desk(&folder)?, &P1.parse()?, CustodyMode::Custody);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let clock = FakeClock::new(Time(0));
    let _bot = start_on(&fake, &folder, clock.clone(), NoSpot).await?;
    let mut note_to_self = note_to_self_at_announce_s_file_prompt(&fake, &p2).await?;
    fake.hold_attachment("5c1e0b7a.png", NOTE_PNG);
    fake.send_file_in_note_to_self_from_p2s_phone("5c1e0b7a.png", Some("note.png"), "image/png");
    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    next_body(&mut note_to_self).await?;
    fake.remove_attachment("5c1e0b7a.png");
    note_to_self.send(&p2, "1").await?;
    let reply = next_body(&mut note_to_self).await?;
    clock.advance(Duration::from_secs(15));
    let result = timeout(SCREEN_WAIT, next_body(&mut note_to_self)).await??;

    note_to_self.send(&p2, "menu").await?;

    let menu = next_body(&mut note_to_self).await?;
    let announced = fake.sent().into_iter().filter(|sent| sent.to != p2).count();
    let mut ada = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    ada.send(&p2, "trade").await?;
    let p1_menu = next_body(&mut ada).await?;
    assert_eq!(
        ([reply, result], announced, menu.as_str(), p1_menu.as_str()),
        (
            [
                SENDING_TO_2_FRIENDS.to_owned(),
                "Announcement sent to 0 friends.\n2 failed:\nNorth\nWest".to_owned()
            ],
            0,
            P2_MAIN_MENU.replace("Friends (0)", "Friends (2)").as_str(),
            P1_MENU
        )
    );
    Ok(())
}
