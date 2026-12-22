mod announce;

use serde_json::{Map, Value, json};

use super::{
    CONFIRM_ROWS, GO_BACK, NOT_ACCEPTED, ScreenText, TO_BE_IMPLEMENTED, YES_OR_NO_ROWS,
    above_maximum_buy, below_default_minimum_buy, number, percent_without_a_sign, row,
    typed_signal_number,
};
use crate::adapters::sqlite::{Error, Write};
use crate::application::currency::examples;
use crate::application::{
    Deactivation, add_p1, counted_friends, deactivate_p1, nickname_taken, recipients,
};
use crate::domain::currency::Currency;
use crate::domain::lot::{CustodyMode, Time};
use crate::domain::minimum_buy::DefaultMinimumBuy;
use crate::domain::money::{Fiat, Percent};
use crate::domain::{
    BasePremium, BasePremiumRange, DefaultTradeAmount, File, Introduction, NotADefaultTradeAmount,
    P1, P1Id, P1Setting, ReferralShare, SignalNumber,
};

const ROWS: &str = "\
1. Add
2. Open a friend
3. Announce
0. Go back";

const FRIEND_ROWS: &str = "\
1. Default trade amount
2. Deactivate
3. SIP
4. Base premium";

const CUSTODY_MODE_ROWS: &str = "\
1. Custody (You hold sats on their behalf)
2. Self-custody (You send to their wallet)
0. Go back";

#[derive(Debug)]
pub(super) struct Screen(State);

#[derive(Debug)]
enum State {
    Friends,
    OpenAFriend,
    Friend(P1Id),
    Deactivate(P1Id),
    Prompt(P1Id, Prompt),
    Add(Box<Step>),
    Announce(announce::Step),
}

/// A friend's screen row that prompts for one value of that P1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prompt {
    DefaultTradeAmount,
    BasePremium,
}

/// Each prompt with its row's name. BB stores the prompt by that name, and its set line repeats it.
const NAMES: [(Prompt, &str); 2] = [
    (Prompt::DefaultTradeAmount, "Default trade amount"),
    (Prompt::BasePremium, "Base premium"),
];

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

/// A row of the friend list.
#[derive(Clone, Debug)]
struct Friend {
    signal_number: SignalNumber,
    nickname: String,
}

/// An introduction with the referring P1's nickname, which the confirm shows.
#[derive(Debug)]
struct Introduced {
    referring_p1: Friend,
    referral_share: ReferralShare,
}

#[derive(Debug)]
struct Terms {
    profile: Profile,
    introduction: Option<Introduced>,
    default_trade_amount: DefaultTradeAmount,
}

