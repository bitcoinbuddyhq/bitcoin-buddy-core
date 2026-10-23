# A recovered lot pays an uncovered custody-reserve fee from other inventory-wallet sats

A recovered lot can owe a custody-reserve payout whose on-chain fee is larger than the sats left after sale allocations and payout-batch fees. The outputs stay paid in full, while the part of that fee and any entered acquisition fee the lot cannot cover come from other inventory-wallet sats as negative P2 profit sats ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md), [ADR-0036](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)). The lot still locks when P2 acknowledges the broadcast, and gross profit sats and referral commission sats are specified in [lot](../spec/lot.md).

## Considered options

- Leave the payout unsent until the lot can cover the fee. The custodial sats would wait.
- Reduce an output by the fee. Those outputs are paid in full.
