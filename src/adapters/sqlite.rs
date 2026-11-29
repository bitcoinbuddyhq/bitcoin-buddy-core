//! The one SQLite file. It keeps each lot ledger, each sender's screen, and the reply signal-cli
//! has not answered.

mod lot_event;

use std::fmt;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior};

use crate::domain::SignalNumber;
use crate::domain::lot::{Lot, LotEvent, LotEventId, LotId, Refused, Time};

/// `REPLACE` removes a row and fires no delete trigger, so an insert that could conflict is refused.
/// The `CHECK` names the other columns, so none can be dropped.
const TABLES: &str = "
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS lot_event (
    place INTEGER PRIMARY KEY,
    lot INTEGER NOT NULL,
    at INTEGER NOT NULL,
    kind TEXT NOT NULL,
    fields TEXT NOT NULL,
    CHECK (coalesce(lot, at, kind, fields) IS NOT NULL)
) STRICT;
CREATE TRIGGER IF NOT EXISTS lot_event_goes_last BEFORE INSERT ON lot_event
WHEN NEW.place <= (SELECT max(place) FROM lot_event)
BEGIN SELECT RAISE(ABORT, 'a lot event goes last'); END;
CREATE TRIGGER IF NOT EXISTS lot_event_is_never_changed BEFORE UPDATE ON lot_event
BEGIN SELECT RAISE(ABORT, 'a lot event is never changed'); END;
CREATE TRIGGER IF NOT EXISTS lot_event_is_never_removed BEFORE DELETE ON lot_event
BEGIN SELECT RAISE(ABORT, 'a lot event is never removed'); END;
CREATE TABLE IF NOT EXISTS screen (
    sender TEXT PRIMARY KEY NOT NULL,
    screen TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS unanswered_reply (
    only INTEGER PRIMARY KEY CHECK (only = 1),
    recipient TEXT NOT NULL,
    body TEXT NOT NULL
) STRICT;
";

type Appended = (LotEventId, Time, LotEvent);

#[derive(Debug)]
pub struct Database {
    connection: Connection,
}

#[derive(Debug)]
pub(crate) struct Write<'db> {
    transaction: Transaction<'db>,
}

impl Database {
    /// Open the database file, or create it.
    ///
    /// # Errors
    ///
    /// SQLite cannot open the file.
    pub fn open(path: &Path) -> Result<Self, Error> {
        let connection = Connection::open(path)?;
        connection.execute_batch(TABLES)?;
        Ok(Self { connection })
    }

    /// The lot-ledger seams' append-a-lot-event command: one lot event in a write of its own
    /// (ADR-0060, ADR-0064).
    ///
    /// # Errors
    ///
    /// The lot ledger refuses the lot event, or the write does not complete. Neither appends it.
    pub fn append(&mut self, lot: LotId, at: Time, event: LotEvent) -> Result<LotEventId, Error> {
        let mut write = self.write()?;
        let place = write.append(lot, at, event)?;
        write.commit()?;
        Ok(place)
    }

    /// A lot's lot events, in append order.
    ///
    /// # Errors
    ///
    /// The lot ledger cannot be read.
    pub fn lot_events(&self, lot: LotId) -> Result<Vec<Appended>, Error> {
        lot_events(&self.connection, lot)
    }

    /// The lot, or none before it is recorded.
    ///
    /// # Errors
    ///
    /// The lot ledger cannot be read.
    pub fn lot(&self, lot: LotId) -> Result<Option<Lot>, Error> {
        replay(lot, self.lot_events(lot)?)
    }

    /// The lot as it was right after one of its lot events.
    ///
    /// # Errors
    ///
    /// The lot ledger cannot be read.
    pub fn lot_at(&self, lot: LotId, last: LotEventId) -> Result<Option<Lot>, Error> {
        let events = self.lot_events(lot)?.into_iter();
        replay(lot, events.take_while(|(place, ..)| *place <= last))
    }

    pub(crate) fn lots(&self) -> Result<Vec<(LotId, Lot)>, Error> {
        lots(&self.connection)
    }

    pub(crate) fn write(&mut self) -> Result<Write<'_>, Error> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        Ok(Write { transaction })
    }

    pub(crate) fn screen(&self, sender: &SignalNumber) -> Result<Option<String>, Error> {
        let screen = self.connection.query_row(
            "SELECT screen FROM screen WHERE sender = ?1",
            (sender.as_str(),),
            |row| row.get(0),
        );
        Ok(screen.optional()?)
    }

    pub(crate) fn unanswered_reply(&self) -> Result<Option<(SignalNumber, String)>, Error> {
        let select = "SELECT recipient, body FROM unanswered_reply";
        let read = |row: &Row<'_>| <(String, String)>::try_from(row);
        let reply = self.connection.query_row(select, (), read);
        Ok(reply.optional()?.map(|(recipient, body)| {
            let recipient = recipient
                .parse()
                .expect("BB reads only the replies it wrote");
            (recipient, body)
        }))
    }

    pub(crate) fn answered(&mut self) -> Result<(), Error> {
        self.connection
            .execute("DELETE FROM unanswered_reply", ())?;
        Ok(())
    }
}

