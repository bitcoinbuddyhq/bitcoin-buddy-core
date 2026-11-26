//! The bot. It runs as P2's own Signal account and answers each message through the menus.

use std::convert::Infallible;
use std::fmt;

use crate::adapters::signal_cli::{self, SignalCli};
use crate::adapters::sqlite;
use crate::application::Bb;

/// Answer each message signal-cli delivers, one at a time, until the connection or a write fails.
/// The reply signal-cli had not answered when BB stopped is sent again first.
///
/// # Errors
///
/// Returns the error that ended the connection or failed the write. A send signal-cli rejects
/// does not end it.
pub async fn serve(mut signal: SignalCli, mut bb: Bb) -> Result<Infallible, Error> {
    let mut unanswered = bb.unanswered_reply()?;
    loop {
        if let Some(reply) = unanswered {
            match signal.send(reply.to(), reply.body()).await {
                Ok(()) | Err(signal_cli::Error::Rejected { .. }) => bb.answered(reply)?,
                Err(err @ signal_cli::Error::Io(_)) => return Err(err.into()),
            }
        }
        let message = signal.receive().await?;
        unanswered = bb.receive(&message.sender, &message.body)?;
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
