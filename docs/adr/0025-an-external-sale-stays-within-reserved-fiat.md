# 0025 — An external sale stays within the purchase cost left after reserved fiat

An external sale's fiat is recovered when P2 records it. That fiat fits in the purchase cost left after recovered fiat and reserved fiat, so the two together stay within the purchase cost ([ADR-0002](0002-lock-lots-at-exact-cost-recovery.md)). A closing lot has nothing left, so the external sale does not record.

## Considered options

- Cap the fiat at the purchase cost minus recovered fiat only. Reserved fiat could then push the sum past the purchase cost.
- Call an external sale a sale, so a closing lot's "no new sales" covers it. An external sale has no P1.
