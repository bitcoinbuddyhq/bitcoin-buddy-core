# P2 gives the reserve address for the custody-reserve payout

The custody reserve is one fresh external address P2 maintains, and BB stores no seed and does not watch that address ([ADR-0001](0001-keep-custody-with-p2.md)). P2 gives the reserve address only for a lot that owes a custody-reserve payout, so a lot that has none never carries an address. BB records the address when P2 gives it, and when that payout is returned or sent is specified in [payouts](../spec/payouts.md).

## Considered options

- Record the address when the lot is recorded. A lot that never has a custody-reserve payout would still carry one, and the address would sit for the life of the lot.
- Derive an inventory-wallet address. That puts the reserve on the wallet whose seed BB does not hold, and the reserve would no longer be external.
