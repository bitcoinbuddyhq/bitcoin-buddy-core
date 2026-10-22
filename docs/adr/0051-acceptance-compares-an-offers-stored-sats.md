# Acceptance compares an offer's stored sats

An offer stores the fiat divided by its price, floored to a whole sat. Acceptance opens the sale when those stored sats are at most the saleable sats. Fiat 10,000 at 8,400,000 per bitcoin stores 119,047 sats and opens against 119,047 saleable sats. A sale a P1 opens instead compares the division before the floor ([ADR-0046](0046-floor-a-sales-sats-and-compare-before-the-floor.md)).

## Considered options

- Compare the division before the floor. That offer would not open.
