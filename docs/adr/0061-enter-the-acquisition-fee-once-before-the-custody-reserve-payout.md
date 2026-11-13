# Enter the acquisition fee once, before the custody-reserve payout is returned or sent

With the Electrum plugin off, P2 broadcasts a returned custody-reserve payout before acknowledging it, and BB cannot tell whether that broadcast has happened. P2 enters a lot's acquisition fee once, and only until its custody-reserve payout is returned or sent, so the amount BB shows P2 is the amount BB records. The refusal is about how often and when the fee is entered, not its size, so a first entry of any amount records.

## Considered options

- The latest entry replaces the earlier one. P2 could fix a typo, but a payout P2 already broadcast could differ from the one BB records.
- A fee entered before the acknowledgement joins the returned payout. BB could record a payout larger than the one P2 broadcast.
