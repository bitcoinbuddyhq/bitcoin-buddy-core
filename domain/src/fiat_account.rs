//! The fiat accounts of an inventory lot.

use alloc::string::String;
use alloc::vec::Vec;

use crate::minimum_buy::DefaultMinimumBuy;
use crate::money::Fiat;
use crate::p1::outside_buy_bounds;

/// A fiat account of one lot, by its place in that lot's fiat accounts, from 0 (ADR-0078).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FiatAccountId(pub u32);

/// A lot's fiat accounts, in the order P2 entered them: a split lot's, with an account cap on
/// every one or on none, or a slot lot's payment slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FiatAccounts {
    Uncapped(OneOrMore<String>),
    Capped(OneOrMore<CappedAccount>),
    PaymentSlots(OneOrMore<PaymentSlot>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CappedAccount {
    pub name: String,
    pub cap: Fiat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentSlot {
    pub name: String,
    pub fiat: Fiat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneOrMore<T> {
    pub before: Vec<T>,
    pub last: T,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FiatAccount<'a> {
    pub id: FiatAccountId,
    pub name: &'a str,
    pub takes: Takes,
}

/// The fiat one fiat account takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    AnyFiat,
    /// An account cap.
    UpTo(Fiat),
    /// A payment slot's fiat.
    Exactly(Fiat),
}

impl Takes {
    /// Whether a lot records with this account cap or payment slot: a cap is at least `minimum`,
    /// and a payment slot is also not more than the maximum buy.
    #[must_use]
    pub fn is_in_bounds(self, minimum: DefaultMinimumBuy) -> bool {
        match self {
            Self::AnyFiat => true,
            Self::UpTo(cap) => minimum.get() <= cap,
            Self::Exactly(fiat) => outside_buy_bounds(fiat, minimum).is_none(),
        }
    }
}

impl<T> OneOrMore<T> {
    /// None for no `T`.
    #[must_use]
    pub fn new(mut all: Vec<T>) -> Option<Self> {
        let last = all.pop()?;
        Some(Self { before: all, last })
    }

    #[must_use]
    pub fn map<U>(self, mut each: impl FnMut(T) -> U) -> OneOrMore<U> {
        OneOrMore {
            before: self.before.into_iter().map(&mut each).collect(),
            last: each(self.last),
        }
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

    /// Whether a lot of `purchase_cost` records with these fiat accounts: each account cap or
    /// payment slot is in bounds, and they add up to `purchase_cost`. With neither it does.
    #[must_use]
    pub fn fit(&self, purchase_cost: Fiat, minimum: DefaultMinimumBuy) -> bool {
        let mut left = purchase_cost;
        for account in self.each() {
            let (Takes::UpTo(fiat) | Takes::Exactly(fiat)) = account.takes else {
                return true;
            };
            if !account.takes.is_in_bounds(minimum) || left < fiat {
                return false;
            }
            left = left - fiat;
        }
        left == Fiat::default()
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

    pub fn each(&self) -> impl Iterator<Item = FiatAccount<'_>> {
        let accounts: Vec<_> = match self {
            Self::Uncapped(names) => names.each().map(|name| (name, Takes::AnyFiat)).collect(),
            Self::Capped(accounts) => {
                let accounts = accounts.each();
                accounts
                    .map(|account| (&account.name, Takes::UpTo(account.cap)))
                    .collect()
            }
            Self::PaymentSlots(slots) => {
                let slots = slots.each();
                slots
                    .map(|slot| (&slot.name, Takes::Exactly(slot.fiat)))
                    .collect()
            }
        };
        let placed = (0..).map(FiatAccountId).zip(accounts);
        placed.map(|(id, (name, takes))| FiatAccount { id, name, takes })
    }
}
