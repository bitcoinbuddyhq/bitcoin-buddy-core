use alloc::string::String;
use alloc::vec::Vec;
use core::str::FromStr;

use sha2::{Digest, Sha256};

/// What follows the version of a transaction that has witness data.
const WITNESS_MARKER_AND_FLAG: [u8; 2] = [0, 1];
const OUTPUT_INDEX_LEN: usize = 4;
const SEQUENCE_LEN: usize = 4;
const SATS_LEN: usize = 8;

/// What BB reads of a whole bitcoin transaction, with or without witness data.
///
/// `FromStr` takes the transaction in hex, and is the only constructor. It checks no signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    txid: String,
    spends: Vec<String>,
}

/// A text that is not a [`Transaction`], such as an unsigned one in base64, or one cut short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotATransaction;

impl Transaction {
    #[must_use]
    pub fn txid(&self) -> &str {
        &self.txid
    }

    /// The txid of each transaction this one spends an output of, once each, in input order.
    pub fn spends(&self) -> impl Iterator<Item = &str> {
        self.spends.iter().map(String::as_str)
    }

    fn read(bytes: &[u8]) -> Option<Self> {
        let mut rest = Unread(bytes);
        let version = rest.array::<4>()?;
        let has_witness = rest.0.starts_with(&WITNESS_MARKER_AND_FLAG);
        if has_witness {
            rest.skip(WITNESS_MARKER_AND_FLAG.len())?;
        }
        let from_inputs = rest.0;
        let inputs = rest.compact_size()?;
        let mut spends = Vec::new();
        for _ in 0..inputs {
            let spent = txid(rest.array()?);
            rest.skip(OUTPUT_INDEX_LEN)?;
            rest.skip_sized()?;
            rest.skip(SEQUENCE_LEN)?;
            if !spends.contains(&spent) {
                spends.push(spent);
            }
        }
        let outputs = rest.compact_size()?;
        for _ in 0..outputs {
            rest.skip(SATS_LEN)?;
            rest.skip_sized()?;
        }
        let inputs_and_outputs = from_inputs.strip_suffix(rest.0)?;
        if has_witness {
            for _ in 0..inputs {
                for _ in 0..rest.compact_size()? {
                    rest.skip_sized()?;
                }
            }
        }
        let lock_time = rest.array::<4>()?;
        if inputs == 0 || outputs == 0 || !rest.0.is_empty() {
            return None;
        }
        // A txid leaves out the witness data, and its marker and flag.
        let hash = Sha256::new()
            .chain_update(version)
            .chain_update(inputs_and_outputs)
            .chain_update(lock_time)
            .finalize();
        Some(Self {
            txid: txid(Sha256::digest(hash).into()),
            spends,
        })
    }
}

impl FromStr for Transaction {
    type Err = NotATransaction;

    fn from_str(hex: &str) -> Result<Self, NotATransaction> {
        let bytes = from_hex(hex).ok_or(NotATransaction)?;
        Self::read(&bytes).ok_or(NotATransaction)
    }
}

/// The bytes not read yet. Each read gives none past the end, so a count that the bytes do not
/// hold ends the read.
struct Unread<'a>(&'a [u8]);

impl Unread<'_> {
    fn array<const LEN: usize>(&mut self) -> Option<[u8; LEN]> {
        let (read, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(*read)
    }

    fn skip(&mut self, len: usize) -> Option<()> {
        self.0 = self.0.get(len..)?;
        Some(())
    }

    /// A count or a length, only in its shortest form, as the network takes it.
    fn compact_size(&mut self) -> Option<u64> {
        let (size, least): (u64, u64) = match self.array()? {
            [0xfd] => (u16::from_le_bytes(self.array()?).into(), 0xfd),
            [0xfe] => (u32::from_le_bytes(self.array()?).into(), 0x1_0000),
            [0xff] => (u64::from_le_bytes(self.array()?), 0x1_0000_0000),
            [size] => (size.into(), 0),
        };
        (least <= size).then_some(size)
    }

    /// Skips a script or a witness item, which its length comes before.
    fn skip_sized(&mut self) -> Option<()> {
        let len = self.compact_size()?;
        self.skip(usize::try_from(len).ok()?)
    }
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let (pairs, []) = text.as_bytes().as_chunks() else {
        return None;
    };
    let digit = |digit: u8| char::from(digit).to_digit(16);
    let bytes = pairs.iter().map(|[high, low]| {
        let byte = digit(*high)? * 16 + digit(*low)?;
        u8::try_from(byte).ok()
    });
    bytes.collect()
}

/// A txid is written with its last byte first.
fn txid(hash: [u8; 32]) -> String {
    let digits = hash.iter().rev().flat_map(|byte| [byte >> 4, byte & 0xf]);
    let digits = digits.map(|digit| char::from_digit(digit.into(), 16));
    digits
        .collect::<Option<_>>()
        .expect("4 bits are a hex digit")
}
