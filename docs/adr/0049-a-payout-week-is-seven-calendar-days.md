# A payout week is seven calendar days

The automatic payout batch is due a week after the lot opened, and then every week after that. A week is seven calendar days at the time of day the lot opened, on the phone's local calendar. The phone's timezone does not change. A spring or a fall on a day between the two dates does not move that time of day. When the due date's local clock skips that time of day, the batch is due at the next local time that exists, so it is not due before that time of day. When that time of day happens twice, the batch is due at the first occurrence, the first instant the local clock shows it. It is not 168 elapsed hours.

## Considered options

- 168 elapsed hours from the time the lot opened.
- When the due date skips that time of day, use the last local time before the skip.
- When that time of day happens twice, use the second occurrence.
