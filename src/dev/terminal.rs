//! A terminal as one person's Signal.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::timeout;

use crate::adapters::signal_cli::{Error, SignalCli};
use crate::domain::{Message, SignalNumber};

const QUIET: Duration = Duration::from_secs(2);

/// Send each non-empty line of `input` to `to`, and write each message received to
/// `output`, then a blank line. Once `input` ends, keep writing messages until 2 seconds
/// pass with none.
///
/// # Errors
///
/// Returns the error that failed the connection to signal-cli, a send signal-cli
/// rejected, or a failed read of `input` or write to `output`.
pub async fn run(
    mut signal: SignalCli,
    to: SignalNumber,
    input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> Result<(), Error> {
    let mut lines = input.lines();
    loop {
        tokio::select! {
            line = lines.next_line() => match line? {
                None => break,
                Some(line) if line.is_empty() => {}
                Some(line) => signal.send(&to, &line).await?,
            },
            message = signal.receive() => write_message(&mut output, &message?).await?,
        }
    }
    while let Ok(message) = timeout(QUIET, signal.receive()).await {
        write_message(&mut output, &message?).await?;
    }
    Ok(())
}

async fn write_message(
    output: &mut (impl AsyncWrite + Unpin),
    message: &Message,
) -> io::Result<()> {
    let text = message.text.as_deref().unwrap_or_default();
    output.write_all(format!("{text}\n\n").as_bytes()).await?;
    output.flush().await
}
