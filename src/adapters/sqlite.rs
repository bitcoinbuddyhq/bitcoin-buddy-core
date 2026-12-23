//! The one SQLite file.
//!
//! It keeps each lot ledger, the referral commission sats of each locked lot, each P1, each
//! sender's screen, the messages the bot read and BB has not answered, the outbound queue, each
//! announcement whose result P2 has not had, the backup key and backup holder, the kept spot, the
//! default minimum buy, the base premium range, the desk currency, and whether the Electrum plugin
//! is on.

mod announcement;
mod backup;
mod base_premium_range;
mod currency;
mod electrum_plugin;
mod lot_event;
mod minimum_buy;
mod outbound;
mod p1;
mod referral;
mod spot;

use std::fmt;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};

use crate::domain::lot::{CustodyMode, Lot, LotEvent, LotEventId, LotId, Refused, Time};
use crate::domain::{File, OnboardingStep, P1Id, SignalNumber};

pub(crate) use announcement::AnnouncementResult;
pub(crate) use backup::SendKind;
pub(crate) use lot_event::{decode_file, encode_file};

/// `REPLACE` removes a row and fires no delete trigger, so an insert that could conflict is refused.
/// The `CHECK` names the other columns, so none can be dropped. `outbound` never reuses an id, so
/// the send an `awaiting_screen` row, the `backup` row, or an `announcement_copy` row names is
/// never a later one, and that backup, reminder, or copy waits only while `outbound` holds it.
/// `secure_delete` overwrites a removed row, so a message BB answered leaves none of its text in
/// the database file. Its `-wal` file keeps that text until SQLite reuses the space or BB closes
/// the database.
const TABLES: &str = "
PRAGMA journal_mode = WAL;
PRAGMA secure_delete = ON;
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
CREATE TABLE IF NOT EXISTS referral_commission (
    sale INTEGER PRIMARY KEY REFERENCES lot_event (place),
    sats INTEGER NOT NULL CHECK (sats >= 0)
) STRICT;
CREATE TABLE IF NOT EXISTS p1 (
    id INTEGER PRIMARY KEY,
    signal_number TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    nickname TEXT NOT NULL,
    base_premium INTEGER NOT NULL CHECK (base_premium BETWEEN 100 AND 2000),
    referring_p1 INTEGER REFERENCES p1 (id),
    referral_share INTEGER CHECK (referral_share BETWEEN 0 AND 10000),
    default_trade_amount INTEGER NOT NULL,
    custody_mode TEXT NOT NULL,
    deactivated INTEGER NOT NULL DEFAULT 0 CHECK (deactivated IN (0, 1)),
    CHECK ((referring_p1 IS NULL) = (referral_share IS NULL))
) STRICT;
CREATE UNIQUE INDEX IF NOT EXISTS p1_nickname ON p1 (nickname COLLATE NOCASE);
CREATE TABLE IF NOT EXISTS onboarding (
    p1 INTEGER PRIMARY KEY REFERENCES p1 (id),
    answered INTEGER NOT NULL CHECK (answered BETWEEN 1 AND 5)
) STRICT;
CREATE TABLE IF NOT EXISTS screen (
    sender TEXT PRIMARY KEY NOT NULL,
    screen TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS inbox (
    id INTEGER PRIMARY KEY,
    message TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS outbound (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    recipient TEXT NOT NULL,
    body TEXT NOT NULL,
    file TEXT,
    not_before INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS awaiting_screen (
    sender TEXT PRIMARY KEY NOT NULL,
    send INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS announcement_copy (
    send INTEGER PRIMARY KEY,
    announcement INTEGER NOT NULL,
    p1 INTEGER NOT NULL REFERENCES p1 (id),
    accepted INTEGER CHECK (accepted IN (0, 1))
) STRICT;
CREATE TABLE IF NOT EXISTS backup (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    age_key TEXT,
    holder TEXT,
    due_at INTEGER,
    send INTEGER,
    send_kind TEXT CHECK (send_kind IN ('backup', 'reminder')),
    send_made_at INTEGER,
    CHECK ((send IS NULL) = (send_kind IS NULL) AND (send IS NULL) = (send_made_at IS NULL))
) STRICT;
INSERT OR IGNORE INTO backup (id) VALUES (1);
CREATE TABLE IF NOT EXISTS p2 (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    number TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS kept_spot (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    fiat INTEGER NOT NULL,
    sats INTEGER NOT NULL,
    fetched INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS default_minimum_buy (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    fiat INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS base_premium_range (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    lowest INTEGER NOT NULL,
    highest INTEGER NOT NULL,
    CHECK (100 <= lowest AND lowest <= highest AND highest <= 2000)
) STRICT;
CREATE TABLE IF NOT EXISTS desk_currency (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL CHECK (name IN ('rupees', 'dollars'))
) STRICT;
CREATE TABLE IF NOT EXISTS electrum_plugin (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    is_on INTEGER NOT NULL CHECK (is_on IN (0, 1))
) STRICT;
";

type Appended = (LotEventId, Time, LotEvent);

#[derive(Clone, Copy, Debug)]
pub(crate) struct InboxId(i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SendId(i64);

#[derive(Debug)]
pub(crate) struct Queued {
    pub(crate) id: SendId,
    pub(crate) to: SignalNumber,
    pub(crate) body: String,
    /// A file signal-cli holds. A backup's file is not here: BB keeps it in memory by `id`.
    pub(crate) file: Option<File>,
    pub(crate) not_before: Time,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ActiveSender {
    P2,
    P1(Option<Onboarding>),
}

/// A recorded P1 who has not finished onboarding, at the first step that P1 has not answered.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Onboarding {
    pub(crate) p1: P1Id,
    pub(crate) display_name: String,
    pub(crate) custody_mode: CustodyMode,
    pub(crate) step: OnboardingStep,
}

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
        let mut database = Self { connection };
        let mut write = database.write()?;
        write.forget_the_backup_made_before_a_restart()?;
        write.commit()?;
        Ok(database)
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
        stored_screen(&self.connection, sender)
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
        self.changed(at)?;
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

    pub(crate) fn stored_screen(&self, sender: &SignalNumber) -> Result<Option<String>, Error> {
        stored_screen(&self.transaction, sender)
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

    pub(crate) fn commit(self) -> Result<(), Error> {
        Ok(self.transaction.commit()?)
    }
}

fn stored_screen(connection: &Connection, sender: &SignalNumber) -> Result<Option<String>, Error> {
    let screen = connection.query_row(
        "SELECT screen FROM screen WHERE sender = ?1",
        (sender.as_str(),),
        |row| row.get(0),
    );
    Ok(screen.optional()?)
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
