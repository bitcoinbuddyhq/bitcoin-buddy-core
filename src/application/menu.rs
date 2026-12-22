mod buy;
mod desk;
mod faq;
mod friends;
mod inventory;
mod offer;
mod onboarding;
mod open_sales;
mod payouts;
mod purchases;
mod setup;

use super::SpotSource;
use crate::adapters::sqlite::{ActiveSender, Error, Onboarding, Write};
use crate::domain::currency::Currency;
use crate::domain::fiat_account::FiatAccountId;
use crate::domain::lot::{Lot, LotId, Screenshot, Time};
use crate::domain::money::{Fiat, FiatPerBitcoin, Percent, Sats};
use crate::domain::pricing::{P1Premium, Priced};
use crate::domain::sale::{OpenSale, SaleRef};
use crate::domain::{File, Message, OnboardingStep, SignalNumber, sale};
use crate::ports::{Clock, ElectrumRpc, PriceOracle};

pub(super) use offer::Offered;

#[derive(Clone, Debug, PartialEq, Eq)]
enum P1Screen<'a> {
    Main,
    More,
    /// The first onboarding step the P1 has not answered. Stored as `Onboarding`.
    Step(&'a Onboarding),
    Buy(buy::Screen),
    Offer(offer::Screen),
    Purchases(purchases::Screen),
    Faq,
}

#[derive(Debug)]
enum P2Screen {
    /// P2's screen until P2 picks the desk currency, and whether BB has shown it.
    DeskCurrencyPick {
        shown: bool,
    },
    /// P2's screen once P2 picks it.
    Setup(setup::Prompt),
    Main,
    Inventory(inventory::Screen),
    Friends(friends::Screen),
    Desk(desk::Screen),
    OpenSales(open_sales::Screen),
    Payouts(payouts::Screen),
}

/// A screen's message in two parts: the text above its rows, and the rows, which are the digits it
/// takes. Either can be empty.
#[derive(Debug)]
struct ScreenText {
    above: String,
    rows: String,
}

impl ScreenText {
    fn new(above: impl Into<String>, rows: impl Into<String>) -> Self {
        Self {
            above: above.into(),
            rows: rows.into(),
        }
    }

    /// This screen with `line` above everything it shows.
    fn below(self, line: &str) -> Self {
        let above = if self.above.is_empty() {
            line.to_owned()
        } else {
            format!("{line}\n{}", self.above)
        };
        Self { above, ..self }
    }

    fn into_message(self) -> String {
        let Self { above, rows } = self;
        if above.is_empty() {
            rows
        } else if rows.is_empty() {
            above
        } else {
            format!("{above}\n\n{rows}")
        }
    }
}

#[derive(Debug)]
pub(super) struct Answer {
    pub(super) screen: Option<String>,
    pub(super) reply: Option<String>,
    pub(super) file: Option<File>,
}

/// What a P1's message does: the screen after it, the reply, and the onboarding step it answered.
#[derive(Debug)]
struct P1Answer<'a> {
    screen: Option<P1Screen<'a>>,
    reply: Option<Reply>,
    answered: Option<OnboardingStep>,
}

#[derive(Debug)]
enum Reply {
    /// The screen after the message, shown in the desk currency.
    Screen,
    Text(ScreenText),
}

const P1_MAIN_MENU: &str = "\
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat";

const MORE_MENU: &str = "\
1. Refer a friend
0. Go back";

const GO_BACK: &str = "0. Go back";

const CONFIRM_ROWS: &str = "\
1. Confirm
0. Go back";

/// The rows of the menu before a prompt that P2 can skip.
const ENTER_OR_SKIP_ROWS: &str = "\
1. Enter
2. Skip
0. Go back";

const YES_OR_NO_ROWS: &str = "\
1. Yes
2. No
0. Go back";

const NO_PRICE: &str = "There is no price now.";

const BACK_REPLY: &str = "\
Thanks for securing generational wealth.
trade or buy opens the menu";

