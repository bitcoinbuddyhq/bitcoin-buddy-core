---
status: proposed
---

# 0004 — Settle on-chain, not Lightning

[`idea.md`](../inputs/idea.md) settled every trade over Lightning with BOLT11 invoices to avoid UTXO, fee, and address handling. BB settles on-chain instead and leaves Lightning out of scope: every self-custody payout and custody-reserve payout is an on-chain transaction from the inventory wallet, and its fee counts against the lot's profit sats ([ADR-0002](0002-lock-lots-at-exact-cost-recovery.md)). This lets P2 hold exact custodial sats for P1s who have no wallet yet ([ADR-0001](0001-keep-custody-with-p2.md)) and pay everyone from one external wallet, at the cost of per-payout fees, confirmation delay, and address handling.