/// Each step holds the values entered before it.
#[derive(Debug)]
enum Step {
    SignalNumber,
    DisplayName(SignalNumber),
    Nickname(SignalNumber, String),
    BasePremium(Names),
    IntroductionMenu(Profile),
    FriendList(Profile, Vec<Friend>),
    ReferralShare(Profile, Friend),
    DefaultTradeAmount(Profile, Option<Introduced>),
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

pub(super) fn open(write: &Write<'_>) -> Result<(Screen, ScreenText), Error> {
    Ok((Screen(State::Friends), friends(write)?))
}

/// How many P1s are not deactivated.
pub(super) fn count(write: &Write<'_>) -> Result<usize, Error> {
    Ok(recipients(write)?.len())
}

fn friends(write: &Write<'_>) -> Result<ScreenText, Error> {
    let total = format!("Total friends: {}", count(write)?);
    Ok(ScreenText::new(total, ROWS))
}

impl Screen {
    pub(super) fn answer(
        self,
        text: &str,
        files: &[File],
        write: &mut Write<'_>,
        now: Time,
    ) -> Result<Option<(Self, ScreenText)>, Error> {
        let to_be_implemented = || Some(TO_BE_IMPLEMENTED.to_owned());
        let (above, state) = match (self.0, text) {
            (State::Friends, "0") => return Ok(None),
            (State::Friends, "1") => (None, State::Add(Box::new(Step::SignalNumber))),
            (State::Friends, "2") if write.p1s()?.is_empty() => (
                Some("There is no friend to open.".to_owned()),
                State::Friends,
            ),
            (State::Friends, "2") | (State::Friend(_), "0") => (None, State::OpenAFriend),
            (State::Friends, "3") => (None, State::Announce(announce::Step::Announcement)),
            (State::OpenAFriend, "0") => (None, State::Friends),
            (State::OpenAFriend, _) => match row(&write.p1s()?, text) {
                Some((id, _)) => (None, State::Friend(*id)),
                None => (None, State::OpenAFriend),
            },
            (State::Friend(id), "1") => open_prompt(write, id, Prompt::DefaultTradeAmount)?,
            (State::Friend(id), "3") => (to_be_implemented(), State::Friend(id)),
            (State::Friend(id), "4") => open_prompt(write, id, Prompt::BasePremium)?,
            (State::Friend(id), "2") => match friend(write, id)? {
                Some(p1) if p1.deactivated => (
                    Some(format!("{} is already deactivated.", p1.nickname)),
                    State::Friend(id),
                ),
                _ => (None, State::Deactivate(id)),
            },
            (State::Friend(id), "5") if friend(write, id)?.as_ref().is_some_and(is_a_p1c) => {
                (to_be_implemented(), State::Friend(id))
            }
            (State::Deactivate(id) | State::Prompt(id, _), "0") => (None, State::Friend(id)),
            (State::Deactivate(id), "1") => match friend(write, id)? {
                Some(p1) => {
                    let line = match deactivate_p1(write, id, &p1.signal_number, now)? {
                        Deactivation::Deactivated => format!("{} deactivated.", p1.nickname),
                        Deactivation::HasOpenSale => {
                            format!("{} has an open sale and stays active.", p1.nickname)
                        }
                    };
                    (Some(line), State::Friend(id))
                }
                None => (None, State::OpenAFriend),
            },
            (State::Prompt(id, prompt), _) => {
                let minimum = write.default_minimum_buy()?;
                match prompt.parse(text, minimum, write.base_premium_range()?) {
                    Ok(setting) => {
                        write.set_p1(id, setting, now)?;
                        let set = format!("{} set.", prompt.name());
                        (Some(set), State::Friend(id))
                    }
                    Err(line) => (Some(line), State::Prompt(id, prompt)),
                }
            }
            (state @ (State::Friends | State::Friend(_) | State::Deactivate(_)), _) => {
                (None, state)
            }
            (State::Announce(step), _) => match step.answer(text, files) {
                announce::Next::Friends => (None, State::Friends),
                announce::Next::Step(step) => (None, State::Announce(step)),
                announce::Next::Rejected(step) => {
                    (Some(NOT_ACCEPTED.to_owned()), State::Announce(step))
                }
                announce::Next::Announce(announcement, file) => {
                    let line = match crate::application::announce(
                        write,
                        &announcement,
                        file.as_ref(),
                        now,
                    )? {
                        0 => "There is no friend to announce to.".to_owned(),
                        count => format!(
                            "Sending to {}. The result comes when the last one is done.",
                            counted_friends(count)
                        ),
                    };
                    (Some(line), State::Friends)
                }
            },
            (State::Add(step), _) => match step.answer(text, write)? {
                Next::Friends => (None, State::Friends),
                Next::Step(step) => (None, State::Add(Box::new(step))),
                Next::Rejected(step, line) => (Some(line), State::Add(Box::new(step))),
                Next::Add(p1) => match add_p1(write, &p1, now)? {
                    Some(_) => (Some(format!("{} added.", p1.nickname)), State::Friends),
                    None => (
                        Some(ALREADY_A_FRIEND.to_owned()),
                        State::Add(Box::new(Step::SignalNumber)),
                    ),
                },
            },
        };
        let (state, screen) = show(state, write)?;
        let reply = match above {
            Some(line) => screen.below(&line),
            None => screen,
        };
        Ok(Some((Self(state), reply)))
    }

    pub(super) fn stored(&self) -> String {
        match &self.0 {
            State::Friends => "Friends".to_owned(),
            State::OpenAFriend => "Open a friend".to_owned(),
            State::Friend(id) => format!("Friend {}", id.0),
            State::Deactivate(id) => format!("Deactivate {}", id.0),
            State::Prompt(id, prompt) => format!("{} {}", prompt.name(), id.0),
            State::Add(step) => step.stored(),
            State::Announce(step) => step.stored(),
        }
    }

