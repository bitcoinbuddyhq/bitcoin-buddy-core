//! Use cases. They call ports and contain no transport code.

mod menu;

use std::path::Path;

use crate::adapters::clock;
use crate::adapters::sqlite::{self, Database, Write};
use crate::domain::lot::{Lot, LotEvent, LotId, Recorded};
use crate::domain::{Sender, SignalNumber};

/// Seam tests and transports reach the menus only through [`Bb::receive`].
#[derive(Debug)]
pub struct Bb {
    database: Database,
}

/// A reply BB wrote in one write with its sender's screen. Only [`Bb`] makes one.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub struct Reply {
    to: SignalNumber,
    body: String,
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

    /// Answer `text` from `sender`. What the message records, the sender's screen, and the reply
    /// are kept in one write (ADR-0075).
    ///
    /// # Errors
    ///
    /// The write does not complete. Nothing is then recorded, the screen is as it was, and there
    /// is no reply.
    pub fn receive(&mut self, sender: &Sender, text: &str) -> Result<Option<Reply>, sqlite::Error> {
        let number = sender.number();
        let stored = self.database.screen(number)?;
        let mut write = self.database.write()?;
        let answer = menu::answer(sender, stored.as_deref(), text.trim(), &mut write)?;
        write.screen(number, answer.screen.as_deref())?;
        if let Some(body) = &answer.reply {
            write.reply(number, body)?;
        }
        write.commit()?;
        let to = number.clone();
        Ok(answer.reply.map(|body| Reply { to, body }))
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

    /// The reply signal-cli had not answered when BB stopped.
    ///
    /// # Errors
    ///
    /// The database cannot be read.
    pub fn unanswered_reply(&self) -> Result<Option<Reply>, sqlite::Error> {
        let reply = self.database.unanswered_reply()?;
        Ok(reply.map(|(to, body)| Reply { to, body }))
    }

    /// signal-cli answered `reply`, with a timestamp or a rejection, so BB does not send it again.
    ///
    /// # Errors
    ///
    /// The write does not complete. BB then sends `reply` again when it next starts.
    pub fn answered(&mut self, reply: Reply) -> Result<(), sqlite::Error> {
        drop(reply);
        self.database.answered()
    }
}

fn record_lot(write: &mut Write<'_>, recorded: Recorded) -> Result<LotId, sqlite::Error> {
    let lot = write.next_lot_id()?;
    write.append(lot, clock::now(), LotEvent::Recorded(recorded))?;
    Ok(lot)
}

impl Reply {
    /// Who the reply goes to. For P2 it is Note to Self.
    #[must_use]
    pub const fn to(&self) -> &SignalNumber {
        &self.to
    }

    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}
