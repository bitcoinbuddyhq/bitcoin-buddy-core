# 0002 — Lock lots at exact cost recovery

P2 needs each immutable inventory lot to recover its all-inclusive fiat purchase cost exactly before its unallocated sats become profit, despite concurrent sales and delayed payouts. BB:

1. Counts gross fiat when P2 confirms receipt.
2. Assigns every sale to one lot and reserves fiat capacity.
3. Rejects an oversized request with the maximum available.
4. Permits a below-minimum final sale.
5. Moves the lot through open, closing, and settlement pending, and locks it only from settlement pending, once P2 has acknowledged every required broadcast.
6. Closes a lot at loss when it has no saleable sats and no open sale ([ADR-0009](0009-saleable-sats-exclude-sale-allocations.md)).

At lock:

1. Custodial sats and the withheld acquisition fee, paid to P2, move together to one fresh external reserve address that P2 maintains ([ADR-0012](0012-one-reserve-address-for-the-fee-and-custodial-sats.md)).
2. What remains in the inventory wallet is gross profit ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md)).
3. P2 profit sats are not a later inventory lot, and BB does not verify that they stay unspent.
4. Referral commission sats remain in the inventory wallet and lock does not pay them ([ADR-0007](0007-referral-commission-stays-in-the-inventory-wallet.md)); their calculation and insufficient final-fee handling stay deferred.
