# Scale a lot's referral commissions down to its gross profit

A lot can lock with more than one P1C sale. Each sale's referral share of its premium sats is taken before the cut. Fees can leave less gross profit than the sum of those shares. The lot then cuts every share by the same fraction, floored to a whole sat, so the referral commission sats stay within the gross profit. Sats the flooring leaves are P2 profit sats.

## Considered options

- Cap each sale's referral commission sats on its own at the full gross profit. The sum can be more than the lot has.
- Pay the earliest P1C sale until the gross profit is gone. A later referring P1 can receive nothing.
