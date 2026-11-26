use crate::SignalNumber;

/// Who a message is from. P2 writes only in Note to Self.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sender {
    /// A message in Note to Self on the account the bot runs as.
    P2(SignalNumber),
    /// Any other Signal number. It is a P1 only once P2 has added it.
    Other(SignalNumber),
}

impl Sender {
    /// Where the reply goes. For P2 it is Note to Self.
    #[must_use]
    pub const fn number(&self) -> &SignalNumber {
        match self {
            Self::P2(number) | Self::Other(number) => number,
        }
    }
}
