use super::{NOT_ACCEPTED, above_maximum_buy, number, spot_line, to_be_implemented};
use crate::adapters::sqlite::{Error, Write};
use crate::application::backup::{
    self, BackUpNow, BackupHolder, BackupKey, NotABackupKey, OwnNumber,
};
use crate::application::{SpotSource, StillForSale, set_default_minimum_buy};
use crate::domain::lot::Time;
use crate::domain::money::{Fiat, Rupees};
use crate::domain::status::Status;
use crate::domain::{DefaultMinimumBuy, NotADefaultMinimumBuy, SignalNumber};
use crate::ports::PriceOracle;

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
0. Go back";

const BACKUPS_ROWS: &str = "\
1. Backup key
2. Backup holder
3. Back up now
4. How to make a backup key
0. Go back";

const HOW_TO_MAKE_A_BACKUP_KEY: &str = "\
Make the backup key on a computer, not this phone. Install age 1.3 or later from age-encryption.org, then run:
age-keygen -pq=false -o backup-key.txt
It prints the public key, which starts with age1. Enter that at Backups 1. Keep backup-key.txt off this phone. It holds the secret key that opens each backup.
0. Go back";

const KEY_PROMPT: &str = "\
Enter the backup key, the age public key that starts with age1.
0. Go back";

const HOLDER_PROMPT: &str = "\
Enter the backup holder's Signal number, with the country code.
0. Go back";

const NO_SPOT: &str = "There is no spot now.";

const SECRET_KEY: &str = "That is a secret key. Delete that message, and make a new key pair.";
const OWN_NUMBER: &str = "The backup holder must be another number.";
const KEY_SET: &str = "Backup key set. Keep its secret key off this phone, and check it by opening a backup with age on another device.";
const HOLDER_SET: &str = "Backup holder set. Turn off disappearing messages in that chat.";
const BACKING_UP: &str = "Backing up now.";
const MINIMUM_SET: &str = "Default minimum buy set.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Desk,
    Status,
    DefaultMinimumBuy,
    Backups,
    KeyPrompt,
    HolderPrompt,
    HowToMakeABackupKey,
}

/// Each screen with the name BB stores it by.
const NAMES: [(State, &str); 7] = [
    (State::Desk, "Desk"),
    (State::Status, "Status"),
    (State::DefaultMinimumBuy, "Default minimum buy"),
    (State::Backups, "Backups"),
    (State::KeyPrompt, "Backup key"),
    (State::HolderPrompt, "Backup holder"),
    (State::HowToMakeABackupKey, "How to make a backup key"),
];

#[derive(Debug)]
pub(super) struct Screen(State);

pub(super) fn open() -> (Screen, String) {
    (Screen(State::Desk), DESK.to_owned())
}

impl Screen {
    /// `None` is Back from Desk to the P2 main menu.
    pub(super) fn answer(
        self,
        text: &str,
        own: &SignalNumber,
        write: &mut Write<'_>,
        oracle: SpotSource<'_, impl PriceOracle>,
    ) -> Result<Option<(Self, String)>, Error> {
        let (above, state) = match (self.0, text) {
            (State::Desk, "0") => return Ok(None),
            (State::Desk, "3" | "4") => {
                return Ok(Some((Self(State::Desk), to_be_implemented(DESK))));
            }
            (State::Desk, "2") => (None, State::DefaultMinimumBuy),
            (State::Status | State::DefaultMinimumBuy, "0") => (None, State::Desk),
            (State::DefaultMinimumBuy, _) => {
                return confirm_minimum(text, write, oracle.now).map(Some);
            }
            (State::Desk, "1") | (State::Status, _) => (None, State::Status),
            (State::Desk, "5")
            | (State::KeyPrompt | State::HolderPrompt | State::HowToMakeABackupKey, "0") => {
                (None, State::Backups)
            }
            (State::Desk, _) | (State::Backups, "0") => (None, State::Desk),
            (State::Backups, "1") => (None, State::KeyPrompt),
            (State::Backups, "2") => (None, State::HolderPrompt),
            (State::Backups, "3") => match backup::back_up_now(write)? {
                BackUpNow::Due => (Some(BACKING_UP), State::Backups),
                BackUpNow::Reminder(reminder) => (Some(reminder.text()), State::Backups),
            },
            (State::Backups, "4") | (State::HowToMakeABackupKey, _) => {
                (None, State::HowToMakeABackupKey)
            }
            (State::Backups, _) => (None, State::Backups),
            (State::KeyPrompt, _) if text.contains("AGE-SECRET-KEY-") => {
                (Some(SECRET_KEY), State::KeyPrompt)
            }
            (State::KeyPrompt, _) => match text.parse::<BackupKey>() {
                Ok(key) => {
                    backup::set_key(write, &key)?;
                    (Some(KEY_SET), State::Backups)
                }
                Err(NotABackupKey) => (Some(NOT_ACCEPTED), State::KeyPrompt),
            },
            (State::HolderPrompt, _) => {
                match text.parse().map(|number| BackupHolder::new(number, own)) {
                    Ok(Ok(holder)) => {
                        backup::set_holder(write, &holder)?;
                        (Some(HOLDER_SET), State::Backups)
                    }
                    Ok(Err(OwnNumber)) => (Some(OWN_NUMBER), State::HolderPrompt),
                    Err(_) => (Some(NOT_ACCEPTED), State::HolderPrompt),
                }
            }
        };
        let screen = match state {
            State::Desk => DESK.to_owned(),
            State::Status => status(write, oracle)?,
            State::DefaultMinimumBuy => minimum_prompt(write)?,
            State::Backups => backups(write)?,
            State::KeyPrompt => KEY_PROMPT.to_owned(),
            State::HolderPrompt => HOLDER_PROMPT.to_owned(),
            State::HowToMakeABackupKey => HOW_TO_MAKE_A_BACKUP_KEY.to_owned(),
        };
        let reply = match above {
            Some(line) => format!("{line}\n{screen}"),
            None => screen,
        };
        Ok(Some((Self(state), reply)))
    }

