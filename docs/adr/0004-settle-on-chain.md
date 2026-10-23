---
status: accepted
---

# 0004 — Settle on-chain, not Lightning

[`idea.md`](../inputs/idea.md) settled every sale over Lightning with BOLT11 invoices to avoid UTXO, fee, and address handling. BB settles on-chain instead and leaves Lightning out of scope. That lets P2 hold exact custodial sats for P1s who have no wallet yet ([ADR-0001](0001-keep-custody-with-p2.md)) and pay everyone from one inventory wallet, at the cost of on-chain fees, confirmation delay, and address handling.
