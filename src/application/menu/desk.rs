use super::{
    GO_BACK, NOT_ACCEPTED, ScreenText, TO_BE_IMPLEMENTED, above_maximum_buy, number,
    percent_without_a_sign, spot_line, typed_signal_number,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::backup::{
    self, BackUpNow, BackupHolder, BackupKey, NotABackupKey, OwnNumber,
};
use crate::application::currency::examples;
use crate::application::{
    DefaultMinimumBuyOutcome, SpotSource, TurnedOff, UnconfirmedPayout, electrum, minimum_buy,
};
use crate::domain::lot::{PayoutKind, Time};
use crate::domain::minimum_buy::{Blocker, NotADefaultMinimumBuy};
use crate::domain::status::Status;
use crate::domain::{BasePremiumRange, NotABasePremiumRange, SignalNumber};
use crate::ports::{ElectrumRpc, PriceOracle};

const DESK: &str = "\
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
0. Go back";

const PHONE: &str = "\
1. Analytics export
2. Update signal-cli
3. Info
4. Electrum on or off
0. Go back";

const ELECTRUM_ROWS: &str = "\
1. Turn on
2. Turn off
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
It prints the public key, which starts with age1. Enter that at Backups 1. Keep backup-key.txt off this phone. It holds the secret key that opens each backup.";

const KEY_PROMPT: &str = "Enter the backup key, the age public key that starts with age1.";

const HOLDER_PROMPT: &str = "Enter the backup holder's Signal number, with the country code.";

const NO_SPOT: &str = "There is no spot now.";

pub(super) const MINIMUM_BUY_SET: &str = "Default minimum buy set.";
const BASE_PREMIUM_RANGE_SET: &str = "Base premium range set.";
const SECRET_KEY: &str = "That is a secret key. Delete that message, and make a new key pair.";
const OWN_NUMBER: &str = "The backup holder must be another number.";
const KEY_SET: &str = "Backup key set. Keep its secret key off this phone, and check it by opening a backup with age on another device.";
const HOLDER_SET: &str = "Backup holder set. Turn off disappearing messages in that chat.";
const BACKING_UP: &str = "Backing up now.";
const ELECTRUM_IS_ON: &str = "Electrum is on.";
const ELECTRUM_DID_NOT_ANSWER: &str =
    "Electrum is on, but it did not answer. Start it, then load and unlock the wallet.";
const ELECTRUM_IS_OFF: &str = "Electrum is off.";
const NOT_CONFIRMED: &str = "Electrum is off. These payouts are not confirmed:";
const SPEND_NOTHING_BY_HAND: &str = "Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.";
const CANNOT_TELL: &str = "\
Electrum is off. It did not answer, so BB cannot tell which payouts are confirmed.
Before you spend from the inventory wallet by hand, check in Electrum that each payout BB sent is confirmed. One that Electrum does not show is not confirmed. BB broadcasts a payout again only while Electrum is on.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Desk,
    Status,
    MinimumBuyPrompt,
    Backups,
    KeyPrompt,
    HolderPrompt,
    HowToMakeABackupKey,
    BasePremiumRangePrompt,
    Phone,
    Electrum,
}

/// Each screen with the name BB stores it by.
const NAMES: [(State, &str); 10] = [
    (State::Desk, "Desk"),
    (State::Status, "Status"),
    (State::MinimumBuyPrompt, "Default minimum buy"),
    (State::Backups, "Backups"),
    (State::KeyPrompt, "Backup key"),
    (State::HolderPrompt, "Backup holder"),
    (State::HowToMakeABackupKey, "How to make a backup key"),
    (State::BasePremiumRangePrompt, "Base premium range"),
    (State::Phone, "Phone"),
    (State::Electrum, "Electrum on or off"),
];

impl State {
    fn show(
        self,
        write: &mut Write<'_>,
        oracle: SpotSource<'_, impl PriceOracle>,
    ) -> Result<ScreenText, Error> {
        Ok(match self {
            Self::Desk => ScreenText::new("", DESK),
            Self::Status => status(write, oracle)?,
            Self::MinimumBuyPrompt => ScreenText::new(minimum_buy_prompt(write)?, GO_BACK),
            Self::Phone => ScreenText::new("", PHONE),
            Self::Electrum => {
                let on_or_off = if write.electrum_plugin_is_on()? {
                    "on"
                } else {
                    "off"
                };
                ScreenText::new(format!("Electrum: {on_or_off}"), ELECTRUM_ROWS)
            }
            Self::Backups => backups(write)?,
            Self::KeyPrompt => ScreenText::new(KEY_PROMPT, GO_BACK),
            Self::HolderPrompt => ScreenText::new(HOLDER_PROMPT, GO_BACK),
            Self::HowToMakeABackupKey => ScreenText::new(HOW_TO_MAKE_A_BACKUP_KEY, GO_BACK),
            Self::BasePremiumRangePrompt => {
                let range = write.base_premium_range()?;
                let above = format!(
                    "Base premium range: {range}\n\
                     Enter the lowest and the highest base premium, like 1 to 5."
                );
                ScreenText::new(above, GO_BACK)
            }
        })
    }
}

