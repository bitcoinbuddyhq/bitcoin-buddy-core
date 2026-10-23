# Buy uses the oldest open lot the amount fits

More than one lot can be open, and a sale is not split across lots. The sale opens on the oldest open lot in which the named amount fits, the lot recorded earlier. A newer lot is used only when the amount does not fit an older one.

## Considered options

- At most one lot is open.
- P2 picks the lot, as an external sale does.
- The newest open lot.
- The sale a P1 opens draws on more than one lot.
