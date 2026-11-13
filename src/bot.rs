//! The bot. It runs as P2's own Signal account and answers each message through the menus.

use std::convert::Infallible;

use crate::adapters::signal_cli::{Error, SignalCli};
use crate::application::menu::{Menu, dispatch};

/// Answer each message signal-cli delivers, one at a time, until the connection fails.
///
/// # Errors
///
/// Returns the error that ended the connection. A send signal-cli rejects does not end it.
pub async fn serve(mut signal: SignalCli) -> Result<Infallible, Error> {
    let mut menu = Menu::new();
    loop {
        let message = signal.receive().await?;
        let Some(reply) = dispatch(&mut menu, message.sender.as_str(), &message.body) else {
            continue;
        };
        match signal.send(&message.sender, reply).await {
            Ok(()) | Err(Error::Rejected { .. }) => {}
            Err(err @ Error::Io(_)) => return Err(err),
        }
    }
}
