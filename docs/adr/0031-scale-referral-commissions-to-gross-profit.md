# Scale a lot's referral commission sats down to its gross profit sats

A lot can lock with more than one P1C sale, and fees can leave fewer positive gross profit sats than the sum of each sale's referral share of its premium sats. The lot cuts every share by the same fraction, floored to a whole sat, so the referral commission sats stay within those gross profit sats, and sats the flooring leaves are P2 profit sats.

## Considered options

- Cap each sale's referral commission sats on its own at the full gross profit sats. The sum can be more than the lot has.
- Pay the earliest P1C sale until the gross profit sats are gone. A later referring P1 can receive nothing.
