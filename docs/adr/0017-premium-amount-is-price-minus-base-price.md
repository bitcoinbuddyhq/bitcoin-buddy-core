# 0017 — The premium amount is the sale price minus the base price

A sale a P1 opens is priced at spot marked up by that P1's premium. An offer is priced from the lot's base price ([ADR-0021](0021-an-offer-is-priced-from-the-lot-base-price.md)). A price below the lot's base price does not open a sale, because that would spend the margin between the base price and the acquisition price. The premium amount is the sale price minus the base price. When spot rises above the base price, that whole rise is inside the premium amount. For a P1C, the referral share applies to that sale's premium sats. The referral commission sats are specified in [referral](../spec/referral.md).

## Considered options

- The premium amount is only the premium fraction times spot. The rise of spot above the base price would then stay out of the premium sats the referral share applies to.
- For a sale a P1 opens, the price is the base price marked up by the premium. A later rise in spot would never enter the price.
- A sale is blocked only below the acquisition price. A price below the base price would still open.
