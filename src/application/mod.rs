//! Use cases. They call ports and contain no transport code.

mod menu;
mod outbound;

use std::path::Path;

use crate::adapters::clock;
use crate::adapters::signal_cli::{Answer, Reason};
use crate::adapters::sqlite::{self, Database, Write};
use crate::domain::lot::{Lot, LotEvent, LotId, Recorded, Time};
use crate::domain::{Message, NewP1, P1, P1Id, SignalNumber};

pub use outbound::{Due, Outbound};

const RETRY_AFTER_MILLIS: i64 = 60_000;

/// Seam tests and transports reach the menus only through [`Bb::receive`] and [`Bb::answer_read`].
#[derive(Debug)]
pub struct Bb {
    database: Database,
}

impl Bb {
    /// Open the database file, or create it.
    ///
    /// # Errors
    ///
    /// SQLite cannot open the file.
    pub fn open(path: &Path) -> Result<Self, sqlite::Error> {
        let database = Database::open(path)?;
        Ok(Self { database })
    }

    /// Record `message`, then answer each message BB has not answered, this one last.
    ///
    /// # Errors
    ///
    /// A write does not complete. A message it had not answered stays, and BB answers it first
    /// the next time.
    pub fn receive(&mut self, message: &Message) -> Result<(), sqlite::Error> {
        self.database.store_unanswered(message)?;
        self.answer_read()
    }

    /// Answer each message BB has not answered, oldest first. What a message
    /// records, its sender's screen, its reply, and its removal share one write (ADR-0075).
    ///
    /// BB skips a sender's message while signal-cli has not answered, with a timestamp, the send
    /// that shows that sender the screen BB holds. A skipped message gets no reply and leaves that
    /// screen, except a P1's wake word, which sends that screen again, and P2's `menu`.
    ///
    /// # Errors
    ///
    /// A write does not complete. That message stays, and BB answers it first the next time.
    pub fn answer_read(&mut self) -> Result<(), sqlite::Error> {
        while let Some((id, message)) = self.database.oldest_unanswered()? {
            let number = message.sender.number();
            let stored = self.database.screen(number)?;
            let skipping = self.database.awaiting_screen(number)?;
            let mut write = self.database.write()?;
            let answer = menu::answer(&message, stored.as_deref(), skipping, &mut write)?;
            write.screen(number, answer.screen.as_deref())?;
            if let Some(body) = &answer.reply {
                let send = write.queue(number, body)?;
                write.await_screen(number, send)?;
            }
            write.answered_message(id)?;
            write.commit()?;
        }
        Ok(())
    }

    /// # Errors
    ///
    /// The write does not complete. No lot is then recorded.
    pub fn record_lot(&mut self, recorded: Recorded) -> Result<LotId, sqlite::Error> {
        let mut write = self.database.write()?;
        let lot = record_lot(&mut write, recorded)?;
        write.commit()?;
        Ok(lot)
    }

    /// Each lot, in the order the lots were recorded, with its state and figures.
    ///
    /// # Errors
    ///
    /// A lot ledger cannot be read.
    pub fn lots(&self) -> Result<Vec<(LotId, Lot)>, sqlite::Error> {
        self.database.lots()
    }

    /// P2's add-a-P1 command. The welcome to that P1 goes on the outbound queue in the same write.
    /// It adds none when a figure is out of range, a P1 already has that Signal number, or the
    /// introduction names a Signal number that is not a P1.
    ///
    /// # Errors
    ///
    /// The write does not complete. No P1 is then added, and no welcome is queued.
    pub fn add_p1(&mut self, p1: NewP1) -> Result<Option<P1Id>, sqlite::Error> {
        let Some(p1) = p1.checked() else {
            return Ok(None);
        };
        let mut write = self.database.write()?;
        let added = add_p1(&mut write, &p1)?;
        write.commit()?;
        Ok(added)
    }

    /// P2's deactivate-a-P1 command. The P1 stays recorded, introduction included. None for a
    /// Signal number that is no P1's.
    ///
    /// # Errors
    ///
    /// The write does not complete. No P1 is then deactivated.
    pub fn deactivate_p1(&mut self, number: &SignalNumber) -> Result<Option<P1Id>, sqlite::Error> {
        let mut write = self.database.write()?;
        let deactivated = deactivate_p1(&mut write, number)?;
        write.commit()?;
        Ok(deactivated)
    }

    /// Each P1, in the order P2 added them.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn p1s(&self) -> Result<Vec<(P1Id, P1)>, sqlite::Error> {
        self.database.p1s()
    }

    /// What the clock driver sends at `now`: the oldest send that no send before it to the same
    /// recipient holds back, or when the next one falls due.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn due(&self, now: Time) -> Result<Due, sqlite::Error> {
        Ok(outbound::release(self.database.outbound()?, now))
    }

    /// signal-cli answered `send`. A timestamp removes it. A network failure keeps it for 60
    /// seconds from `now`, and any other rejection drops it.
    ///
    /// # Errors
    ///
    /// The write does not complete. The send then goes again when BB next starts.
    pub fn answered(
        &mut self,
        send: Outbound,
        answer: &Answer,
        now: Time,
    ) -> Result<(), sqlite::Error> {
        let id = send.0.id;
        drop(send);
        let mut write = self.database.write()?;
        match answer {
            Answer::Accepted => {
                write.dequeue(id)?;
                write.stop_awaiting(id)?;
            }
            Answer::Rejected {
                reason: Reason::NetworkFailure,
                ..
            } => write.kept_until(id, Time(now.0 + RETRY_AFTER_MILLIS))?,
            Answer::Rejected {
                reason: Reason::Other,
                ..
            } => write.dequeue(id)?,
        }
        write.commit()
    }
}

fn record_lot(write: &mut Write<'_>, recorded: Recorded) -> Result<LotId, sqlite::Error> {
    let lot = write.next_lot_id()?;
    write.append(lot, clock::now(), LotEvent::Recorded(recorded))?;
    Ok(lot)
}

fn add_p1(write: &mut Write<'_>, p1: &P1) -> Result<Option<P1Id>, sqlite::Error> {
    if write.p1_id(&p1.signal_number)?.is_some() || nickname_taken(write, &p1.nickname)? {
        return Ok(None);
    }
    if let Some(introduction) = &p1.introduction
        && write.p1_id(&introduction.referring_p1)?.is_none()
    {
        return Ok(None);
    }
    let id = write.add_p1(p1)?;
    write.queue(&p1.signal_number, &welcome(&p1.display_name))?;
    Ok(Some(id))
}

fn deactivate_p1(
    write: &mut Write<'_>,
    number: &SignalNumber,
) -> Result<Option<P1Id>, sqlite::Error> {
    let Some(id) = write.p1_id(number)? else {
        return Ok(None);
    };
    write.deactivate(id)?;
    Ok(Some(id))
}

/// Whether a recorded P1 has `nickname`, ignoring case.
fn nickname_taken(write: &Write<'_>, nickname: &str) -> Result<bool, sqlite::Error> {
    let nickname = nickname.to_lowercase();
    let p1s = write.p1s()?;
    Ok(p1s
        .iter()
        .any(|(_, p1)| p1.nickname.to_lowercase() == nickname))
}

/// The welcome's last line, and the line Buy replies before the P1 finishes onboarding.
const START_LINE: &str = "Type start to begin your bitcoin journey.";

fn welcome(display_name: &str) -> String {
    format!(
        "{display_name}\ntrade or buy opens the menu\nAnything else stays a chat with me\n\
        {START_LINE}"
    )
}
