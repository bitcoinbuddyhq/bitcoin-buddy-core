# P2 gives the reserve address when the payout is returned

The custody reserve is one fresh external address P2 maintains. BB stores no seed and does not watch that address ([ADR-0001](0001-keep-custody-with-p2.md)). P2 gives the address for that lot's custody-reserve payout, so a lot that has no such payout never carries an address, and the address is fresh at the move. BB records the address when P2 gives it. With the plugin off, the manual payout is returned on that call when the payout is already due, and otherwise when the last payout batch is acknowledged. With the plugin on, `send_payout` sends when the payout becomes due.

## Considered options

- Record the address when the lot is recorded. A lot that never has a custody-reserve payout would still carry one, and the address would sit for the life of the lot.
- Derive an inventory-wallet address. That puts the reserve on the wallet whose seed BB does not hold, and the reserve would no longer be external.
