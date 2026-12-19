use bitcoin_buddy::application::Bb;
use bitcoin_buddy::domain::lot::LotId;
use bitcoin_buddy::ports::ElectrumRpc;

/// A payout batch, as its lot and each output's address and sats.
pub type Batch = (LotId, Vec<(String, u128)>);

/// Each payout batch P2 has not acknowledged, lot by lot.
pub fn batches(bb: &Bb<impl ElectrumRpc>) -> Vec<Batch> {
    let lots = bb.lots().unwrap();
    let batches = lots.iter().flat_map(|(id, lot)| {
        let batches = lot.unacknowledged_payout_batches();
        batches.map(|(_, outputs)| {
            let outputs = outputs.into_iter();
            let outputs = outputs.map(|output| (output.address.to_string(), output.sats.get()));
            (*id, outputs.collect())
        })
    });
    batches.collect()
}

pub fn batch(lot: LotId, outputs: &[(&str, u128)]) -> Batch {
    let outputs = outputs.iter();
    let outputs = outputs.map(|(address, sats)| ((*address).to_owned(), *sats));
    (lot, outputs.collect())
}
