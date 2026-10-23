# Acceptance compares an offer's stored sats

An offer stores the fiat divided by its price, floored to a whole sat, and acceptance opens the sale when those stored sats are at most the saleable sats, because comparing the division before the floor would reject an offer whose stored sats still fit. A sale a P1 opens compares before the floor ([ADR-0046](0046-floor-a-sales-sats-and-compare-before-the-floor.md)), and the worked figures are specified in [offer](../spec/offer.md).

## Considered options

- Compare the division before the floor. An offer whose stored sats equal the saleable sats would not open.