    pub(super) fn stored(&self) -> String {
        let named = NAMES.iter().find(|(state, _)| *state == self.0);
        named.expect("NAMES lists every screen").1.to_owned()
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let named = NAMES.iter().find(|(_, name)| *name == stored);
        named.map(|(state, _)| Self(*state))
    }
}

fn status(
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<String, Error> {
    let spot = oracle
        .spot(write)?
        .map_or_else(|| NO_SPOT.to_owned(), spot_line);
    let status = Status::of(&write.lots()?);
    Ok(format!(
        "{spot}\n\
         Saleable sats: {}\n\
         Open sales: {}\n\
         Reserved fiat: {}\n\
         Purchase cost left: {}\n\
         0. Go back",
        status.saleable_sats,
        status.open_sales,
        Rupees(status.reserved_fiat),
        Rupees(status.purchase_cost_left),
    ))
}

/// P2 confirms `text` at the default minimum buy prompt: Desk once it is set, else the prompt
/// again with why on the lines above it.
fn confirm_minimum(
    text: &str,
    write: &mut Write<'_>,
    now: Time,
) -> Result<(Screen, String), Error> {
    let minimum = number(text).map(|fiat| DefaultMinimumBuy::try_from(Fiat::from(fiat)));
    let refused = match minimum {
        None => NOT_ACCEPTED.to_owned(),
        Some(Err(why)) => not_a_minimum(why),
        Some(Ok(minimum)) => match set_default_minimum_buy(write, minimum, now)? {
            Ok(()) => return Ok((Screen(State::Desk), format!("{MINIMUM_SET}\n{DESK}"))),
            Err(still) => still_for_sale(&still),
        },
    };
    let prompt = minimum_prompt(write)?;
    Ok((
        Screen(State::DefaultMinimumBuy),
        format!("{refused}\n{prompt}"),
    ))
}

/// The prompt shows the default minimum buy as of this write.
fn minimum_prompt(write: &Write<'_>) -> Result<String, Error> {
    let minimum = write.default_minimum_buy()?;
    Ok(format!(
        "Default minimum buy: {}\n\
         Enter the default minimum buy, like 2,500.\n\
         0. Go back",
        Rupees(minimum.get())
    ))
}

fn not_a_minimum(why: NotADefaultMinimumBuy) -> String {
    match why {
        NotADefaultMinimumBuy::BelowLeast(least) => {
            format!("The default minimum buy is at least {}.", Rupees(least))
        }
        NotADefaultMinimumBuy::AboveMaximumBuy(most) => above_maximum_buy(most),
    }
}

/// One line for each of `still`, in its order.
fn still_for_sale(still: &[StillForSale]) -> String {
    let line = |still: &StillForSale| match still {
        StillForSale::OpenSale => "There is an open sale.",
        StillForSale::Offer => "An offer has not been accepted and has not expired.",
        StillForSale::OfferedLot => "A lot is offered.",
        StillForSale::OpenLot => "A lot is open.",
    };
    let lines: Vec<_> = still.iter().map(line).collect();
    lines.join("\n")
}

/// Backups shows what P2 has set as of this write.
fn backups(write: &Write<'_>) -> Result<String, Error> {
    let settings = backup::settings(write)?;
    let not_set = || "not set".to_owned();
    let key = settings.key.map_or_else(not_set, |key| key.to_string());
    let holder = settings
        .holder
        .map_or_else(not_set, |holder| holder.to_string());
    Ok(format!(
        "Backup key: {key}\nBackup holder: {holder}\n{BACKUPS_ROWS}"
    ))
}