const TO_BE_IMPLEMENTED: &str = "To be implemented.";

const NO_OPEN_SALE: &str = "There is no open sale.";

/// The line above a prompt that repeats on a value it rejects and gives no reason of its own. A
/// menu repeats with no such line.
const NOT_ACCEPTED: &str = "That was not accepted.";

/// The number typed, in digits with or without commas.
fn number(text: &str) -> Option<u64> {
    let digits = text.replace(',', "");
    // `u64` also takes a leading `+`, which this number does not.
    let unsigned = digits.bytes().all(|byte| byte.is_ascii_digit());
    unsigned.then(|| digits.parse().ok()).flatten()
}

/// The percent typed as a number alone, with no `%`.
fn percent_without_a_sign(text: &str) -> Option<Percent> {
    text.parse().ok().filter(|_| !text.contains('%'))
}

/// The Signal number typed, without the spaces, hyphens, and parentheses a phone shows one with.
fn typed_signal_number(text: &str) -> String {
    text.replace(
        |typed: char| typed.is_whitespace() || "-()".contains(typed),
        "",
    )
}

fn row<'a, T>(rows: &'a [T], text: &str) -> Option<&'a T> {
    let mut numbered = (1..).zip(rows);
    numbered.find_map(|(number, row): (usize, _)| (text == number.to_string()).then_some(row))
}

fn is_digit(text: &str) -> bool {
    matches!(text.as_bytes(), [b'0'..=b'9'])
}

fn below_default_minimum_buy(least: Fiat, currency: Currency) -> String {
    let least = currency.show(least);
    format!("That is below the default minimum buy of {least}.")
}

fn above_maximum_buy(most: Fiat, currency: Currency) -> String {
    format!("That is above the maximum buy of {}.", currency.show(most))
}

fn priced_line(fiat: Fiat, sats: Sats, price: FiatPerBitcoin, currency: Currency) -> String {
    format!(
        "{} — {sats} sats at {} per bitcoin",
        currency.show(fiat),
        currency.show(price.nearest_per_bitcoin()),
    )
}

impl<'a> P1Screen<'a> {
    fn stored(&self) -> String {
        match self {
            Self::Main => "P1 main".to_owned(),
            Self::More => "More".to_owned(),
            Self::Step(_) => "Onboarding".to_owned(),
            Self::Buy(screen) => screen.stored(),
            Self::Offer(screen) => screen.stored(),
            Self::Purchases(screen) => screen.stored(),
            Self::Faq => "FAQ".to_owned(),
        }
    }

    /// `Onboarding` is a screen only while the P1 has not finished. Otherwise, like any stored
    /// screen BB does not know, it is no screen.
    fn from_stored(stored: &str, onboarding: Option<&'a Onboarding>) -> Option<Self> {
        match stored {
            "P1 main" => Some(Self::Main),
            "More" => Some(Self::More),
            "Onboarding" => onboarding.map(Self::Step),
            "FAQ" => Some(Self::Faq),
            _ => buy::Screen::from_stored(stored)
                .map(Self::Buy)
                .or_else(|| offer::Screen::from_stored(stored).map(Self::Offer))
                .or_else(|| purchases::Screen::from_stored(stored).map(Self::Purchases)),
        }
    }

    /// The screen's message: a menu, or the step's copy.
    fn show(&self, currency: Currency) -> ScreenText {
        match self {
            Self::Main => ScreenText::new("", P1_MAIN_MENU),
            Self::More => ScreenText::new("", MORE_MENU),
            Self::Step(onboarding) => onboarding::step(onboarding, onboarding.step),
            Self::Buy(screen) => screen.show(currency),
            Self::Offer(screen) => screen.show(currency),
            Self::Purchases(screen) => screen.show(),
            Self::Faq => ScreenText::new("", faq::MENU),
        }
    }

