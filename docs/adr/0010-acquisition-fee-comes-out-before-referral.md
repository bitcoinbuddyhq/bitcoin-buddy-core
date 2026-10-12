# Take the acquisition fee out before referral commission

The acquisition fee is withheld before referral commission, because the commission is a share of P2's margin and the referring P1 did not pay this fee. The withheld sats move with that lot's custodial sats to one custody reserve and share that payout's mining fee.

## Considered options

- Allocate referral commission from the full remainder and ignore the fee. The referrer is then paid from sats that reimburse a cost only P2 paid.
- Fold the fee into the fiat purchase cost. That cost does not change the sat pool the commission is taken from.
- Leave the withheld sats in the inventory wallet, apart from gross profit. Lock would then hold more than gross profit.
- Pay P2 in a separate transaction. That adds a mining fee.
