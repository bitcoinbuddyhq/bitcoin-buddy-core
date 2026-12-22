use std::fmt;
use std::io::{self, BufRead};
use std::path::Path;

use age::DecryptError;
use age::x25519::Identity;

use crate::adapters::clock;
use crate::adapters::sqlite::{self, Database};
use crate::domain::lot::LotEvent;

/// Installs `backup` as the database file at `database`, where no database is there.
///
/// Each lot in it becomes a restored lot, and it keeps no send, no announcement whose result P2
/// has not had, no message BB had read and not answered, and no screen.
///
/// The secret key is the first line of `secret_key` that is neither empty nor a `#` comment, so
/// the file `age-keygen` writes works as it is.
///
/// # Errors
///
/// [`NotRestored`] says why. Nothing is then installed.
pub fn restore(
    database: &Path,
    backup: &[u8],
    secret_key: impl BufRead,
) -> Result<(), NotRestored> {
    if Database::is_there(database)? {
        return Err(NotRestored::DatabaseThere);
    }
    let image = decrypt(backup, secret_key)?;
    // The copy is in memory, so it fails only when the decrypted file is not a database BB wrote.
    let restored = restored_copy(&image).map_err(|_not_bbs| NotRestored::NotABbDatabase)?;
    // A database may have been put there while restore waited for the secret key.
    if Database::is_there(database)? {
        return Err(NotRestored::DatabaseThere);
    }
    restored.install(database)?;
    Ok(())
}

fn restored_copy(image: &[u8]) -> Result<Database, sqlite::Error> {
    let mut restored = Database::from_image(image)?;
    let mut write = restored.write()?;
    let now = clock::now();
    for (lot, _) in write.lots()? {
        write.append(lot, now, LotEvent::Restored)?;
    }
    write.forget_what_a_restore_drops()?;
    write.commit()?;
    Ok(restored)
}

fn decrypt(backup: &[u8], secret_key: impl BufRead) -> Result<Vec<u8>, NotRestored> {
    for line in secret_key.lines() {
        let line = line?;
        let key = line.trim();
        if !key.is_empty() && !key.starts_with('#') {
            let secret = key
                .parse::<Identity>()
                .map_err(|_not_a_key| NotRestored::KeyDoesNotOpen)?;
            return age::decrypt(&secret, backup).map_err(|err| match err {
                DecryptError::NoMatchingKeys => NotRestored::KeyDoesNotOpen,
                _damaged => NotRestored::Damaged,
            });
        }
    }
    Err(NotRestored::KeyDoesNotOpen)
}

/// Why `bitcoin-buddy restore` installed nothing. Its `Display` is the line it writes on stderr.
#[derive(Debug)]
pub enum NotRestored {
    /// The folder holds `bitcoin-buddy.db`, `bitcoin-buddy.db-wal`, or `bitcoin-buddy.db-shm`, or another
    /// process holds its lock.
    DatabaseThere,
    KeyDoesNotOpen,
    /// age cannot decrypt the file whole, for a reason other than the secret key.
    Damaged,
    NotABbDatabase,
    Io(io::Error),
}

impl fmt::Display for NotRestored {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DatabaseThere => f.write_str(
                "This folder holds a database. Stop bitcoin-buddy, move the folder aside, and restore again.",
            ),
            Self::KeyDoesNotOpen => f.write_str("That secret key does not open this backup."),
            Self::Damaged => {
                f.write_str("This backup file is damaged. Get it again from the backup holder.")
            }
            Self::NotABbDatabase => f.write_str("This backup does not hold a BB database."),
            Self::Io(err) => write!(f, "The database was not installed: {err}"),
        }
    }
}

impl std::error::Error for NotRestored {}

impl From<io::Error> for NotRestored {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
