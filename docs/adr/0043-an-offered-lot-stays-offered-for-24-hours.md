# An offered lot stays offered for 24 hours

A cancellation during the first 24 hours would make the lot open while offers are still out. The lot stays offered for those 24 hours, and that cancellation leaves it offered. The lot becomes open when the 24 hours end and recovered fiat is short of the purchase cost. A filled lot is still closing, and a recovered lot is still settlement pending, including before those 24 hours end. This replaces the cancellation sentence in [ADR-0026](0026-a-filled-offered-lot-is-closing.md).

## Considered options

- Return that cancellation to open before the 24 hours end. An offer still inside the window would have no offered lot to accept on.
