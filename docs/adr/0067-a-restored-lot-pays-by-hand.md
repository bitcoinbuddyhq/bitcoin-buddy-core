# A restored lot pays by hand

A backup can be older than a payout P2 already made, so a restored lot can show that payout as due, and with the Electrum plugin on BB would send it again by itself ([ADR-0065](0065-send-backups-to-a-backup-holder.md), [ADR-0066](0066-record-the-signed-payout-transaction-before-it-is-broadcast.md)). BB returns a restored lot's payouts to P2 as manual payouts with the plugin on too, and P2 checks the inventory wallet before paying. Only P2 and the wallet can know what was paid after the backup, and the plugin-off path already ends in P2's acknowledgement.

## Considered options

- Send nothing after a restore until P2 resumes. P2 would also need a way to mark the payouts already sent, or the resume would send them again.
- Match each due payout against the inventory wallet's history. Two payouts of the same sats to the same destination look alike, so BB could pay one twice or skip one.
- Return only the payouts due at the restore. A purchase the backup holds as open can have been confirmed and paid after the backup.

## Consequences

This amends [ADR-0037](0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md). With the plugin on, P2 enters the on-chain fee of a restored lot's returned payout. A restored lot never goes back to Electrum. A lot recorded after the restore uses it.
