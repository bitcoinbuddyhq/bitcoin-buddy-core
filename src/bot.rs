//! The bot. It runs as P2's own Signal account and answers each message through the menus.

use std::convert::Infallible;

use crate::adapters::signal_cli::{Error, SignalCli};
use crate::application::Bb;

/// Answer each message signal-cli delivers, one at a time, until the connection fails.
///
/// # Errors
///
/// Returns the error that ended the connection. A send signal-cli rejects does not end it.
pub async fn serve(mut signal: SignalCli) -> Result<Infallible, Error> {
    let mut bb = Bb::new();
    loop {
        let message = signal.receive().await?;
        let outbox = bb.receive(message.sender.as_str(), &message.body);
        let Some(reply) = outbox.reply() else {
            continue;
        };
        match signal.send(&message.sender, reply).await {
            Ok(()) | Err(Error::Rejected { .. }) => {}
            Err(err @ Error::Io(_)) => return Err(err),
        }
    }
}
