use serde_json::{Map, Value, json};

use super::{NOT_ACCEPTED, number, to_be_implemented};
use crate::adapters::sqlite::{Error, Write};
use crate::application::add_p1;
use crate::domain::lot::CustodyMode;
use crate::domain::money::{Fiat, Percent, Rupees};
use crate::domain::{BasePremium, DefaultTradeAmount, NotADefaultTradeAmount, P1, SignalNumber};

const ROWS: &str = "\
1. Add
2. Open a friend
3. Announce
0. Go back";

const CUSTODY_MODE_MENU: &str = "\
6/7 Choose the custody mode.
1. Custody (You hold sats on their behalf)
2. Self-custody (You send to their wallet)
0. Go back";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    Friends,
    Add(Box<Step>),
}

#[derive(Debug)]
struct Names {
    signal_number: SignalNumber,
    display_name: String,
    nickname: String,
}

#[derive(Debug)]
struct Profile {
    names: Names,
    base_premium: BasePremium,
}

#[derive(Debug)]
struct Terms {
    profile: Profile,
    default_trade_amount: DefaultTradeAmount,
}

/// Each step holds the values entered before it.
#[derive(Debug)]
enum Step {
    SignalNumber,
    DisplayName(SignalNumber),
    Nickname(SignalNumber, String),
    BasePremium(Names),
    DefaultTradeAmount(Profile),
    CustodyMode(Terms),
    Confirm(Terms, CustodyMode),
}

enum Next {
    Friends,
    Step(Step),
    /// A prompt rejected the value, with the line above its repeat.
    Rejected(Step, String),
    Add(P1),
}

pub(super) fn open() -> (Screen, String) {
    (Screen(State::Friends), ROWS.to_owned())
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        write: &mut Write<'_>,
    ) -> Result<Option<(Self, String)>, Error> {
        let (above, state) = match (self.0, text) {
            (State::Friends, "0") => return Ok(None),
            (State::Friends, "1") => (None, State::Add(Box::new(Step::SignalNumber))),
            (State::Friends, "2" | "3") => {
                return Ok(Some((Self(State::Friends), to_be_implemented(ROWS))));
            }
            (State::Friends, _) => (None, State::Friends),
            (State::Add(step), _) => match step.answer(text, write)? {
                Next::Friends => (None, State::Friends),
                Next::Step(step) => (None, State::Add(Box::new(step))),
                Next::Rejected(step, line) => (Some(line), State::Add(Box::new(step))),
                Next::Add(p1) => match add_p1(write, &p1)? {
                    Some(_) => (Some(format!("{} added.", p1.nickname)), State::Friends),
                    None => (
                        Some(ALREADY_A_FRIEND.to_owned()),
                        State::Add(Box::new(Step::SignalNumber)),
                    ),
                },
            },
        };
        let screen = match &state {
            State::Friends => ROWS.to_owned(),
            State::Add(step) => step.show(),
        };
        let reply = match above {
            Some(line) => format!("{line}\n{screen}"),
            None => screen,
        };
        Ok(Some((Self(state), reply)))
    }

    pub(super) fn stored(&self) -> String {
        match &self.0 {
            State::Friends => "Friends".to_owned(),
            State::Add(step) => step.stored(),
        }
    }

    pub(super) fn from_stored(stored: &str) -> Option<Self> {
        let state = match stored {
            "Friends" => State::Friends,
            _ => State::Add(Box::new(Step::from_stored(stored)?)),
        };
        Some(Self(state))
    }
}

