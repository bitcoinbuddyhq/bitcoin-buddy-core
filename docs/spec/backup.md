# Backup

This file owns backups, the backup key, the backup holder, and restore. The Backups screens are in [menu](menu.md). How a backup leaves through signal-cli is in [messaging](messaging.md).

## Backup

BB keeps every record in its one SQLite database ([ADR-0003](../adr/0003-phone-stack.md)): each lot ledger, each P1, the default minimum buy, the base premium range, the backup key, the backup holder, whether the Electrum plugin is on ([electrum plugin](electrum-plugin.md#turn-it-on)), the last spot ([sale](sale.md)), and each sender's screen ([menu](menu.md#restart)). `bitcoin-buddy` and `bitcoin-buddy restore` keep that database as `bitcoin-buddy.db`, with its `-wal` and `-shm` files, in the folder that `--data` names. Without `--data`, that folder is `~/.bitcoin-buddy`.

A backup is a copy of that whole database with every change committed before BB makes the backup, including a change that WAL mode still holds outside the main file. It is encrypted to the backup key ([ADR-0065](../adr/0065-send-backups-to-a-backup-holder.md)), so the file's first line is `age-encryption.org/v1`. BB sends it to the backup holder, with body `Backup` and file `bitcoin-buddy-backup.age`. BB makes the copy in memory, writes no unencrypted copy to a file, and never stores the encrypted file in the database.

BB makes a backup when one falls due. A backup falling due is a clock command ([spec](README.md)), and its send leaves on the outbound queue ([messaging](messaging.md)). When the backup key or the backup holder is not set, BB makes a reminder in its place. A reminder is a message to P2 in Note to Self, with no file. It is one of these:

```
No backup sent. Set the backup key and the backup holder in Desk → Backups.
```

```
No backup sent. Set the backup key in Desk → Backups.
```

```
No backup sent. Set the backup holder in Desk → Backups.
```

A backup or a reminder is sent once signal-cli accepts its send. BB records each sent one with the time BB made it. A change is a lot event, a P1 record, the default minimum buy, the base premium range, the backup key, or the backup holder that BB writes. Each onboarding disclaimer a P1 answers is a write to that P1's record ([p1](p1.md#onboarding)). A spot and a screen are not. Neither is turning the Electrum plugin on or off, because the daemon is on this phone.

A backup falls due in three cases:

- One hour after the first change since BB made the latest backup or reminder. Until BB has made one, every change counts.
- At once, when P2 sets the backup key or the backup holder, or asks for a backup.
- Seven days after BB made the latest sent backup or reminder.

A backup that is due stays due until a backup or a reminder is sent. While one waits for signal-cli's answer, no other falls due. When signal-cli rejects one, it falls due again one hour after BB made it, and each try makes a new file. For a rejected backup, BB also sends P2 this in Note to Self:

```
The backup did not reach the backup holder. BB tries again in an hour.
```

P2 asks for a backup with the back-up-now command, from Desk → Backups ([menu](menu.md)). It also makes a backup fall due at once while BB waits to try again.

BB keeps no backup's send across a restart. After BB restarts, and after a restore, a backup that is due falls due at once.

Signal deletes a backup when P2's chat with the backup holder has disappearing messages on. Once signal-cli accepts a backup, BB records it as sent, then reads that chat's timer ([messaging](messaging.md)). When signal-cli rejects that read, BB sends no warning. Turning the timer off does not change a backup already sent. When the timer is on, BB sends P2 this in Note to Self:

```
Backup sent, but Signal may delete it. Turn off disappearing messages in the backup holder's chat, then back up again in Desk → Backups.
```

## Backup key

The backup key is an age public key that BB can encrypt to, which starts with `age1` ([ADR-0065](../adr/0065-send-backups-to-a-backup-holder.md)). BB keeps it in the database, so a restored database keeps it. P2 keeps its secret key away from the phone, and checks it by opening a backup with age on another device. BB keeps no secret key, and uses one only to restore.

The set-the-backup-key command, which P2 sends from Desk → Backups ([menu](menu.md)), replaces the backup key. A backup BB already sent stays encrypted to the key it was sent with.

## Backup holder

The backup holder is a Signal number other than P2's own, so each backup reaches another phone ([ADR-0065](../adr/0065-send-backups-to-a-backup-holder.md)). It may be a P1's. BB keeps it in the database. The set-the-backup-holder command, which P2 sends from Desk → Backups, replaces it.

## Restore

P2 gets a backup file from the backup holder. `bitcoin-buddy restore` and a backup file reads the secret key on stdin. Where the folder is missing, or holds no `bitcoin-buddy.db`, `bitcoin-buddy.db-wal`, or `bitcoin-buddy.db-shm`, restore decrypts the backup, appends the lot restored to each lot ledger in it ([lot](lot.md)), empties its outbound queue, drops each message BB had read and not answered ([messaging](messaging.md)), and drops what it holds of an announcement whose result P2 has not had ([P1](p1.md#announce)), installs it as `bitcoin-buddy.db`, and exits with status 0. What a restored lot does about payouts is in [payouts](payouts.md#restored-lot). `bitcoin-buddy` started next opens that database, and its lot events replay to the same state and figures ([lot](lot.md)).

Restore never changes a database that is there. Where the folder holds any of those files, restore exits with status 1, leaves them as they were, and says on stderr to stop `bitcoin-buddy`, move the folder aside, and restore again. A folder moved aside keeps its file names, so BB can still open it. Restore takes `bitcoin-buddy.lock` in the folder before it looks for those files, and holds it until it exits, so no `bitcoin-buddy` and no second restore puts a database there while restore waits for the secret key ([messaging](messaging.md)). Where another process holds that lock, restore exits with status 1 and says the same on stderr. Restore looks for those files again once it has the secret key. Where the folder then holds one, restore exits with status 1, leaves it as it was, and says the same on stderr. Restore installs into the folder it took that lock in. Where that folder is moved aside while restore waits for the secret key, restore installs into the moved folder, and leaves what is then at the name `--data` gave as it was.

Restore also exits with status 1, and writes a message on stderr, when the secret key does not open the backup, or when the decrypted file is not a BB database. It then installs nothing. Where the backup file is damaged outside the header lines that hold the file's key for the backup key, restore exits with status 1, says on stderr that the file is damaged and to get it again from the backup holder, not that the secret key does not open it, and installs nothing. Damage to those lines also exits with status 1 and installs nothing, but restore cannot tell them from lines for another key pair, so it may say that the secret key does not open the backup.

The installed `bitcoin-buddy.db` holds no text of a send or a message that restore drops.

Restore closes every screen in the backup ([ADR-0069](../adr/0069-a-screen-survives-a-restart.md)).

## Seams

### Command: a backup falling due

The clock sends the backup-due command. P2 sends the set-the-backup-key, set-the-backup-holder, and back-up-now commands. A backup's send leaves on the outbound queue.

The cases down to the reminders at 1 March 13:00 run with Code item `backup`, and the cases after them with Code item `backup-schedule`. A sentence that starts with another Code item runs with that item ([roadmap](../roadmap.md#code)).

Given a backup key whose secret key the case holds, backup holder `+910000000005` with that chat's timer off, and a backup made at 1 March 14:00 and sent, P2 records the worked lot ([inventory](inventory.md)) at 1 March 15:00. From before 15:00, a second connection on the database file holds a read transaction open, so no checkpoint moves the worked lot into the main file. P2 asks for a backup at 1 March 15:20, and the backup-due command at 1 March 15:20 queues one send to `+910000000005`, with body `Backup` and file `bitcoin-buddy-backup.age`. That file's first line is `age-encryption.org/v1`. The file holds neither `SQLite format 3` nor `p2-lot@fixture`. Decrypted with that secret key, it starts with `SQLite format 3` and holds `p2-lot@fixture`. BB's folder then holds no file but `bitcoin-buddy.db`, `bitcoin-buddy.db-wal`, and `bitcoin-buddy.db-shm`. With Code item `restore`, restored with that secret key, the file gives the worked lot open, with net sats 1,066,666 and purchase cost left 80,000.

Standing alone, that chat's timer is one day. Once signal-cli accepts the 15:20 backup, BB sends P2, in Note to Self, `Backup sent, but Signal may delete it. Turn off disappearing messages in the backup holder's chat, then back up again in Desk → Backups.` With the timer off, BB does not.

Standing alone, `+910000000005` is off Signal, so signal-cli rejects the 15:20 backup. The backup-due command at 1 March 15:20 queues nothing. Standing alone, BB stops before signal-cli answers the 15:20 backup. With BB started again, the backup-due command at 1 March 15:30 queues one backup.

Standing alone, that chat's timer is one day, and signal-cli rejects BB's read of it. BB sends P2 no warning, and a `trade` from `+910000000001` after that gets the P1 menu. With BB started again, no second backup goes to `+910000000005`. Standing alone, a `trade` from `+910000000001` reaches BB while BB reads that chat's timer, and the connection to signal-cli then closes, or BB is killed. With BB started again, that `trade` gets the P1 menu. From Code item `no-reply`, in each of these cases P2 first adds `+910000000001`, with the values the add-a-P1 seam in [p1](p1.md) gives that number, and that P1 finishes onboarding.

Given backup holder `+910000000005`, no backup key, and a reminder made at 1 March 14:00 and sent, P2 sets the backup key at 1 March 15:10. The backup-due command at 1 March 15:10 queues one backup to `+910000000005`. Once it is sent, P2 sets another backup key at 1 March 15:20, and the command at 1 March 15:20 queues one backup. The new key's secret key decrypts that file, and the first key's secret key does not. Once it is sent, P2 sets backup holder `+910000000006` at 1 March 15:30, and the command at 1 March 15:30 queues one backup to `+910000000006`.

Given a new database, with no backup key and no backup holder, P2 sets a backup key at 1 March 13:00. The backup-due command at 1 March 13:00 queues one send to P2, in Note to Self, with no file and body `No backup sent. Set the backup holder in Desk → Backups.` Standing alone, P2 sets backup holder `+910000000005` at 1 March 13:00 instead, and the body is `No backup sent. Set the backup key in Desk → Backups.`

Given that backup key and backup holder, a backup made at 1 March 14:00 and sent, and the worked lot recorded at 1 March 15:00, the backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`, and restored, that file gives the worked lot as above. Once signal-cli accepts that send, the command at 1 March 17:00 queues nothing. With no change after that, it queues nothing at 8 March 15:59, and one backup at 8 March 16:00.

Standing alone, P2 also records a second lot at 1 March 15:30: purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, with no comment. At 1 March 16:00, the backup-due command queues one send, not two. Restored, that file gives the worked lot as above and the second lot open, with net sats 266,666 and purchase cost left 20,000.

Standing alone, the 16:00 backup waits on the outbound queue behind another send. P2 records the second lot at 1 March 16:01, and signal-cli accepts the backup at 1 March 16:02. Restored, that file gives the worked lot and not the second lot. The backup-due command at 1 March 17:00 queues nothing. At 1 March 17:01, it queues one backup, and restored, that file gives both lots.

Standing alone, `+910000000005` is off Signal, so signal-cli rejects the 16:00 send. BB sends P2, in Note to Self, `The backup did not reach the backup holder. BB tries again in an hour.` P2 records the second lot at 1 March 16:30. The backup-due command at 1 March 16:59 queues nothing. At 1 March 17:00, it queues one backup, and restored, that file gives both lots. Standing alone from that rejection, P2 asks for a backup at 1 March 16:20, and the command at 1 March 16:20 queues one backup.

Standing alone, P2 asks for a backup at 1 March 15:20, and that backup is sent. The backup-due command at 1 March 16:00 queues nothing.

Standing alone, P2 adds Ada from Friends ([menu](menu.md)) at 1 March 15:00 instead of recording the worked lot. The backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`.

Standing alone, P2 adds Ada from Friends at 1 March 13:00, and sets Ada's default trade amount to 25,000 from Friends at 1 March 15:00 instead of recording the worked lot. The backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`. Standing alone, P2 sets Ada's base premium to 4% at 1 March 15:00 instead. The command at 1 March 15:59 queues nothing, and at 1 March 16:00 it queues one backup to `+910000000005`.

Standing alone, P2 adds Ada from Friends at 1 March 13:00, and Ada finishes onboarding at 1 March 15:00 instead of P2 recording the worked lot. The backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`.

With Code item `deactivate-p1`, standing alone, P2 adds Ada from Friends at 1 March 13:00, and deactivates Ada from Friends at 1 March 15:00 instead of recording the worked lot. The backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`.

With Code item `default-minimum-buy`, standing alone, P2 sets the default minimum buy to 2,500 from Desk at 1 March 15:00 instead of recording the worked lot. The backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`, and restored, that file gives the default minimum buy 2,500.

With Code item `default-trade-amount`, standing alone, P2 sets the base premium range to 2% through 8% from Desk at 1 March 15:00 instead of recording the worked lot. The backup-due command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one backup to `+910000000005`, and restored, that file gives the base premium range 2% through 8%.

With Code item `electrum-rpc`, standing alone, P2 turns the Electrum plugin on from Desk at 1 March 15:00 instead of recording the worked lot. The backup-due command at 1 March 16:00 queues nothing. Standing alone, Backups `3` then sends a backup. Restored to an empty folder, it gives a database with the plugin on.

Standing alone, P2 asks for a backup at 1 March 16:00 while the 16:00 backup waits for signal-cli's answer. A second backup-due command at 1 March 16:00 queues nothing. signal-cli then rejects the 16:00 send, and the command at 1 March 16:01 queues one backup.

Standing alone, the fake holds its answer to the 16:00 send, and BB stops before the fake answers. With BB started again, the backup-due command at 1 March 16:30 queues one backup.

Given a new database, with no backup key and no backup holder, the backup-due command at 1 March 14:00 queues nothing. P2 records the worked lot at 1 March 15:00. The command at 1 March 15:59 queues nothing. At 1 March 16:00, it queues one send to P2, in Note to Self, with no file and body `No backup sent. Set the backup key and the backup holder in Desk → Backups.` Once signal-cli accepts it, the command at 1 March 17:00 queues nothing. With no change after that, it queues nothing at 8 March 15:59, and that reminder again at 8 March 16:00. Standing alone, signal-cli rejects the 16:00 reminder, and BB sends P2 nothing about it. The command at 1 March 16:59 queues nothing, and at 1 March 17:00 it queues that reminder again. Standing alone, P2 sets a backup key at 1 March 13:00, and the reminder for that is sent. The 16:00 body is `No backup sent. Set the backup holder in Desk → Backups.` Standing alone, P2 sets backup holder `+910000000005` at 1 March 13:00 instead, and the reminder for that is sent. The 16:00 body is `No backup sent. Set the backup key in Desk → Backups.`

### Command: restore a backup

P2 runs `bitcoin-buddy restore` with a backup file and gives the secret key on stdin.

This runs with Code item `restore` ([roadmap](../roadmap.md#code)).

Given `bitcoin-buddy-backup.age` from the first case above and an empty folder, `bitcoin-buddy restore bitcoin-buddy-backup.age`, with `--data` naming that folder and that secret key on stdin, exits with status 0. `bitcoin-buddy` started next with that `--data` has the worked lot open, with net sats 1,066,666 and purchase cost left 80,000. The worked lot is a restored lot. Desk → Backups shows the key that file was encrypted to, and backup holder `+910000000005`. With Code item `backup-schedule`, the backup-due command at 2 March 10:00 queues one backup to `+910000000005`. Once signal-cli accepts it, the command at 2 March 11:00 queues nothing. Standing alone, the file is the backup the backup-due command made at 1 March 16:00, an hour after the worked lot was recorded, and the backup-due command at 1 March 15:00, on a clock behind the one that made it, queues one backup to `+910000000005`.

Standing alone, P2 records the second lot above after the worked lot and before asking for that backup. `bitcoin-buddy` started next on the restored folder has both lots, and each is a restored lot.

Standing alone, P2 has added `+910000000001` with the values the add-a-P1 seam in [p1](p1.md) gives that number, and that welcome waits on the outbound queue behind another send when the backup is made. `bitcoin-buddy` started next on the restored folder has that P1 and sends no welcome. Standing alone, a `menu` from P2 that BB had read and not answered when the backup was made gets no reply from `bitcoin-buddy` started next on the restored folder. Standing alone, BB's reply to P2 waits on the outbound queue when the backup is made. `bitcoin-buddy` started next on the restored folder shows a `hello` from P2 the P2 main menu ([menu](menu.md)). Standing alone, P2 has announced `Desk note` to `+910000000001` and `+910000000003`, signal-cli has accepted the copy to `+910000000001`, and the other copy waits on the outbound queue when the backup is made. `bitcoin-buddy` started next on the restored folder sends neither that copy nor a result.

With a secret key from another key pair, restore exits with status 1, and `bitcoin-buddy` started next has no inventory lot. A file encrypted to the backup key that is not a BB database also exits with status 1, and `bitcoin-buddy` started next has no inventory lot.

Standing alone, `bitcoin-buddy-backup.age` with its last 100 bytes cut, restored with that secret key, exits with status 1, writes `This backup file is damaged. Get it again from the backup holder.` on stderr, and leaves no `bitcoin-buddy.db` there.

Standing alone, the backup made while that welcome waits, decrypted with that secret key, holds `Type 'trade' or 'buy' to begin your bitcoin journey.`, and the restored `bitcoin-buddy.db` does not. Standing alone, P2 sends `zqxjSECRETzqxj`, and BB had read it and not answered it when the backup is made. Decrypted with that secret key, that backup holds `zqxjSECRETzqxj`, and the restored `bitcoin-buddy.db` does not.

Given a folder whose desk has no lot but the second lot above, where BB was killed right after P2 recorded it, so `bitcoin-buddy.db-wal` holds that lot and `bitcoin-buddy.db` does not, restore of `bitcoin-buddy-backup.age` with that secret key exits with status 1, and both files are unchanged. That folder is moved aside to a new name. The same restore, with the same `--data`, then exits with status 0. `bitcoin-buddy` started next with that `--data` has the worked lot and not the second lot. `bitcoin-buddy` started with `--data` naming the moved folder has the second lot and not the worked lot. Standing alone, only `bitcoin-buddy.db` is moved out of that folder, which still holds `bitcoin-buddy.db-wal`. The same restore exits with status 1, and the folder holds no `bitcoin-buddy.db`.

Standing alone, P2 has added `+910000000001` with the values the add-a-P1 seam in [p1](p1.md) gives that number, and that P1 has finished onboarding and is on More when that backup is made. `bitcoin-buddy` started next on the restored folder gives that P1's `1` no reply. `trade` shows the P1 menu ([menu](menu.md)).

Standing alone, restore of `bitcoin-buddy-backup.age` into an empty folder waits for the secret key. `bitcoin-buddy` started with `--data` naming that folder writes `BB is already running for this data directory.` on stderr, exits with status 1, and leaves no `bitcoin-buddy.db` there. Standing alone, a second restore of that file into that folder, with that secret key, exits with status 1, says on stderr to stop `bitcoin-buddy`, move the folder aside, and restore again, and leaves no `bitcoin-buddy.db` there. Standing alone, that folder is moved aside to a new name while restore waits, and `bitcoin-buddy` is started with that `--data` and stopped. Restore, given that secret key, then exits with status 0. `bitcoin-buddy` started with `--data` naming the moved folder has the worked lot open, and `bitcoin-buddy` started with the first `--data` has no inventory lot. Standing alone, a `bitcoin-buddy.db` is put in that folder while restore waits. Restore, given that secret key, exits with status 1, says on stderr to stop `bitcoin-buddy`, move the folder aside, and restore again, and leaves that `bitcoin-buddy.db` unchanged.
