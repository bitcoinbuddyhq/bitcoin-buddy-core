# An offered lot stays offered for 24 hours

A cancellation during the first 24 hours would make an offered lot open while offers are still out. The lot stays offered for those 24 hours, that cancellation leaves it offered, and a recovered lot becomes settlement pending including before those 24 hours end. Expiry when those 24 hours end is [ADR-0042](0042-an-offer-and-an-open-sale-expire-after-24-hours.md), and this replaces the cancellation sentence in [ADR-0026](0026-a-filled-offered-lot-is-closing.md).

## Considered options

- Return that cancellation to open before the 24 hours end. An offer still inside the window would have no offered lot to accept on.
