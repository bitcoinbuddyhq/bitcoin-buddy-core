# An oversized request reports the most fiat that still fits

P1 names one fiat amount. When it is above the maximum available, BB rejects the request and reports that fiat figure, the greatest whole amount that still fits in the purchase cost left after recovered fiat and reserved fiat and whose sats at the price fit in the saleable sats, and not more than the maximum buy. A smaller sale does not open, because that would be a different amount than the one P1 named.

## Considered options

- Open the sale capped at the maximum available. The final sale's cap is a separate rule.
- Report only the purchase cost left. Those sats can exceed the saleable sats.