    const fn file(&self) -> Option<&File> {
        match self {
            Self::Offer(screen) => screen.file(),
            Self::Main
            | Self::More
            | Self::Step(_)
            | Self::Buy(_)
            | Self::Purchases(_)
            | Self::Faq => None,
        }
    }
}

impl<'a> P1Answer<'a> {
    /// Opens `screen` and shows it.
    const fn shows(screen: P1Screen<'a>) -> Self {
        Self {
            screen: Some(screen),
            reply: Some(Reply::Screen),
            answered: None,
        }
    }

    /// Replies `reply`, with `screen` open after it.
    fn replies(screen: Option<P1Screen<'a>>, reply: ScreenText) -> Self {
        Self {
            screen,
            reply: Some(Reply::Text(reply)),
            answered: None,
        }
    }

    /// No reply, with `screen` open after it.
    const fn stays(screen: Option<P1Screen<'a>>) -> Self {
        Self {
            screen,
            reply: None,
            answered: None,
        }
    }
}

impl P1Answer<'_> {
    /// The answer, with any fiat it shows in `currency`.
    fn in_currency(self, currency: Currency) -> Answer {
        let shown = self.reply.as_ref().and(self.screen.as_ref());
        let reply = self.reply.map(|reply| match reply {
            Reply::Text(text) => text,
            Reply::Screen => {
                let screen = self.screen.as_ref();
                screen
                    .expect("a reply that shows the screen has one")
                    .show(currency)
            }
        });
        Answer {
            screen: self.screen.as_ref().map(P1Screen::stored),
            file: shown.and_then(P1Screen::file).cloned(),
            reply: reply.map(ScreenText::into_message),
        }
    }
}

pub(super) fn offer(
    lot: LotId,
    base_price: FiatPerBitcoin,
    offered: Offered,
    screenshot: Screenshot,
    currency: Currency,
) -> Answer {
    let screen = offer::Screen::new(lot, base_price, offered, screenshot);
    P1Answer::shows(P1Screen::Offer(screen)).in_currency(currency)
}

fn offer_screen(write: &Write<'_>, p1: &SignalNumber) -> Result<Option<offer::Screen>, Error> {
    let stored = write.stored_screen(p1)?;
    Ok(stored.as_deref().and_then(offer::Screen::from_stored))
}

pub(super) fn stored_offer(
    write: &Write<'_>,
    p1: &SignalNumber,
    payment_slot: Option<FiatAccountId>,
) -> Result<Option<(LotId, Priced)>, Error> {
    let screen = offer_screen(write, p1)?;
    Ok(screen.and_then(|screen| Some((screen.lot(), screen.priced(payment_slot)?))))
}

pub(super) fn drop_offer(write: &mut Write<'_>, p1: &SignalNumber) -> Result<(), Error> {
    if offer_screen(write, p1)?.is_some() {
        write.close_screen(p1)?;
    }
    Ok(())
}

pub(super) fn drop_shown_offer(write: &mut Write<'_>, p1: &SignalNumber) -> Result<(), Error> {
    if offer_screen(write, p1)?.is_some_and(|screen| !screen.is_at_the_address_prompt()) {
        write.close_screen(p1)?;
    }
    Ok(())
}

