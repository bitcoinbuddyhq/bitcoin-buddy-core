# Pay referral commission for an ended calendar quarter

Referral commission sats are small. P2 pays them in one run for each calendar quarter that has ended, not when the lot locks. A referring P1 in custody mode has the sats added to the custodial sats P2 owes. A referring P1 in self-custody is paid to the destination of their latest self-custody purchase. A lot that locks while the referrer is deactivated allocates no commission. A lot that locked while they were active is still paid on the run.

## Considered options

- Pay the referring P1 when the lot locks. Each lot would send a small amount of sats.
- Drop commission that is unpaid when the referrer is deactivated. A lot that locked while they were active would not be paid.
- Ask P2 for an address on the run. The referring P1's latest self-custody purchase already has a destination.
