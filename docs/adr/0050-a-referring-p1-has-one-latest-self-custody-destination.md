# A referring P1 has one latest self-custody destination

A self-custody referral payout goes to the destination of the referring P1's latest completed self-custody purchase. Latest is the confirmation that comes after the other, not a later clock reading, and a P1 has at most one open sale, so one confirmation follows the other even when the clock reads the same instant ([ADR-0045](0045-a-p1-has-at-most-one-open-sale.md)). The run pays that destination once.

## Considered options

- Choose either destination when the clock readings match. The later confirmation is one destination.