/// Whether any P1's screen is an offer that has not expired.
pub(super) fn an_offer_waits(write: &Write<'_>, now: Time) -> Result<bool, Error> {
    for (_, p1) in write.p1s()? {
        if let Some(screen) = offer_screen(write, &p1.signal_number)? {
            let lot = write
                .lot(screen.lot())?
                .expect("BB offers only a recorded lot");
            if !lot.has_expired_offers(now) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub(super) fn pay_screen_text(open: OpenSale<'_>, currency: Currency) -> String {
    let screen = buy::Screen::Pay(open.into());
    screen.show(currency).into_message()
}

/// P2's alert that a P1 marked I've paid, which opens `sale` as P2's screen with `above` above its
/// rows. None while P2 is on a screen other than the P2 main menu, because P2's next digit answers
/// that screen.
pub(super) fn paid_alert(
    write: &Write<'_>,
    p2: &SignalNumber,
    sale: SaleRef,
    above: &str,
) -> Result<Option<Answer>, Error> {
    let stored = write.stored_screen(p2)?;
    let currency = write.desk_currency()?;
    let screen = stored.and_then(|stored| P2Screen::from_stored(&stored, currency));
    Ok(match screen {
        None | Some(P2Screen::Main) => {
            let (screen, alert) = open_sales::open_on(sale, above);
            Some(Answer {
                screen: Some(screen.stored()),
                reply: Some(alert.into_message()),
                file: None,
            })
        }
        Some(_) => None,
    })
}

impl P2Screen {
    fn stored(&self) -> String {
        match self {
            Self::DeskCurrencyPick { .. } => setup::STORED_PICK.to_owned(),
            Self::Setup(prompt) => prompt.stored(),
            Self::Main => "P2 main".to_owned(),
            Self::Inventory(screen) => screen.stored(),
            Self::Friends(screen) => screen.stored(),
            Self::Desk(screen) => screen.stored(),
            Self::OpenSales(screen) => screen.stored(),
            Self::Payouts(screen) => screen.stored(),
        }
    }

    /// `currency` is the desk currency of the figures a stored screen holds.
    fn from_stored(stored: &str, currency: Currency) -> Option<Self> {
        match stored {
            "P2 main" => Some(Self::Main),
            _ => setup::Prompt::from_stored(stored)
                .map(Self::Setup)
                .or_else(|| inventory::Screen::from_stored(stored).map(Self::Inventory))
                .or_else(|| friends::Screen::from_stored(stored, currency).map(Self::Friends))
                .or_else(|| desk::Screen::from_stored(stored).map(Self::Desk))
                .or_else(|| open_sales::Screen::from_stored(stored).map(Self::OpenSales))
                .or_else(|| payouts::Screen::from_stored(stored).map(Self::Payouts)),
        }
    }
}

pub(super) fn answer(
    message: &Message,
    stored: Option<&str>,
    skipping: bool,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
    clock: &impl Clock,
    electrum: Option<&super::payout::InWrite<'_, impl ElectrumRpc>>,
) -> Result<Answer, Error> {
    let text = message.text.as_deref().unwrap_or_default().trim();
    let stays = || Answer {
        screen: stored.map(str::to_owned),
        reply: None,
        file: None,
    };
    let Some(sender) = write.active_sender(&message.sender)? else {
        return Ok(stays());
    };
    let number = message.sender.number();
    let now = oracle.now;
    Ok(match sender {
        ActiveSender::P2 if !skipping || is_menu(text) => {
            let screen = match write.picked_desk_currency()? {
                None => Some(P2Screen::DeskCurrencyPick {
                    shown: stored == Some(setup::STORED_PICK),
                }),
                Some(currency) => stored.and_then(|stored| P2Screen::from_stored(stored, currency)),
            };
            let files = &message.files;
            let (screen, reply) = p2(screen, text, files, number, write, oracle, electrum)?;
            Answer {
                screen: Some(screen.stored()),
                reply: Some(reply.into_message()),
                file: None,
            }
        }
        ActiveSender::P1(onboarding) if !skipping || is_wake(text) => {
            let screen =
                stored.and_then(|stored| P1Screen::from_stored(stored, onboarding.as_ref()));
            let answer = match &onboarding {
                Some(onboarding) if is_wake(text) => P1Answer::shows(P1Screen::Step(onboarding)),
                None if skipping => P1Answer::shows(screen.unwrap_or(P1Screen::Main)),
                _ => p1(screen, text, number, write, oracle, clock)?,
            };
            if let (Some(step), Some(onboarding)) = (answer.answered, &onboarding) {
                write.answered_step(onboarding.p1, step, now)?;
            }
            answer.in_currency(write.desk_currency()?)
        }
        ActiveSender::P2 | ActiveSender::P1(_) => stays(),
    })
}

fn p2_main_menu(write: &Write<'_>) -> Result<ScreenText, Error> {
    let lots = write.lots()?;
    let open = sale::open_sales(&lots).count();
    let payouts = payouts::count(&lots);
    let inventory = inventory::count(&lots);
    let friends = friends::count(write)?;
    let rows = format!(
        "1. Open sales ({open})\n\
         2. Payouts ({payouts})\n\
         3. Inventory ({inventory})\n\
         4. Friends ({friends})\n\
         5. Reports\n\
         6. Desk"
    );
    Ok(ScreenText::new("", rows))
}

fn p2(
    screen: Option<P2Screen>,
    text: &str,
    files: &[File],
    own: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
    electrum: Option<&super::payout::InWrite<'_, impl ElectrumRpc>>,
) -> Result<(P2Screen, ScreenText), Error> {
    let now = oracle.now;
    let main = |write: &Write<'_>| Ok::<_, Error>((P2Screen::Main, p2_main_menu(write)?));
    Ok(match (screen, text) {
        (Some(P2Screen::DeskCurrencyPick { shown }), _) => setup::pick(shown, text, write)?,
        _ if is_menu(text) => main(write)?,
        (Some(P2Screen::Setup(prompt)), _) => prompt.answer(text, write, now)?,
        (Some(P2Screen::Main), "1") => open_sales::open(write)?,
        (Some(P2Screen::Main), "2") => {
            let (screen, reply) = payouts::open();
            (P2Screen::Payouts(screen), reply)
        }
        (Some(P2Screen::Main), "3") => {
            let (screen, reply) = inventory::open(write)?;
            (P2Screen::Inventory(screen), reply)
        }
        (Some(P2Screen::Main), "4") => {
            let (screen, reply) = friends::open(write)?;
            (P2Screen::Friends(screen), reply)
        }
        (Some(P2Screen::Main), "6") => {
            let (screen, reply) = desk::open();
            (P2Screen::Desk(screen), reply)
        }
        (Some(P2Screen::Main), "5") => (
            P2Screen::Main,
            p2_main_menu(write)?.below(TO_BE_IMPLEMENTED),
        ),
        (Some(P2Screen::Main) | None, _) => main(write)?,
        (Some(P2Screen::Inventory(screen)), _) => {
            match screen.answer(text, files, write, now, electrum)? {
                Some((screen, reply)) => (P2Screen::Inventory(screen), reply),
                None => main(write)?,
            }
        }
        (Some(P2Screen::Friends(screen)), _) => match screen.answer(text, files, write, now)? {
            Some((screen, reply)) => (P2Screen::Friends(screen), reply),
            None => main(write)?,
        },
        (Some(P2Screen::Desk(screen)), _) => match screen.answer(text, own, write, oracle)? {
            Some((screen, reply)) => (P2Screen::Desk(screen), reply),
            None => main(write)?,
        },
        (Some(P2Screen::OpenSales(screen)), _) => screen.answer(text, write, now)?,
        (Some(P2Screen::Payouts(screen)), _) => screen.answer(text, write, now, electrum)?,
    })
}

fn p1<'a>(
    screen: Option<P1Screen<'a>>,
    text: &str,
    number: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
    clock: &impl Clock,
) -> Result<P1Answer<'a>, Error> {
    if is_wake(text) {
        let pay = buy::open_sale_screen(number, write)?;
        return Ok(P1Answer::shows(pay.map_or(P1Screen::Main, P1Screen::Buy)));
    }
    Ok(match (screen.clone(), text) {
        (Some(P1Screen::Step(onboarding)), _) if onboarding::answers(onboarding, text) => {
            let (screen, reply) = match onboarding.step.next() {
                Some(next) => (screen, onboarding::step(onboarding, next)),
                None => (None, ScreenText::new(onboarding::FINISHED, "")),
            };
            P1Answer {
                screen,
                reply: Some(Reply::Text(reply)),
                answered: Some(onboarding.step),
            }
        }
        (Some(P1Screen::Main), "0") => P1Answer::replies(None, ScreenText::new(BACK_REPLY, "")),
        (Some(P1Screen::Main), "1") => buy::open(number, write, oracle)?,
        (Some(P1Screen::Main), "2") => {
            P1Answer::replies(screen, check_price(number, write, oracle)?)
        }
        (Some(P1Screen::Main), "3") => purchases::open(number, write, clock)?,
        (Some(P1Screen::Main), "4") => P1Answer::shows(P1Screen::Faq),
        (Some(P1Screen::Main), "5") => P1Answer::shows(P1Screen::More),
        (Some(P1Screen::Main), "6" | "7" | "8" | "9") | (Some(P1Screen::More), "0") => {
            P1Answer::shows(P1Screen::Main)
        }
        (Some(P1Screen::More), "1") => {
            P1Answer::replies(screen, ScreenText::new(TO_BE_IMPLEMENTED, MORE_MENU))
        }
        (Some(P1Screen::More), _) if is_digit(text) => P1Answer::shows(P1Screen::More),
        (Some(P1Screen::Buy(buy)), _) => buy.answer(text, number, write, oracle)?,
        (Some(P1Screen::Purchases(purchases)), _) => {
            purchases.answer(text, number, write, clock)?
        }
        (Some(P1Screen::Faq), _) => faq::answer(text, number, write, oracle.now)?,
        (Some(P1Screen::Offer(offer)), _) => offer.answer(text, number, write, oracle.now)?,
        (Some(P1Screen::Main | P1Screen::More | P1Screen::Step(_)) | None, _) => {
            P1Answer::stays(screen)
        }
    })
}

/// Check bitcoin price: spot, this P1's price at the base premium, the base premium, and the
/// premium before a further buy, then the P1 main menu.
fn check_price(
    number: &SignalNumber,
    write: &mut Write<'_>,
    oracle: SpotSource<'_, impl PriceOracle>,
) -> Result<ScreenText, Error> {
    let premium = p1_premium(number, write, &write.lots()?, oracle.now)?;
    let Some(spot) = oracle.spot(write)? else {
        return Ok(ScreenText::new(NO_PRICE, P1_MAIN_MENU));
    };
    let currency = write.desk_currency()?;
    let base_premium = premium.base_premium();
    let above = format!(
        "{}\nYour price: {} per bitcoin, at your base premium\nBase premium: {base_premium}\n\
        Premium now: {}, on a 30-day volume of {}",
        spot_line(spot, currency),
        currency.show(spot.marked_up(base_premium).nearest_per_bitcoin()),
        premium.current(),
        currency.show(premium.purchased_in_the_30_days()),
    );
    Ok(ScreenText::new(above, P1_MAIN_MENU))
}

fn p1_premium(
    number: &SignalNumber,
    write: &Write<'_>,
    lots: &[(LotId, Lot)],
    now: Time,
) -> Result<P1Premium, Error> {
    let p1 = write.p1(number)?;
    let p1 = p1.expect("the menu answers only a recorded P1");
    let id = write.p1_id(number)?.expect("a recorded P1 has an id");
    let currency = write.desk_currency()?;
    Ok(P1Premium::new(p1.base_premium, id, lots, now, currency))
}

fn spot_line(spot: FiatPerBitcoin, currency: Currency) -> String {
    format!(
        "Spot: {} per bitcoin",
        currency.show(spot.nearest_per_bitcoin())
    )
}

fn is_wake(text: &str) -> bool {
    text.eq_ignore_ascii_case("trade") || text.eq_ignore_ascii_case("buy")
}

fn is_menu(text: &str) -> bool {
    text.eq_ignore_ascii_case("menu")
}