impl Step {
    fn answer(self, text: &str, write: &Write<'_>) -> Result<Next, Error> {
        Ok(Next::Step(match (self, text) {
            (Self::SignalNumber, "0") => return Ok(Next::Friends),
            (Self::SignalNumber, _) => match signal_number(text) {
                Ok(number) if write.p1_id(&number)?.is_some() => {
                    return Ok(Next::Rejected(
                        Self::SignalNumber,
                        ALREADY_A_FRIEND.to_owned(),
                    ));
                }
                Ok(number) => Self::DisplayName(number),
                Err(rejected) => return Ok(Next::Rejected(Self::SignalNumber, rejected)),
            },
            (Self::DisplayName(_), "0") => Self::SignalNumber,
            (step @ (Self::DisplayName(_) | Self::Nickname(..)), "") => {
                return Ok(Next::Rejected(step, NOT_ACCEPTED.to_owned()));
            }
            (Self::DisplayName(number), _) => Self::Nickname(number, text.to_owned()),
            (Self::Nickname(number, _), "0") => Self::DisplayName(number),
            (Self::Nickname(signal_number, display_name), _) => Self::BasePremium(Names {
                signal_number,
                display_name,
                nickname: text.to_owned(),
            }),
            (Self::BasePremium(names), "0") => {
                Self::Nickname(names.signal_number, names.display_name)
            }
            (Self::BasePremium(names), _) => match base_premium(text) {
                Some(base_premium) => Self::DefaultTradeAmount(Profile {
                    names,
                    base_premium,
                }),
                None => {
                    return Ok(Next::Rejected(
                        Self::BasePremium(names),
                        NOT_ACCEPTED.to_owned(),
                    ));
                }
            },
            (Self::DefaultTradeAmount(profile), "0") => Self::BasePremium(profile.names),
            (Self::DefaultTradeAmount(profile), _) => match default_trade_amount(text) {
                Ok(default_trade_amount) => Self::CustodyMode(Terms {
                    profile,
                    default_trade_amount,
                }),
                Err(rejected) => {
                    return Ok(Next::Rejected(Self::DefaultTradeAmount(profile), rejected));
                }
            },
            (Self::CustodyMode(terms), "0") => Self::DefaultTradeAmount(terms.profile),
            (Self::CustodyMode(terms), "1") => Self::Confirm(terms, CustodyMode::Custody),
            (Self::CustodyMode(terms), "2") => Self::Confirm(terms, CustodyMode::SelfCustody),
            (Self::Confirm(terms, _), "0") => Self::CustodyMode(terms),
            (Self::Confirm(terms, custody_mode), "1") => {
                return Ok(Next::Add(p1(terms, custody_mode)));
            }
            (step @ (Self::CustodyMode(_) | Self::Confirm(..)), _) => step,
        }))
    }

    fn show(&self) -> String {
        let prompt = match self {
            Self::SignalNumber => "1/7 Enter the Signal number, with the country code.",
            Self::DisplayName(_) => "2/7 Enter the display name. They see this name.",
            Self::Nickname(..) => "3/7 Enter the nickname. Only you see this name.",
            Self::BasePremium(_) => "4/7 Enter the base premium, from 1% to 5%, like 3%.",
            Self::DefaultTradeAmount(_) => "5/7 Enter the default trade amount, like 10,000.",
            Self::CustodyMode(_) => return CUSTODY_MODE_MENU.to_owned(),
            Self::Confirm(terms, custody_mode) => return confirm(terms, *custody_mode),
        };
        format!("{prompt}\n0. Go back")
    }

    fn stored(&self) -> String {
        let names = |names: &Names| {
            json!({
                "signal_number": names.signal_number.as_str(),
                "display_name": names.display_name,
                "nickname": names.nickname,
            })
        };
        let profile = |profile: &Profile| {
            let mut entered = names(&profile.names);
            entered["base_premium"] = json!(profile.base_premium.get().to_string());
            entered
        };
        let terms = |terms: &Terms| {
            let mut entered = profile(&terms.profile);
            entered["default_trade_amount"] = json!(terms.default_trade_amount.get().get());
            entered
        };
        let (name, mut stored) = match self {
            Self::SignalNumber => ("signal number", json!({})),
            Self::DisplayName(number) => {
                ("display name", json!({ "signal_number": number.as_str() }))
            }
            Self::Nickname(number, display_name) => {
                let entered = json!({
                    "signal_number": number.as_str(),
                    "display_name": display_name,
                });
                ("nickname", entered)
            }
            Self::BasePremium(entered) => ("base premium", names(entered)),
            Self::DefaultTradeAmount(entered) => ("default trade amount", profile(entered)),
            Self::CustodyMode(entered) => ("custody mode", terms(entered)),
            Self::Confirm(entered, custody_mode) => {
                let mut entered = terms(entered);
                entered["custody_mode"] = json!(custody_mode.to_string());
                ("confirm", entered)
            }
        };
        stored["screen"] = json!(format!("Add: {name}"));
        stored.to_string()
    }

