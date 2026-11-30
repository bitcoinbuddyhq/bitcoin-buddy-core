//! The bot. It runs as P2's own Signal account and answers each message through the menus.

use std::convert::Infallible;
use std::fmt;
use std::future::pending;

use tokio::select;

use crate::adapters::signal_cli::{self, Event, SignalCli};
use crate::adapters::sqlite;
use crate::application::{Due, Bb};
use crate::ports::Clock;

/// Give BB each message signal-cli delivers, and send what the clock driver finds due.
///
/// One send waits for signal-cli's answer at a time, and the bot reads on meanwhile. It runs
/// until the connection or a write fails.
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
/// Panics when signal-cli answers a send the bot did not post.
pub async fn serve(
    mut signal: SignalCli,
    mut bb: Bb,
    clock: impl Clock,
) -> Result<Infallible, Error> {
    bb.answer_read()?;
    let mut in_flight = None;
    loop {
        let mut wake = None;
        if in_flight.is_none() {
            match bb.due(clock.now())? {
                Due::Send(send) => {
                    signal.post(send.to(), send.body()).await?;
                    in_flight = Some(send);
                }
                Due::At(time) => wake = Some(time),
                Due::Nothing => {}
            }
        }
        select! {
            event = signal.next() => match event? {
                Event::Message(message) => bb.receive(&message)?,
                Event::Answered(answer) => {
                    let send = in_flight.take().expect("the bot posted the send signal-cli answered");
                    bb.answered(send, &answer, clock.now())?;
                }
            },
            () = async {
                match wake {
                    Some(time) => clock.at(time).await,
                    None => pending().await,
                }
            } => {}
        }
    }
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
