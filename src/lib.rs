//! BB. Signal-native, friend-mediated bitcoin desk.

pub mod adapters;
pub mod application;
pub mod bot;
pub mod dev;
pub mod domain;
pub mod ports;

/// App version. The only written copy is `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
