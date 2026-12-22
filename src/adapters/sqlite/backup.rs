use std::fs::{self, File};
use std::io::{self, Write as _};
use std::ops::Deref;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, MAIN_DB, OptionalExtension};

use super::{Database, Error, SendId, Write};
use crate::domain::SignalNumber;
use crate::domain::lot::Time;

const AT_ONCE: i64 = 0;
const AN_HOUR: i64 = 60 * 60 * 1000;
const SEVEN_DAYS: i64 = 7 * 24 * AN_HOUR;

#[derive(Clone, Copy, Debug)]
pub(crate) enum SendKind {
    Backup,
    Reminder,
}

impl Database {
    /// When the next backup falls due. None while nothing names a time, and while a backup or
    /// reminder waits for signal-cli's answer.
    pub(crate) fn backup_due_at(&self) -> Result<Option<Time>, Error> {
        let due_at = "SELECT due_at FROM backup
            WHERE NOT EXISTS (SELECT 1 FROM outbound WHERE id = backup.send)";
        let due_at = self.connection.query_row(due_at, (), |row| row.get(0));
        Ok(due_at.optional()?.flatten().map(Time))
    }

    /// The database file at `path`, its `-wal`, or its `-shm` is there.
    pub(crate) fn is_there(path: &Path) -> io::Result<bool> {
        for suffix in ["", "-wal", "-shm"] {
            if beside(path, suffix).try_exists()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// A database copy, as [`Write::database_copy`] makes it, opened in memory.
    pub(crate) fn from_image(image: &[u8]) -> Result<Self, Error> {
        let mut image = image.to_vec();
        // An in-memory connection cannot read an image that carries the WAL marker.
        if let Some(journal_mode) = image.get_mut(18..20) {
            journal_mode.fill(1);
        }
        let mut connection = Connection::open_in_memory()?;
        connection.deserialize_read_exact(MAIN_DB, image.as_slice(), image.len(), false)?;
        connection.execute_batch("PRAGMA secure_delete = ON")?;
        Ok(Self { connection })
    }

    /// Writes this database as the file at `path`, whole or not at all.
    pub(crate) fn install(&self, path: &Path) -> io::Result<()> {
        let image = self.connection.serialize(MAIN_DB);
        let image = image.expect("SQLite serializes a database it holds in memory");
        let restoring = beside(path, "-restoring");
        let mut file = File::create(&restoring)?;
        file.write_all(&image)?;
        file.sync_all()?;
        fs::rename(restoring, path)
    }
}

impl Write<'_> {
    pub(crate) fn backup_key_and_holder(
        &self,
    ) -> Result<(Option<String>, Option<SignalNumber>), Error> {
        let (key, holder) =
            self.transaction
                .query_row("SELECT age_key, holder FROM backup", (), |row| {
                    <(Option<String>, Option<String>)>::try_from(row)
                })?;
        let holder =
            holder.map(|holder| holder.parse().expect("BB reads only the holders it wrote"));
        Ok((key, holder))
    }

    pub(crate) fn set_backup_key(&mut self, key: &str) -> Result<(), Error> {
        self.transaction.execute(
            "UPDATE backup SET age_key = ?1, due_at = ?2",
            (key, AT_ONCE),
        )?;
        Ok(())
    }

    pub(crate) fn set_backup_holder(&mut self, holder: &SignalNumber) -> Result<(), Error> {
        self.transaction.execute(
            "UPDATE backup SET holder = ?1, due_at = ?2",
            (holder.as_str(), AT_ONCE),
        )?;
        Ok(())
    }

    pub(crate) fn ask_for_backup(&mut self) -> Result<(), Error> {
        self.transaction
            .execute("UPDATE backup SET due_at = ?1", (AT_ONCE,))?;
        Ok(())
    }

    /// A change at `at`. A backup falls due an hour later, unless one falls due sooner.
    pub(super) fn changed(&mut self, at: Time) -> Result<(), Error> {
        self.transaction.execute(
            "UPDATE backup SET due_at = min(coalesce(due_at, ?1), ?1)",
            (at.0 + AN_HOUR,),
        )?;
        Ok(())
    }

    /// Every committed page, those WAL mode still holds outside the main file included. It also
    /// holds this write's own changes, so call it before the write changes anything.
    pub(crate) fn database_copy(&self) -> Result<impl Deref<Target = [u8]> + '_, Error> {
        Ok(self.transaction.serialize(MAIN_DB)?)
    }

