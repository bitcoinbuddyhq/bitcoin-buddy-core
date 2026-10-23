# Take the acquisition fee out before referral commission sats

The acquisition fee comes out before referral commission sats, because referral commission sats are a share of P2's margin and the referring P1 did not pay this fee. The fee moves with that lot's custodial sats to one custody reserve and shares that payout's on-chain fee. The effect on gross profit sats is specified in [lot](../spec/lot.md).

## Considered options

- Allocate referral commission sats from the full remainder and ignore the fee. The referrer is then paid from sats that reimburse a cost only P2 paid.
- Fold the fee into the fiat purchase cost. That cost does not change the sat pool the referral commission sats are taken from.
- Leave the withheld sats in the inventory wallet, apart from gross profit sats. Lock would then hold more than gross profit sats.
- Pay P2 in a separate transaction. That adds an on-chain fee.
