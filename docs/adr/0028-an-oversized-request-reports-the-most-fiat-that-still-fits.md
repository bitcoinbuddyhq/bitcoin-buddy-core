# An oversized request reports the most fiat that still fits

P1 names one fiat amount. When it is above the maximum available, BB rejects the request and reports that fiat figure, the greatest whole amount that still fits in the purchase cost left after recovered fiat and reserved fiat, whose division by the price before the floor is at most the saleable sats, whose price is at least that lot's base price, at least the default minimum buy, and not more than the maximum buy. An amount whose price is below that lot's base price does not count. When more than one lot is open, the figure is the greatest amount that counts on any open lot. When the greatest amount that fits is below the default minimum buy, BB reports no maximum available ([ADR-0033](0033-a-remainder-below-the-default-minimum-buy-is-not-the-maximum-available.md)). A smaller sale does not open, because that would be a different amount than the one P1 named.

## Considered options

- Open the sale capped at the maximum available. A remainder below the default minimum buy is an external sale ([ADR-0032](0032-a-final-sale-is-an-external-sale.md)).
- Report only the purchase cost left. Those sats can exceed the saleable sats.