    /// `currency` is the desk currency of the default trade amount a stored step holds.
    pub(super) fn from_stored(stored: &str, currency: Currency) -> Option<Self> {
        let id = |id: &str| Some(P1Id(id.parse().ok()?));
        let state = match stored {
            "Friends" => State::Friends,
            "Open a friend" => State::OpenAFriend,
            _ if let Some(friend) = stored.strip_prefix("Friend ") => State::Friend(id(friend)?),
            _ if let Some(p1) = stored.strip_prefix("Deactivate ") => State::Deactivate(id(p1)?),
            _ if let Some((name, p1)) = stored.rsplit_once(' ')
                && let Some(prompt) = Prompt::named(name) =>
            {
                State::Prompt(id(p1)?, prompt)
            }
            _ if let Some(step) = announce::Step::from_stored(stored) => State::Announce(step),
            _ => State::Add(Box::new(Step::from_stored(stored, currency)?)),
        };
        Some(Self(state))
    }
}

fn show(state: State, write: &Write<'_>) -> Result<(State, ScreenText), Error> {
    let currency = write.desk_currency()?;
    let screen = match &state {
        State::Friends => friends(write)?,
        State::OpenAFriend => open_a_friend(&write.p1s()?),
        State::Friend(id) => match friend(write, *id)? {
            Some(p1) => friend_screen(&p1, currency),
            None => return show(State::OpenAFriend, write),
        },
        State::Deactivate(id) => match friend(write, *id)? {
            Some(p1) => ScreenText::new(format!("Deactivate {}?", p1.nickname), CONFIRM_ROWS),
            None => return show(State::OpenAFriend, write),
        },
        State::Prompt(_, prompt) => {
            ScreenText::new(prompt.text(currency, write.base_premium_range()?), GO_BACK)
        }
        State::Add(step) => step.show(currency, write.base_premium_range()?),
        State::Announce(step) => step.show(write)?,
    };
    Ok((state, screen))
}

fn open_prompt(
    write: &Write<'_>,
    id: P1Id,
    prompt: Prompt,
) -> Result<(Option<String>, State), Error> {
    Ok(match friend(write, id)? {
        Some(p1) if p1.deactivated => (
            Some(format!("{} is deactivated.", p1.nickname)),
            State::Friend(id),
        ),
        _ => (None, State::Prompt(id, prompt)),
    })
}

impl Prompt {
    fn name(self) -> &'static str {
        let named = NAMES.iter().find(|(prompt, _)| *prompt == self);
        named.expect("NAMES lists every prompt").1
    }

    fn named(name: &str) -> Option<Self> {
        let named = NAMES.iter().find(|(_, each)| *each == name);
        named.map(|(prompt, _)| *prompt)
    }

    /// Add shows it after its step number.
    fn text(self, currency: Currency, range: BasePremiumRange) -> String {
        match self {
            Self::DefaultTradeAmount => {
                let like = examples(currency).fiat_amount;
                format!("Enter the default trade amount, like {like}.")
            }
            Self::BasePremium => {
                let three = Percent::hundredths(300);
                let like = if range.contains(three) {
                    three
                } else {
                    range.lowest()
                };
                let [lowest, highest, like] =
                    [range.lowest(), range.highest(), like].map(without_a_percent_sign);
                format!(
                    "Enter the base premium as a number from {lowest} to {highest}, like {like}."
                )
            }
        }
    }

    /// The value `text` sets, or the line above the repeated prompt. Add's parsers, so both
    /// refuse alike.
    fn parse(
        self,
        text: &str,
        minimum: DefaultMinimumBuy,
        range: BasePremiumRange,
    ) -> Result<P1Setting, String> {
        match self {
            Self::DefaultTradeAmount => {
                default_trade_amount(text, minimum).map(P1Setting::DefaultTradeAmount)
            }
            Self::BasePremium => base_premium(text, range)
                .map(P1Setting::BasePremium)
                .ok_or_else(|| NOT_ACCEPTED.to_owned()),
        }
    }
}

fn friend(write: &Write<'_>, id: P1Id) -> Result<Option<P1>, Error> {
    let mut p1s = write.p1s()?.into_iter();
    Ok(p1s.find_map(|(each, p1)| (each == id).then_some(p1)))
}

const fn is_a_p1c(p1: &P1) -> bool {
    p1.introduction.is_some()
}

