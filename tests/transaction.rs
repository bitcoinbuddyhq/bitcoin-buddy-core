//! What BB reads of a signed payout transaction: its txid, and the transactions it spends from.

use bitcoin_buddy::domain::{NotATransaction, Transaction};

const FIRST: &str = "0200000000010111111111111111111111111111111111111111111111111111111111111111110000000000fdffffff0280bb000000000000160014751e76e8199196d454941c45d1b3a323f1433bd650c3000000000000160014311564348890e005880a9bc834aaa5884f1b593201010100000000";
const FIRST_TXID: &str = "50c3a3f0ae043385c5b0e9514d4dbab67cdd01305fb489f7d48a4c28316144e4";
const DEPOSIT_TXID: &str = "1111111111111111111111111111111111111111111111111111111111111111";

/// It spends the change of `FIRST`.
const SECOND: &str = "02000000000101e4446131284c8ad4f789b45f3001dd7cb6ba4d4d51e9b0c5853304aef0a3c3500000000000fdffffff02204e000000000000160014e8df018c7e326cc253faac7e46cdc51e68542c429065000000000000160014751e76e8199196d454941c45d1b3a323f1433bd601010100000000";
const SECOND_TXID: &str = "238c399aecb9153d0f2f66fe26879a37782b066e692a521d67c5790fd0d624c2";

/// The first transaction of mainnet block 170. It has no witness data.
const LEGACY: &str = "0100000001c997a5e56e104102fa209c6a852dd90660a20b2d9c352423edce25857fcd3704000000004847304402204e45e16932b8af514961a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522ec8eca07de4860a4acdd12909d831cc56cbbac4622082221a8768d1d0901ffffffff0200ca9a3b00000000434104ae1a62fe09c5f51b13905f07f06b99a2f7159b2225f374cd378d71302fa28414e7aab37397f554a7df5f142c21c1b7303b8a0626f1baded5c72a704f7e6cd84cac00286bee0000000043410411db93e1dcdb8a016b49840f8c53bc1eb68a382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf9744464f82e160bfa9b8b64f9d4c03f999b8643f656b412a3ac00000000";
const LEGACY_TXID: &str = "f4184fc596403b9d638783cf57adfe4c75c605f6356fbc91338530e9831e9e16";
const LEGACY_SPENDS: &str = "0437cd7f8525ceed2324359c2d0ba26006d92d856a9c20fa0241106ee5a597c9";

/// Its txid, and the txids it spends from.
type Read = (String, Vec<String>);

fn read(hex: &str) -> Result<Read, NotATransaction> {
    let transaction: Transaction = hex.parse()?;
    let spends = transaction.spends().map(str::to_owned).collect();
    Ok((transaction.txid().to_owned(), spends))
}

fn one_input(txid: &str, spends: &str) -> Read {
    (txid.to_owned(), vec![spends.to_owned()])
}

#[test]
fn a_transaction_with_witness_data_gives_its_txid_and_the_transaction_it_spends_from() {
    assert_eq!(read(FIRST), Ok(one_input(FIRST_TXID, DEPOSIT_TXID)));
}

#[test]
fn a_transaction_that_spends_the_change_of_another_gives_that_one_s_txid() {
    assert_eq!(read(SECOND), Ok(one_input(SECOND_TXID, FIRST_TXID)));
}

#[test]
fn a_transaction_with_no_witness_data_gives_its_txid_and_the_transaction_it_spends_from() {
    assert_eq!(read(LEGACY), Ok(one_input(LEGACY_TXID, LEGACY_SPENDS)));
}

#[test]
fn two_inputs_from_one_transaction_give_its_txid_once() {
    let input = |output| format!("{}{output:02x}00000000fdffffff", "11".repeat(32));
    let (first, second) = (input(0), input(1));
    let output = "50c3000000000000160014311564348890e005880a9bc834aaa5884f1b5932";
    let hex = format!("0200000002{first}{second}01{output}00000000");
    let spends = read(&hex).map(|(_, spends)| spends);
    assert_eq!(spends, Ok(vec![DEPOSIT_TXID.to_owned()]));
}

#[test]
fn a_transaction_cut_short_anywhere_is_refused() {
    for whole in [FIRST, LEGACY] {
        let taken: Vec<_> = (0..whole.len())
            .filter(|end| read(&whole[..*end]).is_ok())
            .collect();
        assert_eq!(taken, [0; 0], "of {} digits", whole.len());
    }
}

#[test]
fn a_transaction_with_a_byte_after_it_is_refused() {
    for whole in [FIRST, LEGACY] {
        assert_eq!(read(&format!("{whole}00")), Err(NotATransaction));
    }
}

#[test]
fn a_text_that_is_not_hex_is_refused() {
    let one_digit_changed = FIRST.replacen("fd", "fg", 1);
    for text in ["", "cHNidP8fixture", "é", &one_digit_changed] {
        assert_eq!(read(text), Err(NotATransaction), "{text}");
    }
}

#[test]
fn a_count_or_a_length_past_the_end_is_refused() {
    let input = format!("{}00000000", "11".repeat(32));
    for hex in [
        "02000000ffffffffffffffffff".to_owned(),
        format!("0200000001{input}ffffffffffffffffff"),
        format!("0200000001{input}00ffffffffffffffffffffffffff"),
        "020000000001ffffffffffffffffff".to_owned(),
    ] {
        assert_eq!(read(&hex), Err(NotATransaction), "{hex}");
    }
}

#[test]
fn a_transaction_with_no_input_or_no_output_is_refused() {
    let input = format!("{}0000000000fdffffff", "11".repeat(32));
    let output = "e80300000000000000";
    for hex in [
        // Two outputs, because no input and one output start as the witness marker and flag do.
        format!("020000000002{output}{output}00000000"),
        format!("0200000001{input}0000000000"),
    ] {
        assert_eq!(read(&hex), Err(NotATransaction), "{hex}");
    }
}

/// The network refuses one too, and its txid would be another.
#[test]
fn a_count_longer_than_it_needs_to_be_is_refused() {
    let longer = LEGACY.replacen("0100000001", "01000000fd0100", 1);
    assert_eq!(read(&longer), Err(NotATransaction));
}
