mod support;

use std::error::Error;
use std::io;
use std::process::Stdio;
use std::time::{Duration, Instant};

use bitcoin_buddy::adapters::signal_cli::{Error as SignalCliError, LoopbackUrl, SignalCli};
use bitcoin_buddy::dev::{FakeSignalCli, Sent};
use bitcoin_buddy::domain::SignalNumber;
use support::Folder;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

const P2: &str = "+910000000000";
const P1: &str = "+910000000001";
const P1_WHO_LEFT_SIGNAL: &str = "+910000000002";
const PORT_WAIT: Duration = Duration::from_secs(10);
const PORT_RETRY: Duration = Duration::from_millis(20);
const CONNECT_WAIT: Duration = Duration::from_secs(4);
const HOLD_WAIT: Duration = Duration::from_millis(500);

fn command(home: &Folder, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bitcoin-buddy"));
    command
        .args(args)
        .env("HOME", home.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .kill_on_drop(true);
    command
}

fn bitcoin_buddy(home: &Folder, args: &[&str]) -> io::Result<Child> {
    command(home, args).spawn()
}

async fn connections_within_wait(fake: &FakeSignalCli, count: usize) -> usize {
    let deadline = Instant::now() + CONNECT_WAIT;
    while fake.connections() < count && Instant::now() < deadline {
        sleep(PORT_RETRY).await;
    }
    fake.connections()
}

/// Ports 7583 and 7584 are shared with other test runs, and with a test here whose fake
/// is still closing.
async fn bind_pinned(url: &str) -> Result<FakeSignalCli, Box<dyn Error>> {
    let url: LoopbackUrl = url.parse()?;
    let deadline = Instant::now() + PORT_WAIT;
    loop {
        match FakeSignalCli::bind(url, P2.parse()?).await {
            Err(err) if err.kind() == io::ErrorKind::AddrInUse && Instant::now() < deadline => {
                sleep(PORT_RETRY).await;
            }
            bound => return Ok(bound?),
        }
    }
}

#[tokio::test]
async fn with_no_override_the_bot_connects_to_the_fake_at_7583() -> Result<(), Box<dyn Error>> {
    let home = Folder::fresh();
    let fake = bind_pinned("tcp://127.0.0.1:7583").await?;

    let _bot = bitcoin_buddy(&home, &[])?;

    assert_eq!(connections_within_wait(&fake, 1).await, 1);
    Ok(())
}

#[tokio::test]
async fn an_override_to_7584_connects_there_and_not_to_7583() -> Result<(), Box<dyn Error>> {
    let home = Folder::fresh();
    let at_7583 = bind_pinned("tcp://127.0.0.1:7583").await?;
    let at_7584 = bind_pinned("tcp://127.0.0.1:7584").await?;

    let _bot = bitcoin_buddy(&home, &["--signal-cli", "tcp://127.0.0.1:7584"])?;

    assert_eq!(
        (
            connections_within_wait(&at_7584, 1).await,
            at_7583.connections()
        ),
        (1, 0)
    );
    Ok(())
}

#[tokio::test]
async fn a_second_bot_on_the_same_data_directory_exits_already_running()
-> Result<(), Box<dyn Error>> {
    let home = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, P2.parse()?).await?;
    let url = fake.url().to_string();
    let _first = bitcoin_buddy(&home, &["--signal-cli", &url])?;
    connections_within_wait(&fake, 1).await;

    let second = timeout(
        CONNECT_WAIT,
        command(&home, &["--signal-cli", &url])
            .stderr(Stdio::piped())
            .output(),
    )
    .await
    .ok()
    .transpose()?
    .map(|out| (out.status.code(), String::from_utf8(out.stderr)));

    assert_eq!(
        (second, fake.connections()),
        (
            Some((
                Some(1),
                Ok("BB is already running for this data directory.\n".to_owned())
            )),
            1
        )
    );
    Ok(())
}

