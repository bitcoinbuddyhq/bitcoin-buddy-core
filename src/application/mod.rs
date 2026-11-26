//! Use cases. They call ports and contain no transport code.

mod menu;

use std::path::Path;

use crate::adapters::sqlite::{self, Database};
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

    /// Answer `text` from `sender`. The sender's screen and the reply are kept in one write.
    ///
    /// # Errors
    ///
    /// The write does not complete. The screen is then as it was, and there is no reply.
    pub fn receive(&mut self, sender: &Sender, text: &str) -> Result<Option<Reply>, sqlite::Error> {
        let number = sender.number();
        let stored = self.database.screen(number)?;
        let answer = menu::answer(sender, stored.as_deref(), text.trim());
        let mut write = self.database.write()?;
        write.screen(number, answer.screen)?;
        if let Some(body) = answer.reply {
            write.reply(number, body)?;
        }
        write.commit()?;
        Ok(answer.reply.map(|body| Reply {
            to: number.clone(),
            body: body.to_owned(),
        }))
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