fn open_a_friend(p1s: &[(P1Id, P1)]) -> ScreenText {
    let rows = p1s.iter().zip(1..).map(|((_, p1), row)| {
        let referral_share = p1
            .introduction
            .as_ref()
            .map_or_else(String::new, |introduction| {
                format!(", referral share {}", introduction.referral_share.get())
            });
        let base_premium = p1.base_premium.get();
        let deactivated = if p1.deactivated { ", deactivated" } else { "" };
        format!(
            "{row}. {}, base premium {base_premium}{referral_share}{deactivated}\n",
            p1.nickname
        )
    });
    let rows = rows.collect::<String>() + GO_BACK;
    ScreenText::new("Choose the friend to open.", rows)
}

fn friend_screen(p1: &P1, currency: Currency) -> ScreenText {
    let referral_share = if is_a_p1c(p1) {
        "\n5. Referral share"
    } else {
        ""
    };
    let status = if p1.deactivated {
        "\nStatus: deactivated"
    } else {
        ""
    };
    let above = format!(
        "Nickname: {}\n\
         Display name: {}\n\
         Signal number: {}\n\
         Base premium: {}\n\
         Default trade amount: {}\n\
         Custody mode: {}{status}",
        p1.nickname,
        p1.display_name,
        p1.signal_number,
        p1.base_premium.get(),
        currency.show(p1.default_trade_amount.get()),
        p1.custody_mode,
    );
    ScreenText::new(above, format!("{FRIEND_ROWS}{referral_share}\n{GO_BACK}"))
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
            (step @ Self::Nickname(..), _) if nickname_taken(write, text)? => {
                return Ok(Next::Rejected(step, NICKNAME_TAKEN.to_owned()));
            }
            (Self::Nickname(signal_number, display_name), _) => Self::BasePremium(Names {
                signal_number,
                display_name,
                nickname: text.to_owned(),
            }),
            (Self::BasePremium(names), "0") => {
                Self::Nickname(names.signal_number, names.display_name)
            }
            (Self::BasePremium(names), _) => {
                match base_premium(text, write.base_premium_range()?) {
                    Some(base_premium) => Self::IntroductionMenu(Profile {
                        names,
                        base_premium,
                    }),
                    None => {
                        return Ok(Next::Rejected(
                            Self::BasePremium(names),
                            NOT_ACCEPTED.to_owned(),
                        ));
                    }
                }
            }
            (Self::IntroductionMenu(profile), "0") => Self::BasePremium(profile.names),
            (Self::IntroductionMenu(profile), "1") | (Self::ReferralShare(profile, _), "0") => {
                let friends = friend_list(write)?;
                if friends.is_empty() {
                    let line = "There is no friend to choose.".to_owned();
                    return Ok(Next::Rejected(Self::IntroductionMenu(profile), line));
                }
                Self::FriendList(profile, friends)
            }
            (Self::IntroductionMenu(profile), "2") => Self::DefaultTradeAmount(profile, None),
            (Self::IntroductionMenu(profile), _) | (Self::FriendList(profile, _), "0") => {
                Self::IntroductionMenu(profile)
            }
            (Self::FriendList(profile, friends), _) => match row(&friends, text).cloned() {
                Some(friend) => Self::ReferralShare(profile, friend),
                None => Self::FriendList(profile, friends),
            },
            (Self::ReferralShare(profile, referring_p1), _) => {
                let Some(referral_share) = referral_share(text) else {
                    let step = Self::ReferralShare(profile, referring_p1);
                    return Ok(Next::Rejected(step, NOT_ACCEPTED.to_owned()));
                };
                let introduction = Introduced {
                    referring_p1,
                    referral_share,
                };
                Self::DefaultTradeAmount(profile, Some(introduction))
            }
            (Self::DefaultTradeAmount(profile, introduction), "0") => match introduction {
                Some(introduction) => Self::ReferralShare(profile, introduction.referring_p1),
                None => Self::IntroductionMenu(profile),
            },
            (Self::DefaultTradeAmount(profile, introduction), _) => {
                match default_trade_amount(text, write.default_minimum_buy()?) {
                    Ok(default_trade_amount) => Self::CustodyMode(Terms {
                        profile,
                        introduction,
                        default_trade_amount,
                    }),
                    Err(rejected) => {
                        let step = Self::DefaultTradeAmount(profile, introduction);
                        return Ok(Next::Rejected(step, rejected));
                    }
                }
            }
            (Self::CustodyMode(terms), "0") => {
                Self::DefaultTradeAmount(terms.profile, terms.introduction)
            }
            (Self::CustodyMode(terms), "1") => Self::Confirm(terms, CustodyMode::Custody),
            (Self::CustodyMode(terms), "2") => Self::Confirm(terms, CustodyMode::SelfCustody),
            (Self::Confirm(terms, _), "0") => Self::CustodyMode(terms),
            (Self::Confirm(terms, custody_mode), "1") => {
                return Ok(Next::Add(p1(terms, custody_mode)));
            }
            (step @ (Self::CustodyMode(_) | Self::Confirm(..)), _) => step,
        }))
    }

    fn show(&self, currency: Currency, range: BasePremiumRange) -> ScreenText {
        let prompt = match self {
            Self::SignalNumber => {
                let like = examples(currency).signal_number;
                &format!("1/8 Enter the Signal number, with the country code, like {like}.")
            }
            Self::DisplayName(_) => "2/8 Enter the display name. They see this name.",
            Self::Nickname(..) => "3/8 Enter the nickname. Only you see this name.",
            Self::BasePremium(_) => &format!("4/8 {}", Prompt::BasePremium.text(currency, range)),
            Self::ReferralShare(..) => "5/8 Enter the referral share, from 0% to 100%, like 50%.",
            Self::DefaultTradeAmount(..) => {
                &format!("6/8 {}", Prompt::DefaultTradeAmount.text(currency, range))
            }
            Self::IntroductionMenu(profile) => {
                let ask = format!("5/8 Did anyone refer {}?", profile.names.nickname);
                return ScreenText::new(ask, YES_OR_NO_ROWS);
            }
            Self::FriendList(profile, friends) => {
                let rows = friends.iter().zip(1..);
                let rows = rows.map(|(friend, row)| format!("{row}. {}\n", friend.nickname));
                let rows = rows.collect::<String>() + GO_BACK;
                let ask = format!("5/8 Who referred {}?", profile.names.nickname);
                return ScreenText::new(ask, rows);
            }
            Self::CustodyMode(_) => {
                return ScreenText::new("7/8 Choose the custody mode.", CUSTODY_MODE_ROWS);
            }
            Self::Confirm(terms, custody_mode) => return confirm(terms, *custody_mode, currency),
        };
        ScreenText::new(prompt, GO_BACK)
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
        let friend = |friend: &Friend| {
            json!({
                "signal_number": friend.signal_number.as_str(),
                "nickname": friend.nickname,
            })
        };
        let introduced = |entered: &Profile, introduction: Option<&Introduced>| {
            let mut entered = profile(entered);
            if let Some(introduction) = introduction {
                entered["referring_p1"] = friend(&introduction.referring_p1);
                entered["referral_share"] = json!(introduction.referral_share.get().to_string());
            }
            entered
        };
        let terms = |terms: &Terms| {
            let mut entered = introduced(&terms.profile, terms.introduction.as_ref());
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
            Self::IntroductionMenu(entered) => ("introduction menu", profile(entered)),
            Self::FriendList(entered, friends) => {
                let mut entered = profile(entered);
                entered["friends"] = friends.iter().map(friend).collect();
                ("friend list", entered)
            }
            Self::ReferralShare(entered, referring_p1) => {
                let mut entered = profile(entered);
                entered["referring_p1"] = friend(referring_p1);
                ("referral share", entered)
            }
            Self::DefaultTradeAmount(entered, introduction) => (
                "default trade amount",
                introduced(entered, introduction.as_ref()),
            ),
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

    fn from_stored(stored: &str, currency: Currency) -> Option<Self> {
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
                base_premium: BasePremium::new(
                    text("base_premium")?.parse().ok()?,
                    BasePremiumRange::widest(),
                )
                .ok()?,
            })
        };
        let friend = |friend: &Value| {
            Some(Friend {
                signal_number: friend.get("signal_number")?.as_str()?.parse().ok()?,
                nickname: friend.get("nickname")?.as_str()?.to_owned(),
            })
        };
        let friends = || {
            row.get("friends")?
                .as_array()?
                .iter()
                .map(friend)
                .collect::<Option<_>>()
        };
        let introduction = || match row.get("referring_p1") {
            None => Some(None),
            Some(referring_p1) => Some(Some(Introduced {
                referring_p1: friend(referring_p1)?,
                referral_share: referral_share(&text("referral_share")?)?,
            })),
        };
        let terms = || {
            let amount = Fiat::from(row.get("default_trade_amount")?.as_u64()?);
            Some(Terms {
                profile: profile()?,
                introduction: introduction()?,
                default_trade_amount: DefaultTradeAmount::new(
                    amount,
                    DefaultMinimumBuy::lowest(currency),
                )
                .ok()?,
            })
        };
        Some(match text("screen")?.strip_prefix("Add: ")? {
            "signal number" => Self::SignalNumber,
            "display name" => Self::DisplayName(signal_number()?),
            "nickname" => Self::Nickname(signal_number()?, text("display_name")?),
            "base premium" => Self::BasePremium(names()?),
            "introduction menu" => Self::IntroductionMenu(profile()?),
            "friend list" => Self::FriendList(profile()?, friends()?),
            "referral share" => Self::ReferralShare(profile()?, friend(row.get("referring_p1")?)?),
            "default trade amount" => Self::DefaultTradeAmount(profile()?, introduction()?),
            "custody mode" => Self::CustodyMode(terms()?),
            "confirm" => Self::Confirm(terms()?, text("custody_mode")?.parse().ok()?),
            _ => return None,
        })
    }
}

