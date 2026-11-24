---
status: amended by ADR-0065
---

# Seams name a message or a command

Spec seams named module paths and functions before the code existed, so a refactor that kept every behavior still rewrote specs and tests. Every seam now enters BB through one of two entry points: a Signal message, answered by the messages BB sends, or a command from a P1, P2, or the clock, answered by its effects, with read queries for the figures. A screen or the clock sends the same command a seam test sends, so tests and production share one path and the command entry point is not the second interface [ADR-0058](0058-a-slice-lands-the-screens-that-call-it.md) rejected. The one exception is the command that appends a lot event, which only the lot ledger's seams send. Each clock command does one job because [offer](../spec/offer.md) and [lot](../spec/lot.md) pin a case where offer expiry leaves open a sale that sale expiry releases at the same time.

## Considered options

- A public function per seam. It fixes the code's structure, and a test per function breaks on a refactor that changes no behavior.
- Messages only. A sale or payout case would take several messages and assert screen copy the specs do not fix, and the clock sends no Signal message.
- Commands from P2 and the clock only. A P1's sale, acceptance, cancellation, and I've paid would go through the menus for the same reason.
- One clock command that runs every job due at a time. The offer-expiry case that keeps a sale open would fail once sale expiry lands.
- A third entry point for the lot ledger's lot events. It would keep one seam that names neither a message nor a command.

## Consequences

This amends [ADR-0060](0060-the-lot-ledger-seams-take-lot-events-as-input.md). The lot ledger's seams still take lot events as their input, but they append them through the command entry point and read the figures through read queries, which BB answers by replay. They no longer name `Lot::replay` and `Lot::append`. A test could build its givens from lot events through that command, as it could when `Lot::append` was public. ADR-0060 forbids that by rule, and the spec README says no other seam sends it. A case may also act on a boundary directly, such as a statement run on the database file. That act is a given or a check, not a third entry point.
