use super::menu;
use crate::adapters::sqlite::{Error, Write};
use crate::domain::lot::Time;
use crate::domain::minimum_buy::{Blocker, DefaultMinimumBuy, NotADefaultMinimumBuy, blockers};
use crate::domain::money::Fiat;

/// What P2's set-the-default-minimum-buy command did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultMinimumBuyOutcome {
    /// Each lower default trade amount, except a deactivated P1's, is raised to it too.
    Replaced,
    OutOfRange(NotADefaultMinimumBuy),
    Blocked(Vec<Blocker>),
}

pub(super) fn set_default(
    write: &mut Write<'_>,
    fiat: Fiat,
    now: Time,
) -> Result<DefaultMinimumBuyOutcome, Error> {
    let minimum = match DefaultMinimumBuy::new(fiat, write.desk_currency()?) {
        Ok(minimum) => minimum,
        Err(why) => return Ok(DefaultMinimumBuyOutcome::OutOfRange(why)),
    };
    let blockers = blockers(&write.lots()?, menu::an_offer_waits(write, now)?);
    if !blockers.is_empty() {
        return Ok(DefaultMinimumBuyOutcome::Blocked(blockers));
    }
    write.replace_default_minimum_buy(minimum, now)?;
    Ok(DefaultMinimumBuyOutcome::Replaced)
}
