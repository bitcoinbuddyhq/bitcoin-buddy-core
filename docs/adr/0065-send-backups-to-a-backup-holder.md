# Send each backup to a backup holder, encrypted to an age public key

What P2 owes each P1 lives in one SQLite database on one phone ([ADR-0003](0003-phone-stack.md)), so a lost or broken phone loses it. BB sends each backup to the backup holder, a Signal number P2 names that is not P2's own, so the backup reaches another phone ([backup](../spec/backup.md)). BB encrypts the whole database with age to a public key P2 gives it. A public key lets BB encrypt with no secret on the phone or in Signal. age is a published format with its own tool, so the secret key opens a backup without BB.

The `backup` Code item follows `add-p1`, which lands the outbound queue that a backup's send leaves on ([ADR-0057](0057-a-slice-follows-the-slices-that-create-its-givens.md)). That no longer holds. The outbound queue lands with Code item `outbound-queue`, before `add-p1`, because one slice with both was too large to review. `backup` still follows `add-p1`. It is now three items, `backup`, `restore`, and `backup-schedule`, and each comes before any item that records what P2 owes a P1.

## Considered options

- Note to Self. Signal does not keep a sent message for a later install, so it stays on the phone it backs up unless P2 has another linked device or Signal's opt-in Secure Backups.
- A storage service outside Signal. It adds an account, a credential, and a network dependency, which ADR-0003 avoids.
- A passphrase. BB would have to keep it on the phone to back up unattended, and a passphrase typed in Note to Self would sit in the chat.
- A plain copy that trusts Signal's encryption. The backup holder's phone would then hold every P1's Signal number and balance, readable without a key.
- A backup after every change. The backup holder's chat would fill with files on a busy day.
- One backup a day. A lost phone would lose up to a day of records.
- Restore over a database that is there. SQLite finds a WAL file by the database's name, so renaming a database's files can hide its latest changes. P2 moves the whole folder aside, which keeps the names.

## Consequences

A backup holds the whole database, so each table a later Code item adds is in it with no change to backups.

A backup holder that loses their own phone keeps only what Signal's Secure Backups kept. The free tier keeps 45 days of media, so BB sends a backup at least every seven days.

P2 runs `bitcoin-buddy restore` from the phone's shell, not from a screen. A new phone has no database yet, and a secret key typed in Note to Self would sit in the chat. The restore seam runs the binary as P2 does, so a test and P2 take one path. This amends [ADR-0064](0064-seams-name-a-message-or-a-command.md), where a screen or the clock sends each command.
