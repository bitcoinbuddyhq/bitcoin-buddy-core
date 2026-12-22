use bitcoin_buddy::application::Bb;
use bitcoin_buddy::ports::ElectrumRpc;

/// `bb` with the Electrum plugin on, asking `daemon`.
pub fn electrum_on<D: ElectrumRpc>(bb: Bb, daemon: D) -> Bb<D> {
    let mut bb = bb.with_electrum(daemon);
    bb.turn_on_electrum().unwrap();
    bb
}
