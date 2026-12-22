//! A fake signal-cli, a terminal on it, a fake clock, a fixed-spot price oracle, and a fixture
//! Electrum daemon.
//!
//! Development runs and end-to-end tests run the bot against the fake signal-cli. A terminal is
//! one person's Signal on it. A test moves the fake clock, sets the spot, and sets the fixture
//! daemon's answers.

mod fake_clock;
mod fake_signal_cli;
mod fixed_spot;
mod fixture_daemon;
pub mod terminal;

pub use fake_clock::FakeClock;
pub use fake_signal_cli::{FakeSignalCli, Sent};
pub use fixed_spot::FixedSpot;
pub use fixture_daemon::{AddAnswer, BroadcastAnswer, FixtureDaemon, SignAnswer, Told};
