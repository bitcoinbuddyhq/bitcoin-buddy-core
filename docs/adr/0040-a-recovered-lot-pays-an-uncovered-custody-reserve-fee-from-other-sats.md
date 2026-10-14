# A recovered lot pays an uncovered custody-reserve fee from other inventory-wallet sats

A recovered lot can owe a custody-reserve payout whose mining fee is larger than the sats left after sale allocations and payout-batch fees. The outputs stay paid in full. The part of that fee the lot cannot cover comes from other inventory-wallet sats and is negative P2 profit, as on a loss close ([ADR-0036](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)). An entered acquisition fee that the lot cannot withhold also comes from those other sats and leaves on the payout ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md)). Gross profit sats are that negative figure, so referral commission sats are 0. The lot still locks when P2 acknowledges the broadcast.

## Considered options

- Leave the payout unsent until the lot can cover the fee. The custodial sats would wait.
- Reduce an output by the fee. Those outputs are paid in full.
