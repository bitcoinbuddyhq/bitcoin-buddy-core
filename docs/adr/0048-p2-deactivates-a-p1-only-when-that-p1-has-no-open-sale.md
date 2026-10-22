# P2 deactivates a P1 only when that P1 has no open sale

A message from a deactivated P1 gets no reply. Deactivation while an open sale existed would leave that sale in place, and a later digit could still move it. Confirming deactivation while that P1 has an open sale leaves the P1 active and the sale open. An offer already sent or queued to that P1 is dropped, so accepting it does not open a sale.

## Considered options

- Deactivate and leave the open sale, with later messages ignored.
- Deactivate and cancel the open sale.
