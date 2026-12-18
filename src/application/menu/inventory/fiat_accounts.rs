use serde_json::{Value, json};

use super::super::number;
use crate::domain::fiat_account::{
    CappedAccount, FiatAccount, FiatAccountId, FiatAccounts, OneOrMore,
};
use crate::domain::lot::Lot;
use crate::domain::minimum_buy::DefaultMinimumBuy;
use crate::domain::money::{Fiat, Rupees};

const HOW_PAID_MENU: &str = "\
4/7 How is this lot paid?
1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back";

const ACCOUNT_PROMPT: &str = "\
4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.
0. Go back";

const ANOTHER_MENU: &str = "\
4/7 Add another fiat account?
1. Yes
2. No
0. Go back";

/// 4/7: the fiat accounts P2 is entering for one lot. Each step holds the ones entered before it.
#[derive(Debug)]
pub(super) enum Step {
    HowPaid,
    Account(Entering),
    Another(OneOrMore<String>),
    /// The cap of the fiat account named last.
    Cap(Vec<CappedAccount>, String),
}

#[derive(Debug)]
pub(super) enum Entering {
    One,
    Split(Vec<String>),
    Capped(Vec<CappedAccount>),
}

/// A lot's fiat accounts, by the path P2 took, so Back returns along it.
#[derive(Debug)]
pub(super) enum Entered {
    One(String),
    Split(OneOrMore<String>),
    Capped(OneOrMore<CappedAccount>),
}

pub(super) enum Next {
    /// Back from the how-paid menu to the base-price prompt.
    BasePrice,
    Step(Step),
    NotAccepted(Step),
    ToBeImplemented(Step),
    Entered(Entered),
}

impl Entered {
    /// The screen this path came from.
    pub(super) fn back(self) -> Step {
        match self {
            Self::One(_) => Step::Account(Entering::One),
            Self::Split(names) => Step::Another(names),
            Self::Capped(OneOrMore { before, last }) => Step::Cap(before, last.name),
        }
    }

    pub(super) fn to_fiat_accounts(&self) -> FiatAccounts {
        match self {
            Self::One(name) => FiatAccounts::one(name),
            Self::Split(names) => FiatAccounts::Uncapped(names.clone()),
            Self::Capped(accounts) => FiatAccounts::Capped(accounts.clone()),
        }
    }

    pub(super) fn stored(&self) -> Value {
        match self {
            Self::One(name) => json!({ "one": name }),
            Self::Split(names) => stored_names(&names.clone().into_vec()),
            Self::Capped(accounts) => stored_capped(&accounts.clone().into_vec()),
        }
    }

    pub(super) fn from_stored(stored: &Value) -> Option<Self> {
        if let Some(name) = stored.get("one") {
            return Some(Self::One(name.as_str()?.to_owned()));
        }
        match entering(stored)? {
            Entering::One => None,
            Entering::Split(names) => OneOrMore::new(names).map(Self::Split),
            Entering::Capped(accounts) => OneOrMore::new(accounts).map(Self::Capped),
        }
    }
}

impl Step {
    pub(super) fn answer(
        self,
        text: &str,
        purchase_cost: Fiat,
        minimum: DefaultMinimumBuy,
    ) -> Next {
        Next::Step(match (self, text) {
            (Self::HowPaid, "0") => return Next::BasePrice,
            (Self::HowPaid, "1") => Self::Account(Entering::One),
            (Self::HowPaid, "2") => Self::Account(Entering::Split(vec![])),
            (Self::HowPaid, "3") => Self::Account(Entering::Capped(vec![])),
            (Self::HowPaid, "4") => return Next::ToBeImplemented(Self::HowPaid),
            (Self::HowPaid, _) => Self::HowPaid,
            (Self::Account(entering), "0") => entering.back(),
            (Self::Account(entering), "") => return Next::NotAccepted(Self::Account(entering)),
            (Self::Account(Entering::One), _) => {
                return Next::Entered(Entered::One(text.to_owned()));
            }
            (Self::Account(Entering::Split(before)), _) => Self::Another(OneOrMore {
                before,
                last: text.to_owned(),
            }),
            (Self::Account(Entering::Capped(before)), _) => Self::Cap(before, text.to_owned()),
            (Self::Another(names), "0") => Self::Account(Entering::Split(names.before)),
            (Self::Another(names), "1") => Self::Account(Entering::Split(names.into_vec())),
            (Self::Another(names), "2") => return Next::Entered(Entered::Split(names)),
            (Self::Another(names), _) => Self::Another(names),
            (Self::Cap(before, _), "0") => Self::Account(Entering::Capped(before)),
            (Self::Cap(before, name), _) => {
                let left = left_to_place(purchase_cost, &before);
                let Some((cap, left)) = cap(text, left, minimum) else {
                    return Next::NotAccepted(Self::Cap(before, name));
                };
                let last = CappedAccount { name, cap };
                let accounts = OneOrMore { before, last };
                if left == Fiat::default() {
                    return Next::Entered(Entered::Capped(accounts));
                }
                Self::Account(Entering::Capped(accounts.into_vec()))
            }
        })
    }

