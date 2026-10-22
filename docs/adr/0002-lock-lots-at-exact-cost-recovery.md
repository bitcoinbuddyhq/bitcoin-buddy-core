# 0002 — Lock lots at exact cost recovery

P2 needs each immutable inventory lot to recover its purchase cost exactly before the sats left after sale allocations, payout-batch fees, the custody-reserve payout fee, and the acquisition fee withheld from the lot are gross profit sats, despite concurrent sales and delayed payouts. Every sale is assigned to one lot and reserves fiat capacity against that cost; the lot locks only from settlement pending, once every payout it owes is acknowledged. Reserving sats per sale would not recover that fiat sum.
