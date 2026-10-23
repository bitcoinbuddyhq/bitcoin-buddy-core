# An oversized request reports the most fiat that still fits

P1 names one fiat amount. When it is above the maximum available, BB rejects the request and reports that amount. A smaller sale does not open, because that would be a different amount than the one P1 named. How that amount is chosen is specified in [sale](../spec/sale.md).

## Considered options

- Open the sale capped at the maximum available. A remainder below the default minimum buy is an external sale ([ADR-0032](0032-a-final-sale-is-an-external-sale.md)).
- Report only the purchase cost left. Those sats can exceed the saleable sats.