    fn from_stored(stored: &str) -> Option<Self> {
        let row: Map<String, Value> = serde_json::from_str(stored).ok()?;
        let text = |key: &str| Some(row.get(key)?.as_str()?.to_owned());
        let signal_number = || text("signal_number")?.parse().ok();
        let names = || {
            Some(Names {
                signal_number: signal_number()?,
                display_name: text("display_name")?,
                nickname: text("nickname")?,
            })
        };
        let profile = || {
            Some(Profile {
                names: names()?,
                base_premium: base_premium(&text("base_premium")?)?,
            })
        };
        let terms = || {
            let amount = Fiat::from(row.get("default_trade_amount")?.as_u64()?);
            Some(Terms {
                profile: profile()?,
                default_trade_amount: amount.try_into().ok()?,
            })
        };
        Some(match text("screen")?.strip_prefix("Add: ")? {
            "signal number" => Self::SignalNumber,
            "display name" => Self::DisplayName(signal_number()?),
            "nickname" => Self::Nickname(signal_number()?, text("display_name")?),
            "base premium" => Self::BasePremium(names()?),
            "default trade amount" => Self::DefaultTradeAmount(profile()?),
            "custody mode" => Self::CustodyMode(terms()?),
            "confirm" => Self::Confirm(terms()?, text("custody_mode")?.parse().ok()?),
            _ => return None,
        })
    }
}

const ALREADY_A_FRIEND: &str = "That Signal number is already a friend.";

fn signal_number(text: &str) -> Result<SignalNumber, String> {
    if let Some(rest) = text.strip_prefix("+91")
        && !(rest.len() == 10 && rest.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("A +91 number has 10 digits after +91.".to_owned());
    }
    text.parse().ok().ok_or_else(|| NOT_ACCEPTED.to_owned())
}

fn base_premium(text: &str) -> Option<BasePremium> {
    text.parse::<Percent>().ok()?.try_into().ok()
}

fn default_trade_amount(text: &str) -> Result<DefaultTradeAmount, String> {
    let fiat = Fiat::from(number(text).ok_or_else(|| NOT_ACCEPTED.to_owned())?);
    fiat.try_into().map_err(|why| match why {
        NotADefaultTradeAmount::BelowDefaultMinimumBuy(least) => {
            format!(
                "That is below the default minimum buy of {}.",
                Rupees(least)
            )
        }
        NotADefaultTradeAmount::AboveMaximumBuy(most) => {
            format!("That is above the maximum buy of {}.", Rupees(most))
        }
    })
}

fn p1(terms: Terms, custody_mode: CustodyMode) -> P1 {
    let Profile {
        names,
        base_premium,
    } = terms.profile;
    P1 {
        signal_number: names.signal_number,
        display_name: names.display_name,
        nickname: names.nickname,
        base_premium,
        default_trade_amount: terms.default_trade_amount,
        custody_mode,
    }
}

fn confirm(terms: &Terms, custody_mode: CustodyMode) -> String {
    let Profile {
        names,
        base_premium,
    } = &terms.profile;
    format!(
        "7/7 Confirm this friend.\n\
         Signal number: {}\n\
         Display name: {}\n\
         Nickname: {}\n\
         Base premium: {}\n\
         Default trade amount: {}\n\
         Custody mode: {custody_mode}\n\
         1. Confirm\n\
         0. Go back",
        names.signal_number,
        names.display_name,
        names.nickname,
        base_premium.get(),
        Rupees(terms.default_trade_amount.get()),
    )
}