#[tokio::test]
async fn once_the_first_bot_is_killed_another_starts_on_its_data_directory()
-> Result<(), Box<dyn Error>> {
    let home = Folder::fresh();
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, P2.parse()?).await?;
    let url = fake.url().to_string();
    let mut first = bitcoin_buddy(&home, &["--signal-cli", &url])?;
    connections_within_wait(&fake, 1).await;
    first.kill().await?;

    let _third = bitcoin_buddy(&home, &["--signal-cli", &url])?;

    assert_eq!(connections_within_wait(&fake, 2).await, 2);
    Ok(())
}

#[tokio::test]
async fn the_fake_reads_one_before_two() -> Result<(), Box<dyn Error>> {
    let (p2, p1): (SignalNumber, SignalNumber) = (P2.parse()?, P1.parse()?);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut bot = SignalCli::connect(fake.url()).await?;

    bot.send(&p1, "one").await?;
    bot.send(&p1, "two").await?;

    assert_eq!(
        fake.sent(),
        [
            Sent {
                from: p2.clone(),
                to: p1.clone(),
                body: "one".to_owned(),
                files: vec![],
            },
            Sent {
                from: p2,
                to: p1,
                body: "two".to_owned(),
                files: vec![],
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn a_send_to_a_number_that_left_signal_is_rejected() -> Result<(), Box<dyn Error>> {
    let (p2, left): (SignalNumber, SignalNumber) = (P2.parse()?, P1_WHO_LEFT_SIGNAL.parse()?);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2).await?;
    let mut bot = SignalCli::connect(fake.url()).await?;
    fake.leave_signal(&left);

    let rejection = match bot.send(&left, "one").await {
        Err(SignalCliError::Rejected { code, message }) => Some((code, message)),
        Ok(()) | Err(SignalCliError::Io(_)) => None,
    };

    assert_eq!(
        (rejection, fake.sent()),
        (Some((-1, "Failed to send message".to_owned())), vec![])
    );
    Ok(())
}

#[tokio::test]
async fn a_held_answer_keeps_p2s_send_waiting() -> Result<(), Box<dyn Error>> {
    let (p2, p1): (SignalNumber, SignalNumber) = (P2.parse()?, P1.parse()?);
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut bot = SignalCli::connect(fake.url()).await?;
    fake.hold_answers_to_p2_sends();
    let mut send = Box::pin(bot.send(&p1, "one"));

    let early = timeout(HOLD_WAIT, &mut send).await;
    fake.answer_held_sends();
    let waited = early.is_err();
    let returned = match early {
        Ok(answer) => answer.is_ok(),
        Err(_) => timeout(CONNECT_WAIT, send)
            .await
            .is_ok_and(|answer| answer.is_ok()),
    };

    assert_eq!(
        (waited, returned, fake.sent()),
        (
            true,
            true,
            vec![Sent {
                from: p2,
                to: P1.parse()?,
                body: "one".to_owned(),
                files: vec![],
            }]
        )
    );
    Ok(())
}

#[tokio::test]
async fn holding_its_answers_to_p2s_sends_to_one_number_the_fake_delivers_that_send_and_answers_a_send_to_another()
-> Result<(), Box<dyn Error>> {
    let (p2, p1): (SignalNumber, SignalNumber) = (P2.parse()?, P1.parse()?);
    let another: SignalNumber = "+910000000003".parse()?;
    let fake = FakeSignalCli::bind("tcp://127.0.0.1:0".parse()?, p2.clone()).await?;
    let mut bot = SignalCli::connect(fake.url()).await?;
    let mut phone = SignalCli::connect_as(fake.url(), p1.clone()).await?;
    fake.hold_answers_to_p2_sends_to(&p1);

    let answered = timeout(CONNECT_WAIT, bot.send(&another, "one"))
        .await
        .is_ok();
    let held = timeout(HOLD_WAIT, bot.send(&p1, "two")).await.is_err();

    let delivered = timeout(CONNECT_WAIT, phone.receive()).await??.text;
    let sent: Vec<_> = fake.sent().into_iter().map(|sent| sent.to).collect();
    assert_eq!(
        (answered, held, delivered.as_deref(), sent),
        (true, true, Some("two"), vec![another, p1])
    );
    Ok(())
}
