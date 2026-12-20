# Replace a reserve address until its payout is made

A checksum does not catch a valid address that is the wrong one, and the custody-reserve payout moves P1s' custodial sats to the address P2 gives. The lot ledger takes another reserve address until that payout is returned or sent, and the payout goes to the one given last. The payout is often due as soon as the address is recorded, which leaves no time to replace it, so BB also shows P2 the address on a confirm before it records one ([payouts](../spec/payouts.md#custody-reserve-payout)).

This is hard to undo. A lot ledger that holds two reserve addresses does not replay under a rule that refuses the second.

## Considered options

- One reserve address, recorded as P2 sends it. A wrong one stays, and with the Electrum plugin on, BB sends the sats there.
- A confirm only. A mistake P2 sees while a payout batch is still unacknowledged stays, although nothing has moved.
- Replacement only. It does not help when recording the address makes the payout due.
- Replacement after the payout is returned. P2 may have broadcast it already, and BB cannot tell ([lot](../spec/lot.md#acquisition-fee)).
