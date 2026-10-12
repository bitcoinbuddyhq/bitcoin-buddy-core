# 0024 — An offered lot becomes settlement pending when its purchase cost is recovered

An offered lot is on offer for 24 hours. When accepted offers reserve the whole purchase cost, the lot is closing first ([ADR-0026](0026-a-filled-offered-lot-is-closing.md)). When recovered fiat equals the purchase cost, including an external sale recorded on that lot, the lot is settlement pending and stays there through the rest of the window, and lock waits until P2 has acknowledged the payout broadcasts it owes.

## Considered options

- Stay offered until the 24 hours end, then become open. A recovered lot would take new sales.
- Lock as soon as the fiat is confirmed. The payout broadcasts would still be unacknowledged.
