---
status: superseded by ADR-0036
---

# A lot closed at a loss does not return a custody-reserve payout

Superseded by [ADR-0036](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).

A lot closes at a loss with no saleable sats and no open sale before its purchase cost is recovered, so it never reaches settlement pending and it does not lock. The custody-reserve payout stays the settlement-pending return ([ADR-0034](0034-p2-gives-the-reserve-address-for-the-custody-reserve-payout.md)). Send-later allocations and custodial sats stay in the inventory wallet ([ADR-0022](0022-p2-chooses-send-now-or-send-later.md)). A send-now allocation and a completed self-custody purchase still join that lot's payout batch. When that batch pays the lot's entire net sats, recording its on-chain fee is not settled.

## Considered options

- Return the custody-reserve payout on a loss close. Nothing remains after sale allocations, and a custody-reserve payout whose fee the lot cannot cover is not settled.
- Call the loss close settlement pending. Recovered fiat is short of the purchase cost.
