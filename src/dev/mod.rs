//! A fake signal-cli, a terminal that is one person's Signal on it, and a fake clock.
//! Development runs and end-to-end tests run the bot against the fake signal-cli, and a test
//! moves the fake clock.

mod fake_clock;
mod fake_signal_cli;
pub mod terminal;

pub use fake_clock::FakeClock;
pub use fake_signal_cli::{FakeSignalCli, Sent};
