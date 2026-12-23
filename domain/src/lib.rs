//! Inventory, custody, and pricing. No I/O.

#![no_std]

extern crate alloc;

mod address;
pub mod currency;
pub mod fiat_account;
pub mod lot;
mod message;
pub mod minimum_buy;
pub mod money;
mod p1;
pub mod pricing;
pub mod sale;
mod sender;
mod signal_number;
pub mod status;
mod transaction;

pub use address::{MainnetAddress, NotAMainnetAddress};
pub use message::{Attachment, File, Message, SendFile};
pub use p1::{
    BasePremium, BasePremiumRange, DefaultTradeAmount, Introduction, NewIntroduction, NewP1,
    NotABasePremium, NotABasePremiumRange, NotADefaultTradeAmount, NotAReferralShare,
    NotAnOnboardingStep, OnboardingStep, P1, P1Id, P1Setting, ReferralShare,
};
pub use sender::Sender;
pub use signal_number::{SignalNumber, SignalNumberError};
pub use transaction::{NotATransaction, Transaction};
