//! A fake signal-cli, and a terminal that is one person's Signal on it. Development runs
//! and end-to-end tests run the bot against the fake.

mod fake_signal_cli;
pub mod terminal;

pub use fake_signal_cli::{FakeSignalCli, Sent};
