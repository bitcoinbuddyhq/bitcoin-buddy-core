# 0023 — An external sale keeps its price

An external sale keeps the price of the fiat and sats P2 records, as fiat per bitcoin. That price can sit below the lot's base price, and the external sale still records. A sale a P1 opens is still priced from spot, and an offer from the base price ([ADR-0017](0017-premium-amount-is-price-minus-base-price.md), [ADR-0021](0021-an-offer-is-priced-from-the-lot-base-price.md)).

## Considered options

- Store the fiat and the sats only, and treat the rate as a reading of those two.
- Price the external sale from spot. The record would no longer match the fiat and sats P2 already took.
- Refuse a price below the base price. A sale already stops there; an external sale is a record of fiat already received.
