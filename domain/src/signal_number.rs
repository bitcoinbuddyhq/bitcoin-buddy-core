use alloc::borrow::ToOwned;
use alloc::string::String;
use core::fmt;
use core::str::FromStr;

/// The E.164 number Signal uses for a person.
///
/// It is `+`, then 1 to 15 digits, the first not `0`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignalNumber(String);

impl SignalNumber {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for SignalNumber {
    type Err = SignalNumberError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let e164 = text.strip_prefix('+').is_some_and(|digits| {
            (1..=15).contains(&digits.len())
                && !digits.starts_with('0')
                && digits.bytes().all(|byte| byte.is_ascii_digit())
        });
        if e164 {
            Ok(Self(text.to_owned()))
        } else {
            Err(SignalNumberError(text.to_owned()))
        }
    }
}

impl fmt::Display for SignalNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A text that is not a [`SignalNumber`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalNumberError(String);

impl fmt::Display for SignalNumberError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a Signal number: +, then 1 to 15 digits, the first not 0",
            self.0
        )
    }
}

impl core::error::Error for SignalNumberError {}
