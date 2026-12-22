# Backups

P2 sets a backup key (an age public key) and a backup holder (another Signal number) in Desk, then Backups. Once both are set, BB sends the holder a backup, now and on a schedule. Until then, P2 gets a reminder that names what is missing.

## Sub-features

- `backup-show`: Backups shows the key and the holder, or `not set`.
- `backup-key`: the key prompt, its refusals, and `Backup key set.`.
- `backup-holder`: the holder prompt, P2's own number refused, and `Backup holder set.`.
- `backup-now`: Back up now, and the reminder when the key or the holder is missing.
- `backup-help`: How to make a backup key.
- `backup-sent`: the holder receives a message whose text is `Backup`. The file itself can't be seen in dev.

## How to get to it (user POV)

- P2: `menu`, `6` (Desk), `5` (Backups).

## Driving it with bb.sh

Preconditions:

- A fresh launch. Run `$B listen +910000000002` for the holder.

- **Show (`backup-show`).** As P2: `menu`, `6`, `5`. P2 gets `Backup key: not set`, `Backup holder: not set`, `1. Backup key`, `2. Backup holder`, `3. Back up now`, `4. How to make a backup key`, `0. Go back`.
- **Nothing set (`backup-now`).** `3` gets `No backup sent. Set the backup key and the backup holder in Desk → Backups.` above Backups.
- **Help (`backup-help`).** `4` gets `Make the backup key on a computer, not this phone. Install age 1.3 or later from age-encryption.org, then run:`, `age-keygen -pq=false -o backup-key.txt`, a line about the public key, and `0. Go back`. `0` shows Backups.
- **Holder (`backup-holder`).** `2` gets `Enter the backup holder's Signal number, with the country code.`. `+910000000000` gets `The backup holder must be another number.` above it. `+91 00000 00002` gets `Backup holder set. Turn off disappearing messages in that chat.`, then Backups with `Backup holder: +910000000002`, then a separate message, `No backup sent. Set the backup key in Desk → Backups.`.
- **Key (`backup-key`).** `1` gets `Enter the backup key, the age public key that starts with age1.`. Then:
  - `age1notakey`: `That was not accepted.` above the prompt.
  - `age1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq5cu47z`, a key BB can't encrypt to: `That was not accepted.` above the prompt.
  - `AGE-SECRET-KEY-1FIXTURE`: `That is a secret key. Delete that message, and make a new key pair.` above the prompt.
  - `age1t7rxyev2z3rw82stdlrrepyc39nvn86l5078zqkf5uasdy86jp6svpy7pa`: `Backup key set. Keep its secret key off this phone, and check it by opening a backup with age on another device.`, then Backups with that key.
- **Sent (`backup-sent`).** With the holder set, setting the key sends a backup at once: the holder's terminal receives `Backup`.
- **Back up now (`backup-now`).** `3` gets `Backing up now.` above Backups, and the holder receives `Backup` again.
- **Check the record.** `$B db "select age_key, holder, send_kind from backup;"` shows the key, `+910000000002`, and `backup`.

## Gotchas

- The key above is the public test key in the `age` crate's own tests (`age-0.12.1/src/native/x25519.rs`, `TEST_PK`). It is a fixture, not a key anyone keeps.
- The terminal sends one line, so the spec's three-line key file can't be sent. Any line with `AGE-SECRET-KEY-` takes the same refusal.
- The backup is an attachment. The fake passes on only the text, and BB writes no backup file to disk, so a dev run gives `restore` nothing to restore ([system.md](./system.md)).
- About an hour after a fresh run's first change (a P1 added, a lot recorded), P2 receives a reminder unprompted when the key or holder is missing. A long run can see it in P2's transcript.
