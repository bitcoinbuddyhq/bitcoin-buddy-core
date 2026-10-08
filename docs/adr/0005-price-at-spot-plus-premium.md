# 0005 — Price every sale at spot plus one premium

A trade cannot reserve fiat until a sale has a fiat-to-sats rate, and [`idea.md`](../inputs/idea.md) §4 left that rate open. BB prices every sale at the price oracle's spot marked up by one fraction P2 sets for the whole desk — price = spot × (1 + premium) — keeps that fiat and those sats from the moment the trade opens, and does not price a trade when the oracle has no spot. Per-buyer bases, trailing-volume tiers, and broadcast-sale pricing off the lot's purchase cost stay out: they need buyer history or a second rate, while the lot still recovers its own purchase cost and can close at a loss.

## Considered options

- Spot with no premium. That drops the spread P2 runs the desk to earn.
- Spot plus the per-buyer bases and trailing-volume tiers in idea.md §4. Pricing then waits on a volume history the inventory specs do not have.
- The lot's purchase cost as the sale rate. That folds the loss path into the price and fights exact recovery as its own check.
