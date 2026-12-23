---
name: verify-bb
description: Drive Bitcoin Buddy's Signal menus as P2 and P1s do, against `bitcoin-buddy dev` (fake signal-cli, scratch database), and keep transcripts and database rows as proof. Use to prove a menu, prompt, or flow change works in the running bot, after the seam tests pass. Not for P2's phone, real signal-cli, a live price oracle, or a real chain.
---

# Verify BB

BB's only UI is Signal chat. P2 talks to the bot in Note to Self, because the bot runs as P2's own Signal account. P1s message P2's number. In dev, `bitcoin-buddy dev` runs a fake signal-cli at `tcp://127.0.0.1:8765` and the bot against it in one process, and `bitcoin-buddy client <signal-number>` is one person's Signal on that fake. [`bb.sh`](bb.sh) wraps both.

Use seeded fixture numbers only: P2 is `+910000000000`. Use `+910000000001`, `+910000000002`, and so on for P1s.

This is proof for a pull request. It is not the project check. [`tests/README.md`](../../../tests/README.md) is still the gate.

## What dev can and cannot prove

- Real: the bot, the signal-cli adapter on the wire, SQLite, every menu and prompt.
- Faked at the same boundaries the tests use: signal-cli (the fake), the price oracle (`--spot`, or no spot), and Electrum RPC (`--deposit-address`, or no daemon).
- Not reachable here: P2's phone and Termux, real signal-cli, a live oracle, a real chain, files (the fake passes on no attachment), and anything that waits on the clock. The feature map lists each such case under [Not reachable in dev](features/README.md#not-reachable-in-dev). The seam tests cover them with the fakes.

## Launch

```sh
.agents/skills/verify-bb/bb.sh launch --spot 9000000
```

It builds `target/debug/bitcoin-buddy` and makes `var/verify-bb/<run>/`. Then it starts `bitcoin-buddy dev` with `HOME=<run>/home`, so `~/.bitcoin-buddy-dev` starts empty and the user's own dev database is never touched. It waits for the URL line. Then it sends `menu` as P2 and requires `1. Open sales` back, or the desk currency pick on a fresh desk. That probe is the first message, so it gets the welcome above the pick, and `evidence/launch-probe.txt` keeps it. It does not pick, so the run picks the desk currency next. Ready is the line `ready: tcp://127.0.0.1:8765, pid <pid>, run <dir>`.

- Flags: none (no spot, so there is no price), `--spot <fiat-per-bitcoin>`, `--deposit-address <mainnet-address>` (a fixture daemon, with the Electrum plugin on at each start), or `--spot` followed by `--deposit-address`. `dev` takes no other order. To change a flag, run `cleanup`, then `launch` again.
- One run at a time: the port is fixed. If 8765 is taken, launch stops and names the pid. That may be the user's own `bitcoin-buddy dev`. Ask the user. Don't kill it.
- `cargo` is used from `PATH`, or `~/.cargo/bin/cargo`.

## Doctor

```sh
.agents/skills/verify-bb/bb.sh doctor
```

Read-only. It exits 1 unless the dev pid is up, port 8765 belongs to that pid, and no file under `src/`, `domain/src/`, or `Cargo.toml` changed after the launch's build. A changed file means a stale build: run `cleanup`, then `launch` again. It also lists each terminal and whether it is up. Run it first whenever a reply looks wrong.

## Drive

```sh
B=.agents/skills/verify-bb/bb.sh
$B listen +910000000001          # open a terminal that only receives, for now
$B say +910000000000 menu        # one message; prints every new message, per terminal
$B say +910000000001 trade
$B show +910000000001            # that number's whole transcript
$B db "select * from p1;"        # read-only query on the dev database
$B snapshot after-confirm        # copy the database into evidence
$B note "add-p1: confirm"        # a marker line in session.log
$B play .agents/skills/verify-bb/baselines/p1-asha.txt   # run a script of steps
$B restart                       # stop the bot and start it again on the same database
```

- `say` sends one line, then waits. It stops after 1 second with no new message (`BB_QUIET`), or after 5 seconds with none at all (`BB_WAIT`). Then it prints each terminal's new messages under `--- <number> received ---`. When the sender got nothing back, it ends with `(no reply to <number>)`, or prints only `(no reply within 5s)` when no terminal got anything. No reply is the expected result for a P1's text outside a menu and for a number that is not a P1. P2's section may still show that text, as below.
- The first `say` from a number opens that number's terminal.
- Run `listen` for a person before any step that messages them, such as Add's Confirm, which sends the P1 their invitation. The fake delivers only to a connected terminal. A message to a number with no terminal open is lost, and BB has already counted it as sent.
- P2's transcript also shows each message a P1 sends, because the bot is P2's account. P2's own lines don't echo.
- Send replies exactly as the screen asks: a digit on a menu, `0` for Back, `menu` to return P2 to the main menu. The P1 wake words are `trade` and `buy`.
- `play` runs a script, one step per line: `say <number> <text>`, `listen <number>`, `note <text>`, or `expect <text>`. `expect` stops the script unless the last `say` printed that text. Lines starting with `#` are skipped. [`baselines/`](baselines/) holds scripts for the common starting states.
- `restart` stops this run's bot, starts it again with the same flags and database, and reopens each terminal that was open. It proves what survives a restart ([system.md](features/system.md)).
- Tables: `p1`, `onboarding`, `lot_event`, `screen`, `outbound`, `inbox`, `backup`, `kept_spot`, `default_minimum_buy`, `base_premium_range`, `desk_currency`, `electrum_plugin`, `p2`, `awaiting_screen`, `announcement_copy`, `referral_commission`.

The recipes are in the [feature map](features/README.md).

## Evidence

Everything lands in `var/verify-bb/<run>/evidence/`. `var/` is git-ignored.

- `session.log`: every line sent, every reply, and every query with its output, in order.
- `<signal-number>.txt`: each terminal's transcript.
- `dev.log` and `launch-probe.txt`.
- `db-<time>[-label].db`: each `snapshot`, plus `db-<time>-final.db` that `cleanup` writes after it stops the bot.

Proof standards:

- Act only as a person would: lines sent from a terminal. Never write the database, and never call `Bb` or a test helper.
- Pair each reply with its side effect: the rows in `lot_event` or `p1`, or the message that reached the other person's terminal.
- Quote reply text and compare it with the copy in `docs/spec/`. A reply that differs is a finding, even when the flow goes on.
- A row whose Code item has not landed answers `To be implemented.`. A journey that reaches one reports that. It doesn't pass. [`docs/STATUS.md`](../../../docs/STATUS.md) names the next item.

## Cleanup

```sh
.agents/skills/verify-bb/bb.sh cleanup
```

It closes each terminal and stops the dev pid this run started, after checking that the pid is `bitcoin-buddy`. It snapshots the final database into evidence, then removes `home/` and `term/`. It prints `stopped. evidence kept at <dir>/evidence`. Run it after every failed attempt too. Never `pkill bitcoin-buddy` or kill by name: the user may have their own bot or dev run.

## Helper

[`bb.sh`](bb.sh) is a test harness for this skill, not part of BB, and never runs in production. It assumes one agent running one command at a time. It is bash 3.2 compatible and needs `sqlite3` and either `lsof` or `ss`. `bb.sh` with no arguments prints its usage. Each terminal is a `bitcoin-buddy client` that reads a fifo in `term/`, and a `sleep` holds the fifo open so the client's input never ends. `cleanup` stops the `sleep`, and the client exits once 2 seconds pass with no message.
