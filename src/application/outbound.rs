use std::collections::HashSet;

use crate::adapters::sqlite::{Queued, SendId};
use crate::domain::lot::Time;
use crate::domain::{Attachment, SendFile, SignalNumber};

/// A send the queue releases. It leaves the queue in [`Bb::answered`](super::Bb::answered).
#[derive(Debug)]
pub struct Outbound {
    pub(super) queued: Queued,
    pub(super) file: Option<SendFile>,
}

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
        &self.queued.to
    }

    #[must_use]
    pub fn body(&self) -> &str {
        &self.queued.body
    }

    #[must_use]
    pub const fn file(&self) -> Option<&SendFile> {
        self.file.as_ref()
    }

    /// The chat whose disappearing-messages timer BB reads once signal-cli accepts this send:
    /// the backup holder's, for a backup.
    #[must_use]
    pub fn message_timer_to_read(&self) -> Option<&SignalNumber> {
        matches!(self.file, Some(SendFile::Made(_))).then(|| self.to())
    }
}

/// The backup's file goes with its own send.
pub(super) fn release(queue: Vec<Queued>, backup: Option<&(SendId, Attachment)>, now: Time) -> Due {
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
        Some(mut queued) => {
            let made = backup.filter(|(send, _)| *send == queued.id);
            let made = made.map(|(_, file)| SendFile::Made(file.clone()));
            let file = made.or_else(|| queued.file.take().map(SendFile::Held));
            Due::Send(Outbound { queued, file })
        }
        None => next.map_or(Due::Nothing, Due::At),
    }
}
