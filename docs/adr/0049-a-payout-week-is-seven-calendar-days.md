# A payout week is seven calendar days

The automatic payout batch is due a week after the lot was recorded at the confirm (whether offered or open), and then every week after that, because an offered lot can owe a payout batch before it is open. A week is seven calendar days at the time of day the lot was recorded on the phone's local calendar, rather than 168 elapsed hours, with a skipped local time due at the next local time that exists and a repeated local time due at its first occurrence. The calendar examples are specified in [payouts](../spec/payouts.md).

## Considered options

- 168 elapsed hours from the time the lot was recorded.
- When the due date skips that time of day, use the last local time before the skip.
- When that time of day happens twice, use the second occurrence.
