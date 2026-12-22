use serde_json::{Value, json};

use super::super::{GO_BACK, ScreenText, number};
use super::YES_OR_NO_ROWS;
use crate::application::currency::examples;
use crate::domain::currency::Currency;
use crate::domain::fiat_account::{
    CappedAccount, FiatAccount, FiatAccountId, FiatAccounts, OneOrMore, PaymentSlot, Takes,
};
use crate::domain::lot::Lot;
use crate::domain::minimum_buy::DefaultMinimumBuy;
use crate::domain::money::Fiat;

const HOW_PAID_ROWS: &str = "\
1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back";

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    AccountCap,
    PaymentSlot,
}

#[derive(Clone, Debug)]
pub(super) struct Placed {
    name: String,
    fiat: Fiat,
}

#[derive(Debug)]
pub(super) enum Step {
    HowPaid,
    Account(Entering),
    Another(OneOrMore<String>),
    Placing {
        kind: Kind,
        before: Vec<Placed>,
        name: String,
    },
}

#[derive(Debug)]
pub(super) enum Entering {
    One,
    Split(Vec<String>),
    Placed(Kind, Vec<Placed>),
}

#[derive(Debug)]
pub(super) enum Entered {
    One(String),
    Split(OneOrMore<String>),
    Placed(Kind, OneOrMore<Placed>),
}

pub(super) enum Next {
    BasePrice,
    Step(Step),
    NotAccepted(Step),
    Entered(Entered),
}

impl Kind {
    const fn takes(self, fiat: Fiat) -> Takes {
        match self {
            Self::AccountCap => Takes::UpTo(fiat),
            Self::PaymentSlot => Takes::Exactly(fiat),
        }
    }

    const fn stored(self) -> &'static str {
        match self {
            Self::AccountCap => "account caps",
            Self::PaymentSlot => "payment slots",
        }
    }
}

impl Entered {
    pub(super) fn back(self) -> Step {
        match self {
            Self::One(_) => Step::Account(Entering::One),
            Self::Split(names) => Step::Another(names),
            Self::Placed(kind, OneOrMore { before, last }) => Step::Placing {
                kind,
                before,
                name: last.name,
            },
        }
    }

    pub(super) fn to_fiat_accounts(&self) -> FiatAccounts {
        match self {
            Self::One(name) => FiatAccounts::one(name),
            Self::Split(names) => FiatAccounts::Uncapped(names.clone()),
            Self::Placed(Kind::AccountCap, accounts) => {
                let capped = |Placed { name, fiat: cap }| CappedAccount { name, cap };
                FiatAccounts::Capped(accounts.clone().map(capped))
            }
            Self::Placed(Kind::PaymentSlot, accounts) => {
                let slot = |Placed { name, fiat }| PaymentSlot { name, fiat };
                FiatAccounts::PaymentSlots(accounts.clone().map(slot))
            }
        }
    }

    pub(super) fn stored(&self) -> Value {
        match self {
            Self::One(name) => json!({ "one": name }),
            Self::Split(names) => stored_names(&names.clone().into_vec()),
            Self::Placed(kind, accounts) => stored_placed(*kind, &accounts.clone().into_vec()),
        }
    }

