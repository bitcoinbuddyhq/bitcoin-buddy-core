use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;

use bech32::segwit::{self, VERSION_0, VERSION_1};
use sha2::{Digest, Sha256};

const BASE58: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const LEGACY_LEN: usize = 25;
const P2PKH: u8 = 0x00;
const P2SH: u8 = 0x05;

/// A bitcoin mainnet address: a `bc1` address of segwit version 0 or 1, or a legacy address that
/// starts with `1` or `3`, whose checksum holds ([ADR-0081](../../docs/adr/0081-check-a-mainnet-address-in-the-domain-crate.md)).
///
/// `FromStr` is the only constructor, so a value of this type is one. A `bc1` address is kept in
/// lowercase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainnetAddress(String);

/// A text that is not a [`MainnetAddress`], such as a testnet address or a Lightning invoice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAMainnetAddress;

impl MainnetAddress {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for MainnetAddress {
    type Err = NotAMainnetAddress;

    fn from_str(text: &str) -> Result<Self, NotAMainnetAddress> {
        let lower = text.to_ascii_lowercase();
        let address = if lower.starts_with("bc1") {
            is_segwit(text).then_some(Self(lower))
        } else {
            is_legacy(text).then(|| Self(text.to_owned()))
        };
        address.ok_or(NotAMainnetAddress)
    }
}

impl fmt::Display for MainnetAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The crate checks bech32 for version 0, bech32m for version 1, and the program lengths of
/// version 0. Version 1 is a taproot output, a 32-byte program.
fn is_segwit(text: &str) -> bool {
    let Ok((hrp, version, program)) = segwit::decode(text) else {
        return false;
    };
    hrp.is_valid_on_mainnet()
        && (version == VERSION_0 || version == VERSION_1 && program.len() == 32)
}

fn is_legacy(text: &str) -> bool {
    let Some(bytes) = base58(text) else {
        return false;
    };
    let version = match text.as_bytes().first() {
        Some(b'1') => P2PKH,
        Some(b'3') => P2SH,
        _ => return false,
    };
    let (body, checksum) = bytes.split_at(LEGACY_LEN - 4);
    body.first() == Some(&version) && Sha256::digest(Sha256::digest(body))[..4] == *checksum
}

fn base58(text: &str) -> Option<[u8; LEGACY_LEN]> {
    let mut bytes: Vec<u8> = Vec::new();
    for digit in text.bytes() {
        let mut carry = BASE58.iter().position(|&c| c == digit)?;
        for byte in &mut bytes {
            carry += usize::from(*byte) * 58;
            *byte = u8::try_from(carry % 256).ok()?;
            carry /= 256;
        }
        while carry > 0 {
            bytes.push(u8::try_from(carry % 256).ok()?);
            carry /= 256;
        }
    }
    let zeros = text.bytes().take_while(|&c| c == b'1').count();
    bytes.extend(core::iter::repeat_n(0, zeros));
    bytes.reverse();
    bytes.try_into().ok()
}
