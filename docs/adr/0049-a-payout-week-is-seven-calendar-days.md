# A payout week is seven calendar days

The automatic payout batch is due a week after the lot was recorded, and then every week after that. The lot is recorded at the confirm, whether that confirm leaves it offered or open, because an offered lot can owe a payout batch before it is open and may never become open. For an offered lot, that confirm is the time the lot was offered. A week is seven calendar days at the time of day the lot was recorded, on the phone's local calendar. The phone's timezone does not change. A spring or a fall on a day between the two dates does not move that time of day. When the due date's local clock skips that time of day, the batch is due at the next local time that exists, so it is not due before that time of day. When that time of day happens twice, the batch is due at the first occurrence, the first instant the local clock shows it. It is not 168 elapsed hours.

## Considered options

- 168 elapsed hours from the time the lot was recorded.
- When the due date skips that time of day, use the last local time before the skip.
- When that time of day happens twice, use the second occurrence.
