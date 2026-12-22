---
name: verify-shown-screen
description: Formally check that BB acts on a digit only on the screen its sender was shown, with a TLA+ model of every order of taps, sends, answers, and stops, and a replay of its runs on the real `Bb`. Use when a change touches `screen`, `awaiting_screen`, `outbound`, or `inbox`, `Bb::receive`, `answer_read`, `due`, `answered`, `open_screen`, or `drop_offer`, the wake words or skipping in `menu.rs`, or the send loop in `bot.rs`, and when a Code item sends or drops a screen, such as `accept-offer`, `expire-offer`, `expire-sale`, or `cancel-sale`.
---

# Verify the shown screen

**Rule:** BB acts on a digit only on the screen its sender was looking at when they typed it, and at most once for each time BB sent that screen.

**Harm when it breaks:** a repeated `1` counts as I've paid on a sale nobody paid, or one Confirm records two lots.

It also checks that BB queues no pay screen of a sale that has ended, which [messaging](../../../docs/spec/messaging.md) states. A P1 who got one would pay for a sale P2 cannot confirm.

The rule is in [menu](../../../docs/spec/menu.md), under Restart, and in [ADR-0075](../../../docs/adr/0075-a-messages-screen-reply-and-lot-events-share-one-write.md). The seam tests pin single orders of events. This checks every order within the bounds below. It is extra proof, not the project check: [`tests/README.md`](../../../tests/README.md) is still the gate.

## Run

```sh
.agents/skills/verify-shown-screen/check.sh
```

About five minutes on 12 cores. It needs Java 11 or later and `cargo`. Where Java is missing, as it may be on Cursor Cloud, say in the pull request that this check did not run, and leave it for a local run. The first run downloads TLC 1.7.4, 2.3 MB, checks its SHA-256, and keeps it in `var/verify-shown-screen/`, which git ignores. `check.sh <part>` runs one part, and `check.sh help` lists them. One check runs at a time in a checkout.

