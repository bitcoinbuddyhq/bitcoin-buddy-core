# 0002 — Lock lots at exact cost recovery

P2 needs each immutable inventory lot to recover its purchase cost exactly before what remains is gross profit sats, despite concurrent sales and delayed payouts. Every sale is assigned to one lot and reserves fiat capacity against that cost; the lot locks only from settlement pending, once every payout it owes is acknowledged. Reserving sats per sale would not recover that fiat sum. Gross profit sats are specified in [lot](../spec/lot.md).
