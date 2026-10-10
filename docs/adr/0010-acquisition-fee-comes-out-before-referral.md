# Take the acquisition fee out before referral commission

Net sats are the sats that arrived, so the acquisition fee is already absent from that figure and the lot has no record of the amount ([ADR-0008](0008-net-sats-after-the-acquisition-fee.md)). P2 enters one total in sats while the lot is closing:

1. Up to that total is withheld from the sats left after sale allocations, payout-batch fees, and the custody-reserve payout fee.
2. The withheld sats are paid to P2 by moving with that lot's custodial sats to one fresh external reserve address P2 maintains ([ADR-0012](0012-one-reserve-address-for-the-fee-and-custodial-sats.md)), sharing that payout's mining fee, so at lock the inventory wallet holds gross profit only.
3. Referral commission is allocated from the gross profit that remains: it is a share of P2's margin, and the referring P1 did not pay this fee.

## Considered options

- Allocate referral commission from the full remainder and ignore the fee. The referrer is then paid from sats that reimburse a cost only P2 paid.
- Fold the fee into the fiat purchase cost. That cost does not change the sat pool the commission is taken from.
- Leave the withheld sats in the inventory wallet, apart from gross profit. Lock would then hold more than gross profit.
- Pay P2 in a separate transaction. That adds a mining fee.

## Consequences

1. The fee does not reduce saleable sats; a sale can still take them.
2. A fee that covers the remainder leaves gross profit at zero.
3. A cancellation can return the lot to open; the entered fee stays, because it describes the acquisition.
4. A lot with no custodial sats but a nonzero withheld fee still has this payout, to that reserve address; the lot does not lock until that payout is acknowledged.
