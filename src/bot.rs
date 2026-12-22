//! The bot. It runs as P2's own Signal account and answers each message through the menus.

use std::convert::Infallible;
use std::fmt;
use std::future::pending;
use std::time::Duration;

use tokio::select;
use tokio::time::sleep;

use crate::adapters::signal_cli::{self, Answer, Event, SignalCli};
use crate::adapters::sqlite;
use crate::application::{Bb, Due, Outbound};
use crate::domain::Sender;
use crate::domain::lot::Time;
use crate::ports::{Clock, ElectrumRpc, PriceOracle};

const SALE_EXPIRY_WAIT_MILLIS: i64 = 60_000;

/// Give BB each message signal-cli delivers, run the offer-expiry, sale-expiry, payout, and backup
/// clock commands, and send what the clock driver finds due.
///
/// No sale expires until one minute after the start, or while a message waits for the bot, so an
/// I've paid that waited at Signal or on the connection is recorded first. After that minute no send
/// goes while one waits either, so a kept pay screen does not go right before its sale expires.
///
/// With the Electrum plugin on, the broadcast-again command runs at start and every hour.
///
/// One send waits for signal-cli's answer at a time, and the bot reads on meanwhile. It runs
/// until the connection or a write fails.
///
/// BB gets only the files of P2's message that signal-cli holds. What the bot reads while it asks
/// for them, it handles after that message.
///
/// At start BB answers the messages it had read and not answered, then the due sends go, then
/// new messages.
///
/// Aborting its task stops everything it started.
///
/// # Errors
///
/// Returns the error that ended the connection or failed a write. A send signal-cli rejects
/// does not end it.
///
/// # Panics
///
/// Panics when signal-cli answers a send or a timer read the bot did not post.
pub async fn serve(
    mut signal: SignalCli,
    mut bb: Bb<impl ElectrumRpc>,
    clock: impl Clock,
    oracle: impl PriceOracle,
) -> Result<Infallible, Error> {
    let sale_expiry_from = Time(clock.now().0 + SALE_EXPIRY_WAIT_MILLIS);
    bb.answer_read(clock.now(), &clock, &oracle)?;
    let mut in_flight = None;
    let mut broadcast_again = Some(clock.now());
    let mut nothing_waits = false;
    loop {
        let now = clock.now();
        let poll_first = !nothing_waits && sale_expiry_from <= now;
        let sale_expiry_from = (!poll_first).then_some(sale_expiry_from);
        let mut wake = clock_step(&mut bb, now, sale_expiry_from, &mut broadcast_again)?;
        if !poll_first && in_flight.is_none() {
            match bb.due(now)? {
                Due::Send(send) => {
                    signal.post(send.to(), send.body(), send.file()).await?;
                    in_flight = Some(InFlight::Send(Box::new(send)));
                }
                Due::At(time) => wake = Some(wake.map_or(time, |due| due.min(time))),
                Due::Nothing => {}
            }
        }
        nothing_waits = false;
        select! {
            biased;
            event = signal.next() => match event? {
                Event::Message(mut message) => {
                    if matches!(message.sender, Sender::P2(_)) {
                        message.files = signal.held_files(message.files).await?;
                    }
                    bb.read(&message)?;
                    let now = clock.now();
                    clock_step(&mut bb, now, None, &mut broadcast_again)?;
                    bb.answer_read(now, &clock, &oracle)?;
                }
                Event::SendReady => signal.post_ready_send().await?,
                Event::Answered(answer) => {
                    let Some(InFlight::Send(send)) = in_flight.take() else {
                        panic!("the bot posted the send signal-cli answered");
                    };
                    let chat = match answer {
                        Answer::Accepted => send.message_timer_to_read().cloned(),
                        Answer::Rejected { .. } => None,
                    };
                    bb.answered(*send, &answer, clock.now())?;
                    if let Some(chat) = chat {
                        signal.post_message_timer(&chat).await?;
                        in_flight = Some(InFlight::MessageTimer);
                    }
                }
                Event::MessageTimer(timer) => {
                    let Some(InFlight::MessageTimer) = in_flight.take() else {
                        panic!("the bot posted the timer read signal-cli answered");
                    };
                    if let Some(timer) = timer {
                        bb.backup_holder_chat_timer(timer)?;
                    }
                }
            },
            () = async {
                match wake {
                    // tokio reads the connections before it ends a sleep.
                    _ if poll_first => sleep(Duration::ZERO).await,
                    Some(time) => clock.at(time).await,
                    None => pending().await,
                }
            } => nothing_waits = true,
        }
    }
}

/// Run each clock command but the outbound queue's, in the order `docs/spec/clock.md` gives, and
/// return their next wake time. Sale expiry runs only from `sale_expiry_from`, and with None not at
/// all.
fn clock_step(
    bb: &mut Bb<impl ElectrumRpc>,
    now: Time,
    sale_expiry_from: Option<Time>,
    broadcast_again: &mut Option<Time>,
) -> Result<Option<Time>, sqlite::Error> {
    let offer_expiry = bb.offer_expiry_due(now)?;
    let sale_expiry = match sale_expiry_from {
        Some(from) if from <= now => bb.sale_expiry_due(now)?,
        wait => wait,
    };
    if broadcast_again.is_some_and(|due| due <= now) {
        *broadcast_again = bb.broadcast_again(now)?;
    }
    let payouts = bb.payouts_due(now)?;
    let backup = bb.backup_due(now)?;
    let wakes = [offer_expiry, sale_expiry, *broadcast_again, payouts, backup];
    Ok(wakes.into_iter().flatten().min())
}

/// What waits for signal-cli's answer.
enum InFlight {
    Send(Box<Outbound>),
    MessageTimer,
}

/// Why the bot stopped.
#[derive(Debug)]
pub enum Error {
    Signal(signal_cli::Error),
    Database(sqlite::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signal(err) => err.fmt(f),
            Self::Database(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Signal(err) => err.source(),
            Self::Database(err) => err.source(),
        }
    }
}

impl From<signal_cli::Error> for Error {
    fn from(err: signal_cli::Error) -> Self {
        Self::Signal(err)
    }
}

impl From<sqlite::Error> for Error {
    fn from(err: sqlite::Error) -> Self {
        Self::Database(err)
    }
}
