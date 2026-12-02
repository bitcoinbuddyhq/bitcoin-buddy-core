//! Inventory, custody, and pricing. No I/O.
//!
//! `no_std` and no dependencies leave no I/O to call. `extern crate std` or a
//! dependency would bring it back.

#![no_std]

extern crate alloc;

pub mod lot;
mod message;
pub mod money;
mod p1;
pub mod pricing;
mod sender;
mod signal_number;

pub use message::{Attachment, File, Message};
pub use p1::{
    BasePremium, DefaultTradeAmount, Introduction, NewIntroduction, NewP1, NotABasePremium,
    NotADefaultTradeAmount, NotAReferralShare, NotAnOnboardingStep, OnboardingStep, P1, P1Id,
    P1Setting, ReferralShare,
};
pub use sender::Sender;
pub use signal_number::{SignalNumber, SignalNumberError};
