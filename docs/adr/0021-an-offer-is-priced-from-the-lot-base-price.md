# 0021 — An offer is priced from the lot's base price

An offer is priced from the lot's base price marked up by that P1's premium, not from spot, so that price stays put for 24 hours. The screenshot shows the base price, usually spot, and the offer shows that base price and that P1's price. [ADR-0017](0017-premium-amount-is-price-minus-base-price.md) applies to a sale a P1 opens: that price is spot marked up by the premium.

## Considered options

- Price the offer from spot marked up by the premium. That price would move during the 24 hours and leave the screenshot's base price.
- Price the offer from the acquisition price marked up by the premium. That spends the margin the base price exists to keep.
