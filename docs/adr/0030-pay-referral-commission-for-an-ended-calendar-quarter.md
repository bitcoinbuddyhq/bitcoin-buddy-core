# Pay referral commission sats for an ended calendar quarter

Referral commission sats are small. P2 pays them in one run for each calendar quarter that has ended, not when the lot locks. Who is paid, and where, is specified in [referral](../spec/referral.md) ([ADR-0050](0050-a-referring-p1-has-one-latest-self-custody-destination.md)).

## Considered options

- Pay the referring P1 when the lot locks. Each lot would send a small amount of sats.
- Drop referral commission sats that are unpaid when the referrer is deactivated. A lot that locked while they were active would not be paid.
- Ask P2 for an address on the run. The referring P1's latest self-custody purchase already has a destination.
