# Scale a lot's referral commissions down to its gross profit

A lot can lock with more than one P1C sale. Each commission uses the referral share recorded for that P1C. Fees can leave less gross profit than those commissions. The lot then cuts every uncapped commission by the same fraction, floored to a whole sat, so the sum stays within the gross profit. Sats the flooring leaves are P2 profit sats.

## Considered options

- Cap each commission on its own at the full gross profit. The sum can be more than the lot has.
- Pay the earliest P1C sale until the gross profit is gone. A later referring P1 can receive nothing.