    pub(super) fn from_stored(stored: &Value) -> Option<Self> {
        if let Some(name) = stored.get("one") {
            return Some(Self::One(name.as_str()?.to_owned()));
        }
        match entering(stored)? {
            Entering::One => None,
            Entering::Split(names) => OneOrMore::new(names).map(Self::Split),
            Entering::Placed(kind, accounts) => {
                OneOrMore::new(accounts).map(|accounts| Self::Placed(kind, accounts))
            }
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
            (Self::HowPaid, "3") => Self::Account(Entering::Placed(Kind::AccountCap, vec![])),
            (Self::HowPaid, "4") => Self::Account(Entering::Placed(Kind::PaymentSlot, vec![])),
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
            (Self::Account(Entering::Placed(kind, before)), _) => Self::Placing {
                kind,
                before,
                name: text.to_owned(),
            },
            (Self::Another(names), "0") => Self::Account(Entering::Split(names.before)),
            (Self::Another(names), "1") => Self::Account(Entering::Split(names.into_vec())),
            (Self::Another(names), "2") => return Next::Entered(Entered::Split(names)),
            (Self::Another(names), _) => Self::Another(names),
            (Self::Placing { kind, before, .. }, "0") => {
                Self::Account(Entering::Placed(kind, before))
            }
            (Self::Placing { kind, before, name }, _) => {
                let left = left_to_place(purchase_cost, &before);
                let Some((fiat, left)) = place(text, kind, left, minimum) else {
                    return Next::NotAccepted(Self::Placing { kind, before, name });
                };
                let last = Placed { name, fiat };
                let accounts = OneOrMore { before, last };
                if left == Fiat::default() {
                    return Next::Entered(Entered::Placed(kind, accounts));
                }
                Self::Account(Entering::Placed(kind, accounts.into_vec()))
            }
        })
    }

    pub(super) fn show(&self, purchase_cost: Fiat, currency: Currency) -> ScreenText {
        match self {
            Self::HowPaid => ScreenText::new("4/7 How is this lot paid?", HOW_PAID_ROWS),
            Self::Account(_) => {
                let such_as = examples(currency).fiat_account;
                let prompt =
                    format!("4/7 Enter the fiat account that receives payment, such as {such_as}.");
                ScreenText::new(prompt, GO_BACK)
            }
            Self::Another(_) => ScreenText::new("4/7 Add another fiat account?", YES_OR_NO_ROWS),
            Self::Placing { kind, before, .. } => {
                let examples = examples(currency);
                let enter = match kind {
                    Kind::AccountCap => {
                        let like = examples.account_cap;
                        format!("Enter the most this fiat account takes, like {like}.")
                    }
                    Kind::PaymentSlot => {
                        let like = examples.payment_slot;
                        format!(
                            "Enter the exact amount one sale pays to this fiat account, like {like}."
                        )
                    }
                };
                let left = currency.show(left_to_place(purchase_cost, before));
                ScreenText::new(format!("4/7 {enter} {left} left to place."), GO_BACK)
            }
        }
    }

    pub(super) fn stored(&self) -> (&'static str, Value) {
        match self {
            Self::HowPaid => ("how paid", json!({})),
            Self::Account(Entering::One) => ("fiat account", json!({})),
            Self::Account(Entering::Split(names)) => ("fiat account", stored_names(names)),
            Self::Account(Entering::Placed(kind, accounts)) => {
                ("fiat account", stored_placed(*kind, accounts))
            }
            Self::Another(names) => {
                let names = names.clone().into_vec();
                ("another fiat account", stored_names(&names))
            }
            Self::Placing { kind, before, name } => {
                let mut entered = stored_placed(*kind, before);
                entered["placing on"] = json!(name);
                ("placing", entered)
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
            ("placing", Entering::Placed(kind, before)) => Self::Placing {
                kind,
                before,
                name: stored.get("placing on")?.as_str()?.to_owned(),
            },
            _ => return None,
        })
    }
}

impl Entering {
    fn back(self) -> Step {
        match self {
            Self::One => Step::HowPaid,
            Self::Split(names) => OneOrMore::new(names).map_or(Step::HowPaid, Step::Another),
            Self::Placed(kind, accounts) => OneOrMore::new(accounts)
                .map_or(Step::HowPaid, |accounts| {
                    Entered::Placed(kind, accounts).back()
                }),
        }
    }
}

fn left_to_place(purchase_cost: Fiat, accounts: &[Placed]) -> Fiat {
    purchase_cost - accounts.iter().map(|account| account.fiat).sum()
}

