---
status: amended by ADR-0064
---

# The lot ledger's seams take lot events as input and land no screen

A lot ledger's replay and append seams take lot events, in the shapes [lot](../spec/lot.md) lists, as their input under test, which amends [ADR-0057](0057-a-slice-follows-the-slices-that-create-its-givens.md). No other seam builds lot events directly, and a later item appends lot events in those shapes rather than rewriting them, which is the rewrite ADR-0057 guards against. The `lot-ledger` Code item lands no screen, which amends [ADR-0058](0058-a-slice-lands-the-screens-that-call-it.md), because no screen calls `Lot::replay` or `Lot::append` and the next item records a lot through a screen on top of the ledger.

## Considered options

- Fold the ledger into the item that records a lot. One slice would carry the ledger's cases, recording a lot, and its screens.
- Build each ledger case's lot through the later items' functions. The ledger's cases could then run only after every lot item.
