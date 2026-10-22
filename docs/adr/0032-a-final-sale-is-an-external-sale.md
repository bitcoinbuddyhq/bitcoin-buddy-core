# A final sale is an external sale

When the purchase cost left after recovered fiat and reserved fiat is below the default minimum buy, that remainder is below the amount P2 accepts for a sale a P1 opens. P2 records an external sale for that exact fiat, so the lot still recovers its purchase cost exactly ([ADR-0002](0002-lock-lots-at-exact-cost-recovery.md)). A sale a P1 opens does not take it, and the named amount is not capped ([ADR-0028](0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md)). That remainder is not the maximum available ([ADR-0033](0033-a-remainder-below-the-default-minimum-buy-is-not-the-maximum-available.md)).

## Considered options

- Open a P1 sale capped to the remainder, including when P1 named more. That opens a different amount than the one P1 named.
- Leave the remainder unsold. The lot could not reach exact cost recovery.
