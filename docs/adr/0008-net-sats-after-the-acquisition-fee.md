# Count a lot's net sats after the acquisition fee

An inventory lot is one sat figure plus one purchase cost, and the purchase cost already includes every fiat acquisition cost. Net sats are the sats that arrived for that acquisition, after any fee paid in sats to acquire them — not the gross amount quoted before that fee, and not the figure left after later payout fees, which come out of profit sats. P2 records the arrived figure when the lot opens; entering the fee amount later does not change it ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md)).
