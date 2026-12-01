//! A fake signal-cli, a terminal on it, a fake clock, and a fixed-spot price oracle.
//!
//! Development runs and end-to-end tests run the bot against the fake signal-cli. A terminal is
//! one person's Signal on it. A test moves the fake clock and sets the spot.

mod fake_clock;
mod fake_signal_cli;
mod fixed_spot;
pub mod terminal;

pub use fake_clock::FakeClock;
pub use fake_signal_cli::{FakeSignalCli, Sent};
pub use fixed_spot::FixedSpot;
