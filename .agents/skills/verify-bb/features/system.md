# Restart, the data-folder lock, and restore

What happens around the menus: screens and sales survive a restart, a second bot on the same data folder is refused, and `bitcoin-buddy restore` refuses what it can't install.

## Sub-features

- `restart`: after the bot stops and starts again, each person's next message is answered from the screen they were on.
- `lock`: a second `bitcoin-buddy dev` on the same data folder exits with `BB is already running for this data directory.`.
- `restore-errors`: each refusal `restore` prints. The refusal of a backup that holds no BB database needs the `age` command.
- `restore-success`: installing a real backup. Not reachable in dev: no backup file can be made.

## How to get to it (user POV)

- P2 runs `bitcoin-buddy`, `bitcoin-buddy dev`, and `bitcoin-buddy restore <backup-file> [--data <folder>]` on the phone. Here, `bb.sh restart` and the commands below stand in.

## Driving it with bb.sh

Preconditions:

- A launch with `--spot 9000000`, [baselines/p1-asha.txt](../baselines/p1-asha.txt) and [baselines/lot-1.txt](../baselines/lot-1.txt) played, and Asha's sale open ([buy.md](./buy.md) up to the pay screen).
- `R="$(cd var/verify-bb/current && pwd -P)"` and `BIN=target/debug/bitcoin-buddy`.

- **Lock (`lock`).** Run `HOME="$R/home" "$BIN" dev --spot 9000000; echo "exit=$?"`. It prints `BB is already running for this data directory.` and `exit=1`.
- **Restart (`restart`).** As P2: `menu`, then `6` (Desk). Run `$B restart`. It prints `restarted: pid <pid>; terminals reopened: ...`, and `$B doctor` exits 0. As P2: `5` gets Backups, because the Desk screen survived. As Asha: `trade` gets her pay screen, because the sale survived.
- **Restore refusals (`restore-errors`).** Make a scratch folder inside the run: `X="$R/home/restore"; mkdir -p "$X"; printf 'not an age file\n' > "$X/backup.age"`. Then:
  - `"$BIN" restore "$X/missing.age" --data "$X/a" </dev/null` prints `<path>: No such file or directory (os error 2)`, exit 1.
  - `"$BIN" restore "$X/backup.age" --data "$R/home/.bitcoin-buddy-dev" </dev/null` prints `This folder holds a database. Stop bitcoin-buddy, move the folder aside, and restore again.`, exit 1.
  - `"$BIN" restore "$X/backup.age" --data "$X/b" </dev/null` prints `That secret key does not open this backup.`, exit 1.
  - `echo AGE-SECRET-KEY-1GQ9778VQXMMJVE8SK7J6VT8UJ4HDQAJUVSFCWCM02D8GEWQ72PVQ2Y5J33 | "$BIN" restore "$X/backup.age" --data "$X/c"` prints `This backup file is damaged. Get it again from the backup holder.`, exit 1.
  - With the `age` command installed, `age -r age1t7rxyev2z3rw82stdlrrepyc39nvn86l5078zqkf5uasdy86jp6svpy7pa -o "$X/other.age" "$X/backup.age"` makes a real backup file that holds text, not a database. Then `echo AGE-SECRET-KEY-1GQ9778VQXMMJVE8SK7J6VT8UJ4HDQAJUVSFCWCM02D8GEWQ72PVQ2Y5J33 | "$BIN" restore "$X/other.age" --data "$X/d"` prints `This backup does not hold a BB database.`, exit 1. Without `age`, report this refusal as skipped (needs age).

## Gotchas

- `restart` stops only this run's bot and starts it with the same flags and database. Messages BB sends while it starts reach no terminal, because the terminals reconnect after.
- Each terminal's transcript gets the line `signal-cli connection: signal-cli closed the connection` at a restart.
- The secret key above is the `age` crate's public test key (`TEST_SK`, paired with the `TEST_PK` in [backups.md](./backups.md)).
- Without `--data`, `restore` installs into `~/.bitcoin-buddy`, the real bot's folder. Always pass `--data` inside the run.
- Keep scratch folders under `$R/home`, so `cleanup` removes them.
