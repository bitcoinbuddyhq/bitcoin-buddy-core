//! The backup key, the backup holder, the commands that make a backup fall due, and the
//! backup-due clock command.

use std::fmt;
use std::str::FromStr;

use x25519_dalek::x25519;

use crate::adapters::signal_cli::MessageTimer;
use crate::adapters::sqlite::{Error, SendId, SendKind, Write};
use crate::domain::lot::Time;
use crate::domain::{Attachment, SignalNumber};

const ANY_SECRET: [u8; 32] = [1; 32];
const FILE_NAME: &str = "bitcoin-buddy-backup.age";
const BODY: &str = "Backup";
const MAY_BE_DELETED: &str = "Backup sent, but Signal may delete it. Turn off disappearing messages in the backup holder's chat, then back up again in Desk → Backups.";
const NOT_REACHED: &str = "The backup did not reach the backup holder. BB tries again in an hour.";
const P2_WROTE: &str = "only a message from P2 sets the backup key or the backup holder";

/// An age public key BB can encrypt to: the X25519 recipient that `age-keygen` writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupKey(age::x25519::Recipient);

#[derive(Debug, PartialEq, Eq)]
pub struct NotABackupKey;

impl FromStr for BackupKey {
    type Err = NotABackupKey;

    fn from_str(text: &str) -> Result<Self, NotABackupKey> {
        let recipient = text.parse::<age::x25519::Recipient>().ok();
        let recipient = recipient.filter(can_encrypt_to);
        recipient.map(Self).ok_or(NotABackupKey)
    }
}

/// age encrypts to a key with an X25519 exchange, and panics when the shared secret is all
/// zeros. A low-order point gives all zeros with every secret, so one exchange finds it.
fn can_encrypt_to(recipient: &age::x25519::Recipient) -> bool {
    let (_, point) = bech32::decode(&recipient.to_string()).expect("age writes bech32");
    let point: [u8; 32] = point.try_into().expect("an X25519 point is 32 bytes");
    x25519(ANY_SECRET, point) != [0; 32]
}

impl fmt::Display for BackupKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A Signal number other than P2's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupHolder(SignalNumber);

#[derive(Debug, PartialEq, Eq)]
pub struct OwnNumber;

impl BackupHolder {
    /// # Errors
    ///
    /// `number` is P2's own.
    pub fn new(number: SignalNumber, p2: &SignalNumber) -> Result<Self, OwnNumber> {
        if number == *p2 {
            Err(OwnNumber)
        } else {
            Ok(Self(number))
        }
    }
}

/// What BB sends P2 in place of a backup while the backup key or the backup holder is not set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reminder {
    KeyAndHolder,
    Key,
    Holder,
}

impl Reminder {
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::KeyAndHolder => {
                "No backup sent. Set the backup key and the backup holder in Desk → Backups."
            }
            Self::Key => "No backup sent. Set the backup key in Desk → Backups.",
            Self::Holder => "No backup sent. Set the backup holder in Desk → Backups.",
        }
    }
}

/// What P2's back-up-now command did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackUpNow {
    /// A backup falls due at once.
    Due,
    /// Nothing falls due. This is the reminder that names what is not set.
    Reminder(Reminder),
}

/// What P2 has set.
pub(super) struct Settings {
    pub(super) key: Option<BackupKey>,
    pub(super) holder: Option<SignalNumber>,
}

impl Settings {
    /// Both, or the reminder that names what is not set.
    fn both(self) -> Result<(BackupKey, SignalNumber), Reminder> {
        match (self.key, self.holder) {
            (Some(key), Some(holder)) => Ok((key, holder)),
            (None, Some(_)) => Err(Reminder::Key),
            (Some(_), None) => Err(Reminder::Holder),
            (None, None) => Err(Reminder::KeyAndHolder),
        }
    }
}

pub(super) fn settings(write: &Write<'_>) -> Result<Settings, Error> {
    let (key, holder) = write.backup_key_and_holder()?;
    let key = key.map(|key| key.parse().expect("BB reads only the backup keys it wrote"));
    Ok(Settings { key, holder })
}

pub(super) fn set_key(write: &mut Write<'_>, key: &BackupKey) -> Result<(), Error> {
    write.set_backup_key(&key.to_string())
}

pub(super) fn set_holder(write: &mut Write<'_>, holder: &BackupHolder) -> Result<(), Error> {
    write.set_backup_holder(&holder.0)
}

pub(super) fn back_up_now(write: &mut Write<'_>) -> Result<BackUpNow, Error> {
    if let Err(reminder) = settings(write)?.both() {
        return Ok(BackUpNow::Reminder(reminder));
    }
    write.ask_for_backup()?;
    Ok(BackUpNow::Due)
}

/// Queues the backup, with the file it returns, or the reminder in its place. Call it first in
/// its write, so the backup holds no change of that write.
pub(super) fn due(write: &mut Write<'_>, now: Time) -> Result<Option<(SendId, Attachment)>, Error> {
    match settings(write)?.both() {
        Ok((key, holder)) => {
            let encrypted = age::encrypt(&key.0, &write.database_copy()?);
            let bytes = encrypted.expect("age encrypts into memory");
            let send = write.queue(&holder, BODY, None)?;
            write.made(send, SendKind::Backup, now)?;
            let name = FILE_NAME.to_owned();
            Ok(Some((send, Attachment { name, bytes })))
        }
        Err(reminder) => {
            let p2 = write.p2()?.expect(P2_WROTE);
            let send = write.queue(&p2, reminder.text(), None)?;
            write.made(send, SendKind::Reminder, now)?;
            Ok(None)
        }
    }
}

/// signal-cli accepted `send`.
pub(super) fn accepted(write: &mut Write<'_>, send: SendId) -> Result<(), Error> {
    write.backup_sent(send)
}

/// signal-cli rejected `send`. For a backup, P2 gets the note.
pub(super) fn rejected(write: &mut Write<'_>, send: SendId) -> Result<(), Error> {
    if write.backup_rejected(send)? {
        let p2 = write.p2()?.expect(P2_WROTE);
        write.queue(&p2, NOT_REACHED, None)?;
    }
    Ok(())
}

/// When the backup holder's chat has disappearing messages on, P2 gets the warning.
pub(super) fn holder_chat_timer(write: &mut Write<'_>, timer: MessageTimer) -> Result<(), Error> {
    if timer == MessageTimer::On {
        let p2 = write.p2()?.expect(P2_WROTE);
        write.queue(&p2, MAY_BE_DELETED, None)?;
    }
    Ok(())
}
