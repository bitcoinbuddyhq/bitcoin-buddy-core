use super::{P1Answer, P1Screen, ScreenText, is_digit, p1_premium};
use crate::adapters::sqlite::{Error, Write};
use crate::domain::SignalNumber;
use crate::domain::currency::Currency;
use crate::domain::lot::Time;
use crate::domain::money::SignedPercent;
use crate::domain::pricing::{MINIMUM_PREMIUM, P1Premium, VolumeTier, Volumes};

pub(super) const MENU: &str = "\
1. Premium
2. Privacy
3. SIP
0. Go back";

const PRIVACY: &str = "\
Privacy

This desk runs on my phone. It is an app on my device, not a cloud server.

• Signal encrypts our messages end to end.
• Your purchases stay in a database on my phone. If I back it up, the backup is encrypted.
• Bitcoin sent to your wallet moves on-chain, where anyone can see the transaction.
• Fiat goes to my account, and your bank or payment app can see it like any other transfer.

You already trust me in person. I see your Signal number and the details of each purchase.";

const SIP: &str = "A SIP is a recurring buy. Ask me and I'll set one up.";

pub(super) fn answer(
    text: &str,
    number: &SignalNumber,
    write: &Write<'_>,
    now: Time,
) -> Result<P1Answer<'static>, Error> {
    let answers = |above| P1Answer::replies(Some(P1Screen::Faq), ScreenText::new(above, MENU));
    Ok(match text {
        "0" => P1Answer::shows(P1Screen::Main),
        "1" => {
            let premium = p1_premium(number, write, &write.lots()?, now)?;
            answers(how_your_premium_works(premium, write.desk_currency()?))
        }
        "2" => answers(PRIVACY.to_owned()),
        "3" => answers(SIP.to_owned()),
        _ if is_digit(text) => P1Answer::shows(P1Screen::Faq),
        _ => P1Answer::stays(Some(P1Screen::Faq)),
    })
}

fn how_your_premium_works(premium: P1Premium, currency: Currency) -> String {
    let tiers = premium.tiers().map(|(tier, at)| {
        let VolumeTier {
            volumes,
            adjustment,
        } = tier;
        let volumes = match volumes {
            Volumes::Under(end) => format!("Under {}", currency.show(end)),
            Volumes::FromUnder(start, end) => {
                format!("{} to under {}", currency.show(start), currency.show(end))
            }
            Volumes::Through(start, last) => {
                format!("{} to {}", currency.show(start), currency.show(last))
            }
            Volumes::Above(last) => format!("Above {}", currency.show(last)),
        };
        let adjustment = if adjustment == SignedPercent::default() {
            "no change".to_owned()
        } else {
            adjustment.to_string()
        };
        format!("{volumes}: {adjustment}, so {at}\n")
    });
    format!(
        "How your premium works\n\n\
        Your base premium is {}. Your buys over 30 days adjust it, with the buy you are making \
        included:\n\n\
        {}\n\
        Your premium is never below {MINIMUM_PREMIUM}.\n\n\
        Your 30-day volume: {}\n\
        Your premium now: {}",
        premium.base_premium(),
        tiers.concat(),
        currency.show(premium.purchased_in_the_30_days()),
        premium.current(),
    )
}
