# The maximum available is at least the default minimum buy

The maximum available is the most fiat a sale a P1 opens can still take. When the greatest fiat that fits in the purchase cost left is below the default minimum buy, a sale a P1 opens cannot take it, so that remainder is not the maximum available and BB reports none ([ADR-0028](0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md), [ADR-0032](0032-a-final-sale-is-an-external-sale.md)).

## Considered options

- Report that remainder. The figure is one a P1 cannot buy.
- Open a sale for the remainder. That is below the amount P2 accepts for a sale a P1 opens.
