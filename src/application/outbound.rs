use std::collections::HashSet;

use crate::adapters::sqlite::Queued;
use crate::domain::SignalNumber;
use crate::domain::lot::Time;

/// A send the queue releases. It leaves the queue in [`Bb::answered`](super::Bb::answered).
#[derive(Debug)]
pub struct Outbound(pub(super) Queued);

/// What the clock driver finds when it reads the records at a time.
#[derive(Debug)]
pub enum Due {
    /// The next send, to go now.
    Send(Outbound),
    /// Nothing is due, and the next thing falls due at this time.
    At(Time),
    Nothing,
}

impl Outbound {
    #[must_use]
    pub const fn to(&self) -> &SignalNumber {
        &self.0.to
    }

    #[must_use]
    pub fn body(&self) -> &str {
        &self.0.body
    }
}

pub(super) fn release(queue: Vec<Queued>, now: Time) -> Due {
    let mut recipients = HashSet::new();
    let oldest_of_each_recipient: Vec<_> = queue
        .into_iter()
        .filter(|send| recipients.insert(send.to.clone()))
        .collect();
    let next = oldest_of_each_recipient
        .iter()
        .map(|send| send.not_before)
        .min();
    match oldest_of_each_recipient
        .into_iter()
        .find(|send| send.not_before <= now)
    {
        Some(send) => Due::Send(Outbound(send)),
        None => next.map_or(Due::Nothing, Due::At),
    }
}