impl Write<'_> {
    pub(crate) fn append(
        &mut self,
        lot: LotId,
        at: Time,
        event: LotEvent,
    ) -> Result<LotEventId, Error> {
        let before = self.lot(lot)?;
        let place = LotEventId(self.transaction.query_row(
            "SELECT coalesce(max(place) + 1, 0) FROM lot_event",
            (),
            |row| row.get(0),
        )?);
        let (kind, fields) = lot_event::encode(&event);
        Lot::after(before, place, at, event)?;
        self.transaction.execute(
            "INSERT INTO lot_event (place, lot, at, kind, fields) VALUES (?1, ?2, ?3, ?4, ?5)",
            (place.0, lot.0, at.0, kind, fields),
        )?;
        Ok(place)
    }

    pub(crate) fn next_lot_id(&self) -> Result<LotId, Error> {
        let next = "SELECT coalesce(max(lot), 0) + 1 FROM lot_event";
        let id = self.transaction.query_row(next, (), |row| row.get(0))?;
        Ok(LotId(id))
    }

    pub(crate) fn lot(&self, lot: LotId) -> Result<Option<Lot>, Error> {
        replay(lot, lot_events(&self.transaction, lot)?)
    }

    pub(crate) fn lots(&self) -> Result<Vec<(LotId, Lot)>, Error> {
        lots(&self.transaction)
    }

    pub(crate) fn screen(
        &mut self,
        sender: &SignalNumber,
        screen: Option<&str>,
    ) -> Result<(), Error> {
        match screen {
            Some(screen) => self.transaction.execute(
                "INSERT INTO screen (sender, screen) VALUES (?1, ?2)
                ON CONFLICT (sender) DO UPDATE SET screen = excluded.screen",
                (sender.as_str(), screen),
            )?,
            None => self
                .transaction
                .execute("DELETE FROM screen WHERE sender = ?1", (sender.as_str(),))?,
        };
        Ok(())
    }

    pub(crate) fn reply(&mut self, to: &SignalNumber, body: &str) -> Result<(), Error> {
        self.transaction.execute(
            "INSERT INTO unanswered_reply (only, recipient, body) VALUES (1, ?1, ?2)
            ON CONFLICT (only) DO UPDATE SET recipient = excluded.recipient, body = excluded.body",
            (to.as_str(), body),
        )?;
        Ok(())
    }

    pub(crate) fn commit(self) -> Result<(), Error> {
        Ok(self.transaction.commit()?)
    }
}

fn lot_events(connection: &Connection, lot: LotId) -> Result<Vec<Appended>, Error> {
    let mut events = connection.prepare_cached(
        "SELECT place, at, kind, fields FROM lot_event WHERE lot = ?1 ORDER BY place",
    )?;
    let rows = events.query_and_then((lot.0,), |row| {
        let (place, at, kind, fields) = <(u32, i64, String, String)>::try_from(row)?;
        let place = LotEventId(place);
        let event = lot_event::decode(&kind, &fields);
        let why = "its kind and fields are not a lot event";
        let event = event.ok_or(Error::Unreadable { lot, place, why })?;
        Ok((place, Time(at), event))
    })?;
    rows.collect()
}

fn lots(connection: &Connection) -> Result<Vec<(LotId, Lot)>, Error> {
    let mut ids = connection.prepare_cached("SELECT DISTINCT lot FROM lot_event ORDER BY lot")?;
    let ids = ids.query_map((), |row| row.get(0).map(LotId))?;
    let mut lots = vec![];
    for id in ids {
        let id = id?;
        let lot = replay(id, lot_events(connection, id)?)?;
        lots.extend(lot.map(|lot| (id, lot)));
    }
    Ok(lots)
}

fn replay(lot: LotId, events: impl IntoIterator<Item = Appended>) -> Result<Option<Lot>, Error> {
    let mut replayed = None;
    for (place, at, event) in events {
        let why = "the lot ledger refuses it";
        let after = Lot::after(replayed, place, at, event);
        replayed = Some(after.map_err(|Refused| Error::Unreadable { lot, place, why })?);
    }
    Ok(replayed)
}

#[derive(Debug)]
pub enum Error {
    Refused,
    /// A stored lot event is not one the lot ledger accepted.
    Unreadable {
        lot: LotId,
        place: LotEventId,
        why: &'static str,
    },
    Sqlite(rusqlite::Error),
}

impl From<Refused> for Error {
    fn from(Refused: Refused) -> Self {
        Self::Refused
    }
}

impl From<rusqlite::Error> for Error {
    fn from(err: rusqlite::Error) -> Self {
        Self::Sqlite(err)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused => f.write_str("the lot ledger refuses the lot event"),
            Self::Unreadable { lot, place, why } => {
                write!(f, "lot {} place {} is unreadable: {why}", lot.0, place.0)
            }
            Self::Sqlite(err) => write!(f, "SQLite: {err}"),
        }
    }
}

impl std::error::Error for Error {}