const ALREADY_A_FRIEND: &str = "That Signal number is already a friend.";
const NICKNAME_TAKEN: &str = "That nickname is already taken.";

fn signal_number(text: &str) -> Result<SignalNumber, String> {
    let text = typed_signal_number(text);
    if let Some(rest) = text.strip_prefix("+91")
        && !(rest.len() == 10 && rest.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("A +91 number has 10 digits after +91.".to_owned());
    }
    text.parse().ok().ok_or_else(|| NOT_ACCEPTED.to_owned())
}

/// Each P1, by nickname ignoring case, then in the order P2 added them.
fn friend_list(write: &Write<'_>) -> Result<Vec<Friend>, Error> {
    let p1s = write.p1s()?.into_iter().map(|(_, p1)| Friend {
        signal_number: p1.signal_number,
        nickname: p1.nickname,
    });
    let mut friends: Vec<_> = p1s.collect();
    friends.sort_by_cached_key(|friend| friend.nickname.to_lowercase());
    Ok(friends)
}

fn base_premium(text: &str, range: BasePremiumRange) -> Option<BasePremium> {
    BasePremium::new(percent_without_a_sign(text)?, range).ok()
}

fn without_a_percent_sign(percent: Percent) -> String {
    percent.to_string().trim_end_matches('%').to_owned()
}

