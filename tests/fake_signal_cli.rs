mod support;

use std::convert::Infallible;
use std::error::Error;
use std::time::Duration;

use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::application::Bb;
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeSignalCli, Sent, terminal};
use bitcoin_buddy::domain::{File, Message, Sender, SignalNumber};
use support::Folder;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, duplex};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const P1_WHO_LEAVES_SIGNAL: &str = "+910000000002";
const SCREEN_WAIT: Duration = Duration::from_secs(4);
const QUIET: Duration = Duration::from_secs(2);

const P1_MENU_THEN_BLANK_LINE: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat

";

const P2_MAIN_MENU_THEN_BLANK_LINE: &str = "\
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
5. Reports
6. Desk

";

const TO_BE_IMPLEMENTED_ON_P2_MAIN: &str = "\
To be implemented.
1. Open sales (0)
2. Payouts (0)
3. Inventory
4. Friends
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
1. Sell
2. Refer a friend
0. Go back";

const TO_BE_IMPLEMENTED_ON_MORE: &str = "\
To be implemented.
1. Sell
2. Refer a friend
0. Go back";

const COMMENT_MENU: &str = "\
6/7 Add a comment? You can skip it.
1. Enter
2. Skip
0. Go back";

const TO_THE_SCREENSHOT_PROMPT: &str = "menu 3 1 1066666 7500000 8000000 p2-lot@fixture 1";

type Bot = JoinHandle<Result<Infallible, bot::Error>>;

async fn start(fake: &FakeSignalCli, folder: &Folder) -> Result<Bot, Box<dyn Error>> {
    let bb = Bb::open(&folder.path().join("bitcoin-buddy.db"))?;
    let signal = SignalCli::connect(fake.url()).await?;
    Ok(tokio::spawn(bot::serve(signal, bb)))
}

async fn stop(bot: Bot) {
    bot.abort();
    let _ = bot.await;
}

async fn next_body(signal: &mut SignalCli) -> Result<String, Box<dyn Error>> {
    let message = timeout(SCREEN_WAIT, signal.receive()).await??;
    Ok(message.text.unwrap_or_default())
}

async fn note_to_self_at_the_screenshot_prompt(
    fake: &FakeSignalCli,
    p2: &SignalNumber,
) -> Result<SignalCli, Box<dyn Error>> {
    let mut note_to_self = SignalCli::connect_as(fake.url(), p2.clone()).await?;
    for text in TO_THE_SCREENSHOT_PROMPT.split(' ') {
        note_to_self.send(p2, text).await?;
        next_body(&mut note_to_self).await?;
    }
    Ok(note_to_self)
}

#[tokio::test]
async fn trade_from_a_p1_terminal_shows_the_p1_menu() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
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
async fn messages_that_reach_p2_while_a_send_waits_are_answered_in_order()
-> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    fake.hold_answers_to_p2_sends();
    p1.send(&p2, "trade").await?;
    next_body(&mut p1).await?;

    p1.send(&p2, "5").await?;
    p1.send(&p2, "1").await?;
    fake.answer_held_sends();

    let replies = [next_body(&mut p1).await?, next_body(&mut p1).await?];
    assert_eq!(replies, [MORE_MENU, TO_BE_IMPLEMENTED_ON_MORE]);
    Ok(())
}

#[tokio::test]
async fn a_rejected_send_does_not_stop_the_bot() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let folder = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = start(&fake, &folder).await?;
    let mut p1 = SignalCli::connect_as(fake.url(), P1.parse()?).await?;
    let leaver: SignalNumber = P1_WHO_LEAVES_SIGNAL.parse()?;
    let mut p1_who_leaves = SignalCli::connect_as(fake.url(), leaver.clone()).await?;
    fake.hold_answers_to_p2_sends();
    p1.send(&p2, "trade").await?;
    next_body(&mut p1).await?;
    p1_who_leaves.send(&p2, "trade").await?;
    fake.leave_signal(&leaver);

    p1.send(&p2, "5").await?;
    fake.answer_held_sends();

    let reply = next_body(&mut p1).await?;
    assert_eq!(
        (fake.sent_off_signal(), reply.as_str()),
        (
            vec![Sent {
                from: p2,
                to: leaver,
                body: P1_MENU.to_owned(),
            }],
            MORE_MENU
        )
    );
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
    fake.send_file_in_note_to_self_from_p2s_phone("9bd8f2c1.png", None, "image/png");
    timeout(SCREEN_WAIT, note_to_self.receive()).await??;
    next_body(&mut note_to_self).await?;

    note_to_self.send(&p2, "2").await?;

    let confirm = next_body(&mut note_to_self).await?;
    let screenshot = confirm.lines().find(|line| line.starts_with("Screenshot"));
    assert_eq!(screenshot, Some("Screenshot: 9bd8f2c1.png"));
    Ok(())
}
