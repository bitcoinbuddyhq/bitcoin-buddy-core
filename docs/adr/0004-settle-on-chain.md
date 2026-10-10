---
status: proposed
---

# 0004 — Settle on-chain, not Lightning

[`idea.md`](../inputs/idea.md) settled every sale over Lightning with BOLT11 invoices to avoid UTXO, fee, and address handling. BB settles on-chain instead and leaves Lightning out of scope. A payout batch ([ADR-0011](0011-one-payout-batch-per-lot.md)) and a custody-reserve payout are on-chain transactions from the inventory wallet. The custody-reserve payout moves the withheld acquisition fee with the custodial sats to one reserve address ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md), [ADR-0012](0012-one-reserve-address-for-the-fee-and-custodial-sats.md)). Each known fee counts against that lot's profit sats ([ADR-0002](0002-lock-lots-at-exact-cost-recovery.md)). This lets P2 hold exact custodial sats for P1s who have no wallet yet ([ADR-0001](0001-keep-custody-with-p2.md)) and pay everyone from one inventory wallet, at the cost of mining fees, confirmation delay, and address handling.
