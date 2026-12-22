use super::ScreenText;
use crate::adapters::sqlite::Onboarding;
use crate::domain::OnboardingStep::{self, Fifth, First, Fourth, Second, Third};
use crate::domain::lot::CustodyMode::{self, Custody, SelfCustody};

/// The reply to the fifth step's reply. No screen is open after it.
pub(super) const FINISHED: &str =
    "You're set. trade or buy opens the menu. Anything else stays a chat with me.";

/// One disclaimer, and the reply that answers it.
#[derive(Clone, Copy)]
struct Disclaimer {
    text: &'static str,
    reply: &'static str,
}

/// Each step's disclaimer. Only the fifth, who holds the bitcoin, depends on the custody mode.
const fn disclaimer(step: OnboardingStep, custody_mode: CustodyMode) -> Disclaimer {
    let (text, reply) = match (step, custody_mode) {
        (First, _) => (
            "Buy the same amount every month (a SIP). Don't time the market: buying low to sell high usually ends the other way round.",
            "SIP",
        ),
        (Second, _) => (
            "Bitcoin can fall 70% or more and stay below your buy price for years. Put in only money you won't need for four years. Nobody can promise returns, me included.",
            "4 years",
        ),
        (Third, _) => (
            "Bitcoin, not crypto. Other coins are gambling. Retiring early is a long-term hope, not a promise.",
            "Bitcoin only",
        ),
        (Fourth, _) => (
            "Talk about bitcoin only on Signal. Look it up over a VPN or Tor.",
            "Signal only",
        ),
        (Fifth, Custody) => ("I hold your bitcoin until you ask for it.", "You hold it"),
        (Fifth, SelfCustody) => (
            "You hold your bitcoin. Lose the key, lose the bitcoin.",
            "I hold it",
        ),
    };
    Disclaimer { text, reply }
}

/// No two steps take the same reply, compared as the wake words compare. The build fails
/// otherwise.
const _: () = assert!(distinct_replies(Custody) && distinct_replies(SelfCustody));

const fn distinct_replies(custody_mode: CustodyMode) -> bool {
    let mut earlier = Some(First);
    while let Some(step) = earlier {
        let reply = disclaimer(step, custody_mode).reply;
        let mut later = step.next();
        while let Some(other) = later {
            if reply.eq_ignore_ascii_case(disclaimer(other, custody_mode).reply) {
                return false;
            }
            later = other.next();
        }
        earlier = step.next();
    }
    true
}

/// Whether `text`, already trimmed, is the reply to the step `onboarding` is at.
pub(super) fn answers(onboarding: &Onboarding, text: &str) -> bool {
    text.eq_ignore_ascii_case(disclaimer(onboarding.step, onboarding.custody_mode).reply)
}

/// `step`'s message for `onboarding`'s P1. The first opens with that P1's display name.
pub(super) fn step(onboarding: &Onboarding, step: OnboardingStep) -> ScreenText {
    let Disclaimer { text, reply } = disclaimer(step, onboarding.custody_mode);
    let body = format!("{}/5 {text}\nReply: {reply}", step.number());
    let message = match step {
        First => format!(
            "{}, welcome to bitcoin.\nGovernments would rather you didn't hold it. Five things \
            before your first buy.\n\n{body}",
            onboarding.display_name
        ),
        Second | Third | Fourth | Fifth => body,
    };
    ScreenText::new(message, "")
}
