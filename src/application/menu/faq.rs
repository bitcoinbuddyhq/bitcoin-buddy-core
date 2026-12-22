use super::{P1Answer, P1Screen, ScreenText, is_digit};

pub(super) const MENU: &str = "\
1. Premium
2. Privacy
3. SIP
0. Go back";

const PREMIUM: &str =
    "Your premium is your base premium plus a volume adjustment, and at least 1%.";
const PRIVACY: &str = "This desk runs on my phone. Anything else stays a chat with me.";
const SIP: &str = "A SIP is a recurring buy. Ask me and I'll set one up.";

pub(super) fn answer(text: &str) -> P1Answer<'static> {
    let answers = |line| P1Answer::replies(Some(P1Screen::Faq), ScreenText::new(line, MENU));
    match text {
        "0" => P1Answer::shows(P1Screen::Main),
        "1" => answers(PREMIUM),
        "2" => answers(PRIVACY),
        "3" => answers(SIP),
        _ if is_digit(text) => P1Answer::shows(P1Screen::Faq),
        _ => P1Answer::stays(Some(P1Screen::Faq)),
    }
}
