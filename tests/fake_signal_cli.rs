use std::error::Error;
use std::time::Duration;

use bitcoin_buddy::adapters::signal_cli::SignalCli;
use bitcoin_buddy::bot;
use bitcoin_buddy::dev::{FakeSignalCli, Sent, terminal};
use bitcoin_buddy::domain::SignalNumber;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader, duplex};
use tokio::time::timeout;

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const P1_WHO_LEAVES_SIGNAL: &str = "+910000000002";
const SCREEN_WAIT: Duration = Duration::from_secs(4);

const P1_MENU_THEN_BLANK_LINE: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat

";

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

async fn next_body(signal: &mut SignalCli) -> Result<String, Box<dyn Error>> {
    Ok(timeout(SCREEN_WAIT, signal.receive()).await??.body)
}

#[tokio::test]
async fn trade_from_a_p1_terminal_shows_the_p1_menu() -> Result<(), Box<dyn Error>> {
    let p2: SignalNumber = P2.parse()?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = tokio::spawn(bot::serve(SignalCli::connect(fake.url()).await?));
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
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = tokio::spawn(bot::serve(SignalCli::connect(fake.url()).await?));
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
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = tokio::spawn(bot::serve(SignalCli::connect(fake.url()).await?));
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
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let _bot = tokio::spawn(bot::serve(SignalCli::connect(fake.url()).await?));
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