    /// BB made `send` at `made_at`, and it waits for signal-cli's answer. It holds every change
    /// so far, so none of them makes another fall due.
    pub(crate) fn made(
        &mut self,
        send: SendId,
        kind: SendKind,
        made_at: Time,
    ) -> Result<(), Error> {
        let kind = match kind {
            SendKind::Backup => "backup",
            SendKind::Reminder => "reminder",
        };
        self.transaction.execute(
            "UPDATE backup SET due_at = NULL, send = ?1, send_kind = ?2, send_made_at = ?3",
            (send.0, kind, made_at.0),
        )?;
        Ok(())
    }

    /// signal-cli accepted `send`. When it is the backup or reminder that waited, the next falls
    /// due seven days after BB made it, unless one falls due sooner.
    pub(crate) fn backup_sent(&mut self, send: SendId) -> Result<(), Error> {
        self.transaction.execute(
            "UPDATE backup SET due_at = min(coalesce(due_at, send_made_at + ?2), send_made_at + ?2)
            WHERE send = ?1",
            (send.0, SEVEN_DAYS),
        )?;
        Ok(())
    }

    /// signal-cli rejected `send`. When it is the backup or reminder that waited, the next falls
    /// due an hour after BB made it, unless one falls due sooner. True for a backup.
    pub(crate) fn backup_rejected(&mut self, send: SendId) -> Result<bool, Error> {
        let rejected = self.transaction.query_row(
            "UPDATE backup SET due_at = min(coalesce(due_at, send_made_at + ?2), send_made_at + ?2)
            WHERE send = ?1
            RETURNING send_kind = 'backup'",
            (send.0, AN_HOUR),
            |row| row.get(0),
        );
        Ok(rejected.optional()?.unwrap_or(false))
    }

    /// The number P2's messages come from, once BB has read one.
    pub(crate) fn p2(&self) -> Result<Option<SignalNumber>, Error> {
        let number = self
            .transaction
            .query_row("SELECT number FROM p2", (), |row| row.get::<_, String>(0))
            .optional()?;
        Ok(number.map(|number| number.parse().expect("BB reads only the numbers it wrote")))
    }

    pub(crate) fn remember_p2(&mut self, number: &SignalNumber) -> Result<(), Error> {
        self.transaction.execute(
            "INSERT INTO p2 (id, number) VALUES (1, ?1)
            ON CONFLICT (id) DO UPDATE SET number = excluded.number
            WHERE number != excluded.number",
            (number.as_str(),),
        )?;
        Ok(())
    }

    /// A restored database starts with a backup due at once, and with no send, no announcement
    /// whose result P2 has not had, no message BB had read and not answered, and no screen.
    pub(crate) fn forget_what_a_restore_drops(&mut self) -> Result<(), Error> {
        self.transaction
            .execute("UPDATE backup SET due_at = ?1", (AT_ONCE,))?;
        self.transaction.execute_batch(
            "DELETE FROM outbound;
            DELETE FROM announcement_copy;
            DELETE FROM inbox;
            DELETE FROM screen;
            DELETE FROM awaiting_screen;",
        )?;
        Ok(())
    }

    /// A backup's file lives only in memory, so a backup made before a restart leaves the queue
    /// and is due again.
    pub(crate) fn forget_the_backup_made_before_a_restart(&mut self) -> Result<(), Error> {
        self.transaction.execute(
            "UPDATE backup SET due_at = ?1
            WHERE send_kind = 'backup' AND send IN (SELECT id FROM outbound)",
            (AT_ONCE,),
        )?;
        self.transaction.execute(
            "DELETE FROM outbound WHERE id = (SELECT send FROM backup WHERE send_kind = 'backup')",
            (),
        )?;
        Ok(())
    }
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
