# Spec

What the product does — behavior, flows, copy. One file per capability. The minimum that states it.

P2 chooses who may participate, sets the sale terms, confirms fiat receipts, and fulfills purchases.

Write the spec for a change before the code. `GLOSSARY.md` supplies the words; this directory supplies the behavior.

Each file includes a `## Seams` section: the public interfaces tests will exercise. Tests are written only at seams listed there. Each block names the Code item or items its cases run with, by the item's name in the [roadmap](../roadmap.md#code).

## Capability map

| File | Owns |
| --- | --- |
| [p1](p1.md) | P1 and P1C records, default trade amounts, deactivation, listing, announcements, and replies |
| [inventory](inventory.md) | Recording an inventory lot and its stored inventory fields |
| [lot](lot.md) | The lot ledger, inventory-lot states, accounting, cancellation, sale expiry, fiat confirmation, and lifecycle transitions |
| [sale](sale.md) | P1 sale pricing, capacity, and opening |
| [offer](offer.md) | Sending, accepting, and expiring offers on an offered lot |
| [external sale](external-sale.md) | External sales, send now, send later, and final sales |
| [payouts](payouts.md) | Payout batches, custody-reserve payouts, acknowledgements, and payout fees |
| [electrum plugin](electrum-plugin.md) | Electrum-specific integration and plugin-on behavior |
| [referral](referral.md) | Referral commission allocation and quarterly referral payouts |
| [minimum buy](minimum-buy.md) | The desk-wide default minimum buy |
| [messaging](messaging.md) | Signal transport: the signal-cli loopback seam and the fake signal-cli seam |
| [menu](menu.md) | Numbered P1 and P2 Signal menus |
