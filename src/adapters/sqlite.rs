//! The one SQLite file. It keeps each lot ledger.

mod lot_event;

use std::fmt;
use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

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
";

type Appended = (LotEventId, Time, LotEvent);

#[derive(Debug)]
pub struct Database {
    connection: Connection,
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

    /// Append one lot event to a lot's lot ledger, checked against the earlier ones in the same
    /// write.
    ///
    /// # Errors
    ///
    /// The lot ledger refuses the lot event, or the write does not complete. Neither appends it.
    pub fn append(&mut self, lot: LotId, at: Time, event: LotEvent) -> Result<LotEventId, Error> {
        let write = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let before = replay(lot, lot_events(&write, lot)?)?;
        let place = LotEventId(write.query_row(
            "SELECT coalesce(max(place) + 1, 0) FROM lot_event",
            (),
            |row| row.get(0),
        )?);
        let (kind, fields) = lot_event::encode(&event);
        Lot::after(before, place, at, event)?;
        write.execute(
            "INSERT INTO lot_event (place, lot, at, kind, fields) VALUES (?1, ?2, ?3, ?4, ?5)",
            (place.0, lot.0, at.0, kind, fields),
        )?;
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