fn place(text: &str, kind: Kind, left: Fiat, minimum: DefaultMinimumBuy) -> Option<(Fiat, Fiat)> {
    let fiat = Fiat::from(number(text)?);
    if !kind.takes(fiat).is_in_bounds(minimum) || left < fiat {
        return None;
    }
    let left = left - fiat;
    (left == Fiat::default() || minimum.get() <= left).then_some((fiat, left))
}

fn stored_names(names: &[String]) -> Value {
    json!({ "split": names })
}

fn stored_placed(kind: Kind, accounts: &[Placed]) -> Value {
    let rows = accounts
        .iter()
        .map(|account| json!({ "name": account.name, "fiat": account.fiat.get() }));
    json!({ kind.stored(): rows.collect::<Vec<_>>() })
}

fn entering(stored: &Value) -> Option<Entering> {
    let name = |name: &Value| Some(name.as_str()?.to_owned());
    if let Some(names) = stored.get("split") {
        let names = names.as_array()?.iter().map(name);
        return names.collect::<Option<_>>().map(Entering::Split);
    }
    let mut kinds = [Kind::AccountCap, Kind::PaymentSlot].into_iter();
    let placed = kinds.find_map(|kind| Some((kind, stored.get(kind.stored())?)));
    let Some((kind, accounts)) = placed else {
        return Some(Entering::One);
    };
    let accounts = accounts.as_array()?.iter().map(|account| {
        Some(Placed {
            name: name(account.get("name")?)?,
            fiat: account.get("fiat")?.as_u64()?.into(),
        })
    });
    let accounts = accounts.collect::<Option<_>>()?;
    Some(Entering::Placed(kind, accounts))
}

pub(super) fn on_the_confirm(accounts: &FiatAccounts, currency: Currency) -> String {
    let line = |account: FiatAccount<'_>| match account.takes {
        Takes::AnyFiat => account.name.to_owned(),
        Takes::UpTo(cap) => format!("{}, up to {}", account.name, currency.show(cap)),
        Takes::Exactly(fiat) => payment_slot(account.name, fiat, currency),
    };
    lines(accounts, " ", line)
}

pub(super) fn on_the_lots_screen(lot: &Lot, currency: Currency) -> String {
    let accounts = &lot.recorded().fiat_accounts;
    lines(accounts, "\n", |account| line(account.id, lot, currency))
}

pub(super) fn line(account: FiatAccountId, lot: &Lot, currency: Currency) -> String {
    let account = lot.recorded().fiat_accounts.get(account);
    let account = account.expect("the fiat account is on the lot");
    match account.takes {
        Takes::AnyFiat => account.name.to_owned(),
        Takes::UpTo(cap) => {
            let left = lot.cap_left(account.id);
            let left = left.expect("a fiat account with a cap has a cap left");
            let (left, cap) = (currency.show(left), currency.show(cap));
            format!("{}: {left} left of {cap}", account.name)
        }
        Takes::Exactly(fiat) => {
            let is_free = lot.free_payment_slots().any(|(slot, _)| slot == account.id);
            let state = if is_free { "free" } else { "taken" };
            format!("{}: {state}", payment_slot(account.name, fiat, currency))
        }
    }
}

pub(super) fn payment_slot(name: &str, fiat: Fiat, currency: Currency) -> String {
    format!("{name}, {}", currency.show(fiat))
}

fn lines(
    accounts: &FiatAccounts,
    after_label: &str,
    line: impl Fn(FiatAccount<'_>) -> String,
) -> String {
    let label = match accounts {
        FiatAccounts::Uncapped(OneOrMore { before, last }) if before.is_empty() => {
            return format!("Fiat account:{after_label}{last}");
        }
        FiatAccounts::Uncapped(_) | FiatAccounts::Capped(_) => "Fiat accounts",
        FiatAccounts::PaymentSlots(_) => "Payment slots",
    };
    let lines: Vec<_> = accounts.each().map(line).collect();
    format!("{label}:\n{}", lines.join("\n"))
}