#[derive(Debug)]
pub(super) struct Screen(State);

pub(super) fn open() -> (Screen, ScreenText) {
    (Screen(State::Desk), ScreenText::new("", DESK))
}

impl Screen {
    /// `None` is Back from Desk to the P2 main menu.
    pub(super) fn answer(
        self,
        text: &str,
        own: &SignalNumber,
        write: &mut Write<'_>,
        oracle: SpotSource<'_, impl PriceOracle>,
        daemon: &impl ElectrumRpc,
    ) -> Result<Option<(Self, ScreenText)>, Error> {
        let (above, state) = match (self.0, text) {
            (State::Desk, "0") => return Ok(None),
            (State::Desk, "3") => (Some(TO_BE_IMPLEMENTED.to_owned()), State::Desk),
            (
                State::Status
                | State::MinimumBuyPrompt
                | State::BasePremiumRangePrompt
                | State::Phone,
                "0",
            ) => (None, State::Desk),
            (State::Phone, "1" | "2" | "3") => (Some(TO_BE_IMPLEMENTED.to_owned()), State::Phone),
            (State::Electrum, "1") => {
                let answers = electrum::turn_on(write, daemon)?;
                let turned_on = if answers {
                    ELECTRUM_IS_ON
                } else {
                    ELECTRUM_DID_NOT_ANSWER
                };
                (Some(turned_on.to_owned()), State::Electrum)
            }
            (State::Electrum, "2") => {
                let turned_off = electrum::turn_off(write, daemon)?;
                (Some(turned_off_lines(&turned_off)), State::Electrum)
            }
            (State::Desk, "4") | (State::Electrum, "0") => (None, State::Phone),
            (State::Phone, "4") | (State::Electrum, _) => (None, State::Electrum),
            (State::Phone, _) => (None, State::Phone),
            (State::Desk, "1") | (State::Status, _) => (None, State::Status),
            (State::Desk, "2") => (None, State::MinimumBuyPrompt),
            (State::MinimumBuyPrompt, _) => match set_minimum_buy(text, write, oracle.now)? {
                Err(rejected) => (Some(rejected), State::MinimumBuyPrompt),
                Ok(()) => (Some(MINIMUM_BUY_SET.to_owned()), State::Desk),
            },
            (State::Desk, "6") => (None, State::BasePremiumRangePrompt),
            (State::BasePremiumRangePrompt, _) => {
                match set_base_premium_range(text, write, oracle.now)? {
                    Err(rejected) => (Some(rejected), State::BasePremiumRangePrompt),
                    Ok(()) => (Some(BASE_PREMIUM_RANGE_SET.to_owned()), State::Desk),
                }
            }
            (State::Desk, "5")
            | (State::KeyPrompt | State::HolderPrompt | State::HowToMakeABackupKey, "0") => {
                (None, State::Backups)
            }
            (State::Desk, _) | (State::Backups, "0") => (None, State::Desk),
            (State::Backups, "1") => (None, State::KeyPrompt),
            (State::Backups, "2") => (None, State::HolderPrompt),
            (State::Backups, "3") => match backup::back_up_now(write)? {
                BackUpNow::Due => (Some(BACKING_UP.to_owned()), State::Backups),
                BackUpNow::Reminder(reminder) => (Some(reminder.text().to_owned()), State::Backups),
            },
            (State::Backups, "4") | (State::HowToMakeABackupKey, _) => {
                (None, State::HowToMakeABackupKey)
            }
            (State::Backups, _) => (None, State::Backups),
            (State::KeyPrompt, _) if text.contains("AGE-SECRET-KEY-") => {
                (Some(SECRET_KEY.to_owned()), State::KeyPrompt)
            }
            (State::KeyPrompt, _) => match text.parse::<BackupKey>() {
                Ok(key) => {
                    backup::set_key(write, &key)?;
                    (Some(KEY_SET.to_owned()), State::Backups)
                }
                Err(NotABackupKey) => (Some(NOT_ACCEPTED.to_owned()), State::KeyPrompt),
            },
            (State::HolderPrompt, _) => {
                let number = typed_signal_number(text).parse();
                match number.map(|number| BackupHolder::new(number, own)) {
                    Ok(Ok(holder)) => {
                        backup::set_holder(write, &holder)?;
                        (Some(HOLDER_SET.to_owned()), State::Backups)
                    }
                    Ok(Err(OwnNumber)) => (Some(OWN_NUMBER.to_owned()), State::HolderPrompt),
                    Err(_) => (Some(NOT_ACCEPTED.to_owned()), State::HolderPrompt),
                }
            }
        };
        let screen = state.show(write, oracle)?;
        let reply = match above {
            Some(line) => screen.below(&line),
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

pub(super) fn minimum_buy_prompt(write: &Write<'_>) -> Result<String, Error> {
    let like = examples(write.desk_currency()?).default_minimum_buy;
    Ok(format!("Enter the default minimum buy, like {like}."))
}

pub(super) fn set_minimum_buy(
    text: &str,
    write: &mut Write<'_>,
    now: Time,
) -> Result<Result<(), String>, Error> {
    let Some(fiat) = number(text) else {
        return Ok(Err(NOT_ACCEPTED.to_owned()));
    };
    let currency = write.desk_currency()?;
    let rejected = match minimum_buy::set_default(write, fiat.into(), now)? {
        DefaultMinimumBuyOutcome::Replaced => return Ok(Ok(())),
        DefaultMinimumBuyOutcome::OutOfRange(NotADefaultMinimumBuy::BelowLowest(lowest)) => {
            let lowest = currency.show(lowest);
            format!("That is below the lowest default minimum buy of {lowest}.")
        }
        DefaultMinimumBuyOutcome::OutOfRange(NotADefaultMinimumBuy::AboveMaximumBuy(most)) => {
            above_maximum_buy(most, currency)
        }
        DefaultMinimumBuyOutcome::Blocked(blockers) => {
            let lines: Vec<_> = blockers.into_iter().map(blocker_line).collect();
            lines.join("\n")
        }
    };
    Ok(Err(rejected))
}

pub(super) fn set_base_premium_range(
    text: &str,
    write: &mut Write<'_>,
    now: Time,
) -> Result<Result<(), String>, Error> {
    Ok(match base_premium_range(text) {
        Some(Ok(range)) => {
            write.replace_base_premium_range(range, now)?;
            Ok(())
        }
        Some(Err(NotABasePremiumRange::OutsideTheLimits)) => {
            let limits = BasePremiumRange::widest();
            Err(format!("Base premiums go from {limits}."))
        }
        Some(Err(NotABasePremiumRange::LowestAboveHighest)) | None => Err(NOT_ACCEPTED.to_owned()),
    })
}

fn base_premium_range(text: &str) -> Option<Result<BasePremiumRange, NotABasePremiumRange>> {
    let text = text.to_ascii_lowercase();
    let (lowest, highest) = text.split_once('-').or_else(|| text.split_once("to"))?;
    let end = |end: &str| percent_without_a_sign(end.trim());
    Some(BasePremiumRange::new(end(lowest)?, end(highest)?))
}

const fn blocker_line(blocker: Blocker) -> &'static str {
    match blocker {
        Blocker::OpenSale => "There is an open sale.",
        Blocker::Offer => "An offer has not been accepted and has not expired.",
        Blocker::OfferedLot => "A lot is offered.",
        Blocker::OpenLot => "A lot is open.",
    }
}

fn status(
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<ScreenText, Error> {
    let currency = write.desk_currency()?;
    let spot = oracle.spot(write)?;
    let spot = spot.map_or_else(|| NO_SPOT.to_owned(), |spot| spot_line(spot, currency));
    let status = Status::of(&write.lots()?);
    let above = format!(
        "{spot}\n\
         Saleable sats: {}\n\
         Open sales: {}\n\
         Reserved fiat: {}\n\
         Purchase cost left: {}",
        status.saleable_sats,
        status.open_sales,
        currency.show(status.reserved_fiat),
        currency.show(status.purchase_cost_left),
    );
    Ok(ScreenText::new(above, GO_BACK))
}

fn turned_off_lines(turned_off: &TurnedOff) -> String {
    let payouts = match turned_off {
        TurnedOff::CannotTell => return CANNOT_TELL.to_owned(),
        TurnedOff::NotConfirmed(payouts) if payouts.is_empty() => {
            return ELECTRUM_IS_OFF.to_owned();
        }
        TurnedOff::NotConfirmed(payouts) => payouts,
    };
    let payouts = payouts.iter().map(|UnconfirmedPayout { lot, kind, sats }| {
        let payout = match kind {
            PayoutKind::Batch => "payout batch",
            PayoutKind::CustodyReserve => "custody-reserve payout",
        };
        format!("Lot {} — {payout} of {sats} sats", lot.0)
    });
    let payouts = payouts.collect::<Vec<_>>().join("\n");
    format!("{NOT_CONFIRMED}\n{payouts}\n{SPEND_NOTHING_BY_HAND}")
}

/// Backups shows what P2 has set as of this write.
fn backups(write: &Write<'_>) -> Result<ScreenText, Error> {
    let settings = backup::settings(write)?;
    let not_set = || "not set".to_owned();
    let key = settings.key.map_or_else(not_set, |key| key.to_string());
    let holder = settings
        .holder
        .map_or_else(not_set, |holder| holder.to_string());
    let above = format!("Backup key: {key}\nBackup holder: {holder}");
    Ok(ScreenText::new(above, BACKUPS_ROWS))
}
