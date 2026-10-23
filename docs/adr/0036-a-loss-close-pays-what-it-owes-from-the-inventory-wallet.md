# A loss close pays what it owes from the inventory wallet

A lot closed at a loss still owes its sale allocations and entered acquisition fee, so it asks for the acquisition fee, the payout acknowledgements it owes, and, when it owes a custody-reserve payout, the reserve address, and pays those owed amounts in full from the inventory wallet. When nothing in the lot remains to withhold, the acquisition fee and the on-chain fees come from other sats in that wallet as negative P2 profit sats, and referral commission sats are 0. The lot does not lock because the purchase cost is still short, superseding [ADR-0035](0035-a-lot-closed-at-a-loss-does-not-return-a-custody-reserve-payout.md).

## Considered options

- Return no custody-reserve payout. The owed sats would stay in the inventory wallet with no move.
- Call the loss close settlement pending. Recovered fiat is short of the purchase cost.