    pub(super) fn show(&self, purchase_cost: Fiat) -> String {
        match self {
            Self::HowPaid => HOW_PAID_MENU.to_owned(),
            Self::Account(_) => ACCOUNT_PROMPT.to_owned(),
            Self::Another(_) => ANOTHER_MENU.to_owned(),
            Self::Cap(before, _) => format!(
                "4/7 Enter the most this fiat account takes, like 40,000. {} left to place.\n\
                 0. Go back",
                Rupees(left_to_place(purchase_cost, before)),
            ),
        }
    }

    /// The screen's name, and the fiat accounts entered before it.
    pub(super) fn stored(&self) -> (&'static str, Value) {
        match self {
            Self::HowPaid => ("how paid", json!({})),
            Self::Account(Entering::One) => ("fiat account", json!({})),
            Self::Account(Entering::Split(names)) => ("fiat account", stored_names(names)),
            Self::Account(Entering::Capped(accounts)) => ("fiat account", stored_capped(accounts)),
            Self::Another(names) => {
                let names = names.clone().into_vec();
                ("another fiat account", stored_names(&names))
            }
            Self::Cap(before, name) => {
                let mut entered = stored_capped(before);
                entered["capping"] = json!(name);
                ("account cap", entered)
            }
        }
    }

    pub(super) fn from_stored(name: &str, stored: &Value) -> Option<Self> {
        Some(match (name, entering(stored)?) {
            ("how paid", _) => Self::HowPaid,
            ("fiat account", entering) => Self::Account(entering),
            ("another fiat account", Entering::Split(names)) => {
                Self::Another(OneOrMore::new(names)?)
            }
            ("account cap", Entering::Capped(before)) => {
                Self::Cap(before, stored.get("capping")?.as_str()?.to_owned())
            }
            _ => return None,
        })
    }
}

impl Entering {
    /// The screen before this fiat account's prompt.
    fn back(self) -> Step {
        match self {
            Self::One => Step::HowPaid,
            Self::Split(names) => OneOrMore::new(names).map_or(Step::HowPaid, Step::Another),
            Self::Capped(accounts) => OneOrMore::new(accounts)
                .map_or(Step::HowPaid, |accounts| Entered::Capped(accounts).back()),
        }
    }
}

fn left_to_place(purchase_cost: Fiat, accounts: &[CappedAccount]) -> Fiat {
    purchase_cost - accounts.iter().map(|account| account.cap).sum()
}

/// The cap typed, and what it leaves to place. It leaves nothing, or room for one more cap.
fn cap(text: &str, left: Fiat, minimum: DefaultMinimumBuy) -> Option<(Fiat, Fiat)> {
    let cap = Fiat::from(number(text)?);
    if cap < minimum.get() || left < cap {
        return None;
    }
    let left = left - cap;
    (left == Fiat::default() || minimum.get() <= left).then_some((cap, left))
}

fn stored_names(names: &[String]) -> Value {
    json!({ "split": names })
}

fn stored_capped(accounts: &[CappedAccount]) -> Value {
    let rows = accounts
        .iter()
        .map(|account| json!({ "name": account.name, "cap": account.cap.get() }));
    json!({ "capped": rows.collect::<Vec<_>>() })
}

fn entering(stored: &Value) -> Option<Entering> {
    let name = |name: &Value| Some(name.as_str()?.to_owned());
    if let Some(names) = stored.get("split") {
        let names = names.as_array()?.iter().map(name);
        return names.collect::<Option<_>>().map(Entering::Split);
    }
    let Some(accounts) = stored.get("capped") else {
        return Some(Entering::One);
    };
    let accounts = accounts.as_array()?.iter().map(|account| {
        Some(CappedAccount {
            name: name(account.get("name")?)?,
            cap: account.get("cap")?.as_u64()?.into(),
        })
    });
    accounts.collect::<Option<_>>().map(Entering::Capped)
}

/// The fiat accounts on Record a lot's confirm.
pub(super) fn on_the_confirm(accounts: &FiatAccounts) -> String {
    let line = |account: FiatAccount<'_>| match account.cap {
        Some(cap) => format!("{}, up to {}", account.name, Rupees(cap)),
        None => account.name.to_owned(),
    };
    lines(accounts, " ", line)
}

pub(super) fn on_the_lots_screen(lot: &Lot) -> String {
    let accounts = &lot.recorded().fiat_accounts;
    lines(accounts, "\n", |account| line(account.id, lot))
}

/// One fiat account on its lot's screen.
pub(super) fn line(account: FiatAccountId, lot: &Lot) -> String {
    let account = lot.recorded().fiat_accounts.get(account);
    let account = account.expect("the fiat account is on the lot");
    match lot.cap_left(account.id).zip(account.cap) {
        Some((left, cap)) => {
            let (left, cap) = (Rupees(left), Rupees(cap));
            format!("{}: {left} left of {cap}", account.name)
        }
        None => account.name.to_owned(),
    }
}

/// `after_label` is between the label of one fiat account with no account cap and its name.
fn lines(
    accounts: &FiatAccounts,
    after_label: &str,
    line: impl Fn(FiatAccount<'_>) -> String,
) -> String {
    match accounts {
        FiatAccounts::Uncapped(OneOrMore { before, last }) if before.is_empty() => {
            format!("Fiat account:{after_label}{last}")
        }
        _ => {
            let lines: Vec<_> = accounts.each().map(line).collect();
            format!("Fiat accounts:\n{}", lines.join("\n"))
        }
    }
}
