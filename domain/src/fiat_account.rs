//! The fiat accounts of an inventory lot.

use alloc::string::String;
use alloc::vec::Vec;

use crate::minimum_buy::DefaultMinimumBuy;
use crate::money::Fiat;

/// A fiat account of one lot, by its place in that lot's fiat accounts, from 0 (ADR-0078).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FiatAccountId(pub u32);

/// A split lot's fiat accounts, in the order P2 entered them: an account cap on every one, or on
/// none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FiatAccounts {
    Uncapped(OneOrMore<String>),
    Capped(OneOrMore<CappedAccount>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CappedAccount {
    pub name: String,
    pub cap: Fiat,
}

/// At least one `T`, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneOrMore<T> {
    pub before: Vec<T>,
    pub last: T,
}

/// One of a lot's fiat accounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FiatAccount<'a> {
    pub id: FiatAccountId,
    pub name: &'a str,
    pub cap: Option<Fiat>,
}

impl<T> OneOrMore<T> {
    /// None for no `T`.
    #[must_use]
    pub fn new(mut all: Vec<T>) -> Option<Self> {
        let last = all.pop()?;
        Some(Self { before: all, last })
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        let mut all = self.before;
        all.push(self.last);
        all
    }

    fn each(&self) -> impl Iterator<Item = &T> {
        self.before.iter().chain([&self.last])
    }
}

impl FiatAccounts {
    /// One fiat account, with no account cap.
    #[must_use]
    pub fn one(name: impl Into<String>) -> Self {
        Self::Uncapped(OneOrMore {
            before: Vec::new(),
            last: name.into(),
        })
    }

    /// Whether a lot of `purchase_cost` records with these account caps: each is at least
    /// `minimum`, and they add up to `purchase_cost`. With no caps it does.
    #[must_use]
    pub fn caps_fit(&self, purchase_cost: Fiat, minimum: DefaultMinimumBuy) -> bool {
        let Self::Capped(accounts) = self else {
            return true;
        };
        let left = accounts.each().try_fold(purchase_cost, |left, account| {
            (minimum.get() <= account.cap && account.cap <= left).then(|| left - account.cap)
        });
        left == Some(Fiat::default())
    }

    /// The one fiat account. None when there are several.
    #[must_use]
    pub fn only(&self) -> Option<FiatAccountId> {
        let mut accounts = self.each();
        let first = accounts.next()?;
        accounts.next().is_none().then_some(first.id)
    }

    #[must_use]
    pub fn get(&self, id: FiatAccountId) -> Option<FiatAccount<'_>> {
        self.each().find(|account| account.id == id)
    }

    /// Each fiat account, in the order P2 entered them.
    pub fn each(&self) -> impl Iterator<Item = FiatAccount<'_>> {
        let accounts: Vec<_> = match self {
            Self::Uncapped(names) => names.each().map(|name| (name, None)).collect(),
            Self::Capped(accounts) => {
                let accounts = accounts.each();
                accounts
                    .map(|account| (&account.name, Some(account.cap)))
                    .collect()
            }
        };
        let placed = (0..).map(FiatAccountId).zip(accounts);
        placed.map(|(id, (name, cap))| FiatAccount { id, name, cap })
    }
}