fn referral_share(text: &str) -> Option<ReferralShare> {
    text.parse::<Percent>().ok()?.try_into().ok()
}

fn default_trade_amount(
    text: &str,
    minimum: DefaultMinimumBuy,
) -> Result<DefaultTradeAmount, String> {
    let fiat = Fiat::from(number(text).ok_or_else(|| NOT_ACCEPTED.to_owned())?);
    let currency = minimum.currency();
    DefaultTradeAmount::new(fiat, minimum).map_err(|why| match why {
        NotADefaultTradeAmount::BelowDefaultMinimumBuy(least) => {
            below_default_minimum_buy(least, currency)
        }
        NotADefaultTradeAmount::AboveMaximumBuy(most) => above_maximum_buy(most, currency),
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
        introduction: terms.introduction.map(|introduction| Introduction {
            referring_p1: introduction.referring_p1.signal_number,
            referral_share: introduction.referral_share,
        }),
        default_trade_amount: terms.default_trade_amount,
        custody_mode,
        deactivated: false,
    }
}

fn confirm(terms: &Terms, custody_mode: CustodyMode, currency: Currency) -> ScreenText {
    let Profile {
        names,
        base_premium,
    } = &terms.profile;
    let introduction = terms.introduction.as_ref().map_or_else(
        || "No introduction".to_owned(),
        |introduction| {
            format!(
                "Introduced by: {}\nReferral share: {}",
                introduction.referring_p1.nickname,
                introduction.referral_share.get()
            )
        },
    );
    let above = format!(
        "8/8 Confirm this friend.\n\
         Signal number: {}\n\
         Display name: {}\n\
         Nickname: {}\n\
         Base premium: {}\n\
         {introduction}\n\
         Default trade amount: {}\n\
         Custody mode: {custody_mode}",
        names.signal_number,
        names.display_name,
        names.nickname,
        base_premium.get(),
        currency.show(terms.default_trade_amount.get()),
    );
    ScreenText::new(above, CONFIRM_ROWS)
}
