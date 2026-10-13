# A loss close pays what it owes from the inventory wallet

A lot closed at a loss still owes its sale allocations. It asks for the acquisition fee, the reserve address, and the payout acknowledgements a lock asks for, and it pays those allocations in full from the inventory wallet. When nothing in the lot remains to withhold, the acquisition fee and the mining fees come from other sats in that wallet. Those extra sats are negative P2 profit. Referral commission is 0. The lot does not lock, because the purchase cost is still short. This supersedes [ADR-0035](0035-a-lot-closed-at-a-loss-does-not-return-a-custody-reserve-payout.md).

## Considered options

- Return no custody-reserve payout. The owed sats would stay in the inventory wallet with no move.
- Call the loss close settlement pending. Recovered fiat is short of the purchase cost.