| Part | What it does | Good result |
|---|---|---|
| `drift` | Lists what changed since the sync commit in `src/bot.rs` and `src/adapters/signal_cli.rs`, which `replay` does not run | `ok`, or `READ` and you follow [When covered code changed](#when-covered-code-changed) |
| `replay` | Steps the real `Bb` through 500 random runs of the model, and compares `screen`, `awaiting_screen`, `outbound`, `inbox`, the lot of an offer, and the next send after each step | `ok` |
| `model` | Checks every rule in every order of steps, within the bounds | `ok` |
| `breaks` | Breaks one part of the code in the model at a time | `ok`: each break is caught |
| `lag` | Checks the rules when Signal is slow | `KNOWN`: the open finding below |
| `deep` | As `model`, with 3 messages, 2 stops, and no sale that P2 ends or that expires, in about 70 minutes and 30 GB of disk. Not in the default run | `ok` |

`replay` is the part that reads your Rust. `model` reads only the TLA+. So after a change to the code, a pass of `model` alone says nothing about that change.

`SEED=7 RUNS=3000 check.sh replay` replays other runs, and more of them.

## Read a result

Read every result of `model`, `deep`, and `lag` with pstack's `statechart` skill. It runs only when typed, so read its `SKILL.md` and follow it, on a copy of `model/ShownScreen.tla` and its `.cfg` in a scratch folder. It tells a broken rule as its shortest path in plain words. If it asks for a TLC jar, `check.sh` keeps one under `var/verify-shown-screen/tools/`. When the check passes, `statechart` draws the states only of a small model: set the copy to 1 message, 1 send, and 1 stop. That copy never sends an offer. If pstack is not installed, read the steps `check.sh` prints, and the full states in `var/verify-shown-screen/<part>.txt`.

### `replay` differs

It prints the steps so far, then the tables the model expects and the tables BB has. One P1 reads `screen:send`, where `screen` is `none`, `offer`, `prompt` for an offer's address prompt, `sale` for the pay screen, `paid` for that screen after I've paid, or `menu` for any other, and `send` is the id in `awaiting_screen`, or 0. BB shows `offer-of-another-lot` for an offer that is not of the lot offered last. Then come the `outbound` rows as `/id:recipient:due` or `held`, the number of `inbox` rows, and the id of the send BB releases next: 0 while it waits, or `stopped`. The last step is the one that differs.

1. Find the function that step names in [Covered code](#covered-code), and read what it does with those rows.
2. Find that behavior in the spec. If the spec says what the model does, the code has the bug. If the spec says what the code does, the model is out of date: go to [When covered code changed](#when-covered-code-changed).
3. If the spec says neither, stop and ask. Do not choose by which is easier to change.

`the replay program stopped` is neither: a step of [`replay/src/main.rs`](replay/src/main.rs) no longer does what it expects, such as a menu row that moved. Fix the replay.

### `model` or `deep` breaks a rule

The code matches the model, so a broken rule in the model is a candidate bug in BB. Write the path as a run of the replay: it reads lines of `"TRACE;label|tables;label|tables"` from standard input, as `var/verify-shown-screen/traces.txt` shows. If the real `Bb` takes the path, report it with the steps in BB's words, and write the seam test. If it does not, the model is wrong: fix the action that differs.

Never weaken a rule, narrow an action, or drop a break to get a pass. A finding the user accepts goes in [`ISSUE.md`](../../../ISSUE.md) and below.

## Known finding

When Signal is slow, BB can act on a digit typed on an earlier screen. signal-cli answers a send once Signal's server takes it. The phone can get it later, and a digit typed before that reaches BB after the answer. BB then takes it as a digit on the new screen. This is [`ISSUE.md`](../../../ISSUE.md) 24, to settle before `on-device-check`. It tells the ways to it:

- **A repeated tap.** A custody P1 taps `1` twice, on Buy's Confirm or on an offer. The second arrives after signal-cli answers the pay screen, and counts as I've paid.
- **An offer nobody asked for.** A P1 types a digit, and an offer goes out before it arrives. BB takes the digit as an answer to the offer, and `1` accepts an offer the P1 had not seen. In self-custody, `1` only shows the address prompt.
- **P2's alert.** P2 types `1` for Open sales, and the alert that a P1 marked I've paid goes out before it arrives. BB takes that `1` as Confirm fiat, which asks whether the fiat arrived and records nothing. A `2` typed before that question arrives, such as for the second row of Open sales, confirms the fiat. The model has no P2, so `lag` does not reach this one.

`lag` stops at the first break, so it says nothing about the other two, that a screen takes one digit and that no pay screen outlives its sale. If one of those is the one it stops at, `lag` fails. It also fails if the rules start to hold there. Then ISSUE.md 24 is settled: make `lag` a part that must pass, and update this section.

## Covered code

Sync commit: `80d653e9542906af0b142ae739cd6e2e191f288c743cbd534317efec13832797`

The last commit at which someone confirmed that the model describes `src/bot.rs` and `src/adapters/signal_cli.rs`.

| File | Functions | In `model/ShownScreen.tla` |
|---|---|---|
| `src/application/mod.rs` | `receive`, `read`, `answer_read` | `ReadsMessage`, `AnswersOldestMessage` |
| `src/application/mod.rs` | `deactivate_p1` | `Deactivates` |
| `src/application/mod.rs` | `answered` | `ReadsAnswer` |
| `src/application/mod.rs` | `open_screen`, `send_offers`, `announce` | `OpenScreen`, `SendsOffers`, `Announces` |
| `src/application/outbound.rs` | `release` | `Releasable`, `ReleasesSend` |
| `src/application/menu.rs` | `answer`, `p1`, `stays`, `drop_offer`, `drop_shown_offer` | `AnswersOldestMessage`, `ReadsAnswer` |
| `src/application/menu/offer.rs` | `answer` | `AnswersOldestMessage`, for a digit on an offer or its address prompt |
| `src/application/menu/buy.rs` | `open_sale_screen`, and `answer` on the pay screen | `AnswersOldestMessage`, for a P1 with an open sale |
| `src/application/sale.rs` | `open_sale`, where it drops the offer | `OpensSale` |
| `src/application/sale.rs` | `accept_offer` | `AnswersOldestMessage`, for `1` on an offer |
| `src/application/sale.rs` | `mark_paid`, `cancel_own_sale` | `AnswersOldestMessage`, for `1` and `2` on the pay screen |
| `src/application/sale.rs` | `cancel_sale`, `confirm_fiat` | `P2EndsSale` |
| `src/application/mod.rs`, `src/application/sale.rs` | `sale_expiry_due`, `expire` | `ExpiresSale` |
| `src/adapters/sqlite.rs` | the tables, `AUTOINCREMENT` on `outbound.id`, `Immediate` writes | `FirstNewId`, and each action as one step |
| `src/adapters/sqlite/outbound.rs` | all | `OpenScreen`, `CloseScreen`, `WithoutPayScreens`, `ReadsAnswer` |
| `src/bot.rs` | `serve`, `clock_step` | `ReleasesSend` (one send in flight), `Stops`, `Starts`, `ExpiresSale` (only with `inbox` empty) |
| `src/adapters/signal_cli.rs` | `next`, `post` | `wire`, `SignalCliAnswers` |

`replay` runs every row except the last two, which only a reader checks. `drift` names a change to those two, and to no other row.

## When covered code changed

1. Run `check.sh drift` and `check.sh replay`. Read the diff of each function `drift` names against its action in the table.
2. Look for a new way to send, show, or drop a screen. No part notices one: `replay` takes only the steps the model has. These are the calls your change adds or removes:

   ```sh
   git add -N src # so that the diff has new files too
   git diff "$(git merge-base origin/main HEAD)" -- src | grep -E '^[+-].*(await_screen|stop_awaiting|close_screen|drop_offer|drop_shown_offer|open_screen|send_offers|record_lot|open_sale|accept_offer|cancel_own_sale|cancel_sale|confirm_fiat|sale_expiry_due|expire|deactivate_p1|dequeue_answered|dequeue_each_but_an_announcement|dequeue_all_but_a_backup|hold_until|paid_alert|\.screen|\.queue)\('
   ```

   Each one needs an action in the model. A send that shows no screen, such as a backup, a purchase-complete message, an announcement's result, or the notice `mark_paid` sends P2 on another screen, acts as `Announces` does, and needs none. If your change adds a function that sends, shows, or drops a screen, add its name to this command.
3. If the change is intended and the model no longer says what the code does, change the model first: one action for one SQLite write, named for what BB does, with the function in its comment. Add its label to `model/Traces.tla` and its step to `replay/src/main.rs`.
4. If the new code is what keeps the rule true, add its break to `Broken` in the model and to `breaks` in `check.sh`. A check nobody has seen fail proves nothing.
5. Run `check.sh`, then `check.sh deep`.
6. If `drift` named a change, move the sync commit to the commit you read, only after steps 1 to 5. A green run alone does not earn it.

## Bounds and assumptions

Checked: 2 P1s, 2 messages, 4 sends that BB queues, or 3 once P2 ends a sale or one expires, 1 sale that P2 cancels or confirms or that expires, and 1 stop, in every order, with every answer signal-cli gives. `deep` takes 3 messages and 2 stops, and there P2 ends no sale and none expires. A longer run can still hold a bug that none of these reach.

Assumed, and not checked:

- signal-cli writes messages and answers in the order it gets them, on one connection.
- signal-cli is done with a send, or never sends it, before a new bot posts its next one.
- A P1's phone shows the last screen it got. The P1 does not scroll up and answer an older one.

Left out:

- What a digit does on its screen, other than `1` on an offer, and I've paid and Cancel on the pay screen: prices, lots, and the wording. The seam tests cover those.
- The bitcoin address that opens a self-custody sale from an offer. It is one write, as `1` is for a custody P1. The seam tests cover it.
- A slot lot's offer, with a row for each payment slot. Each row does what `1` does on another offer. The seam tests cover it.
- A sale expiry that ends a sale of each P1 in one write. The model ends one sale in a run.
- A P1 `send_offers` skips because their default trade amount is above every account cap. That P1's rows stay as they were. The seam tests cover it.
- Offer expiry. It sends, shows, and drops no screen, and `1` on that offer then opens no sale. The seam tests cover it.
- P2, and every screen of P2's. The alert in `mark_paid` opens a sale that P2 did not ask for, as an offer does for a P1, through the same `open_screen` and `answered`. `tests/mark_paid.rs` and `tests/fake_signal_cli.rs` cover it: which of P2's screens it replaces, two alerts in a row, P2's digit before signal-cli's answer, and an alert signal-cli rejects.
- P2's `menu`, and a wake word from a P1 who has not finished onboarding, which shows the onboarding step to answer. They share `answer_read`, `open_screen`, and `answered` with a finished P1's wake word, but the model and the replay have only P1s who finished onboarding.
- A screen that changed under its sender with no new send, such as a list whose record changed. [Menu](../../../docs/spec/menu.md) has its own rule for that.
- Restore, which empties all four tables in one write, two bots on one database, and disappearing messages.
