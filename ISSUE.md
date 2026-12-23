# Issues

Open questions to settle later.

A settled item is removed. The others keep their numbers.

## 13. How does BB restrict access to P2's Signal RPC?

**Review severity** Critical

Settle this before Code item `on-device-check`.

The documented phone setup exposes Signal RPC on unauthenticated loopback TCP. Another app on P2's phone that can reach the port can receive messages from P2's personal account and send as P2. The phone setup needs an RPC channel that other apps cannot access. With the Electrum plugin on, such an app can also make BB pay from the inventory wallet, with an external sale to its own address and Pay now. [Messaging](docs/spec/messaging.md) · [ADR 0072](docs/adr/0072-the-bot-runs-as-p2s-own-signal-account.md) · [Android security guidance](https://developer.android.com/privacy-and-security/security-tips#ip-networking)

## 14. Does signal-cli keep message bodies out of stdout on P2's phone?

**Review severity** Medium

Settle this before Code item `on-device-check`.

By default, signal-cli prints decrypted message bodies to stdout after BB subscribes, including conversations outside BB. The documented launch now uses `--no-receive-stdout`. Verify on P2's phone that messages still reach BB and the daemon keeps their bodies out of stdout. [Messaging](docs/spec/messaging.md) · [signal-cli daemon options](https://github.com/AsamK/signal-cli/blob/v0.14.9/man/signal-cli.1.adoc#daemon)

## 15. Which Java runtime and native library does P2's phone need?

**Review severity** High

Settle this before Code item `on-device-check`.

signal-cli 0.14.9 requires Java 25 or later and a compatible native `libsignal-client` library. Its JVM distribution bundles the Linux library for x86_64. If P2's Debian proot runs on aarch64, provide a compatible Linux aarch64 library. [`scripts/install.sh`](scripts/install.sh) installs Java 25, and adds the aarch64 library that [signal-libs-build](https://github.com/exquo/signal-libs-build) publishes, checked by SHA-256. On an Android 16 arm64 emulator, the daemon starts with them, with no account linked.

Not settled:

- Whether BB can subscribe with that runtime and library on P2's phone, with an account linked.
- Whether P2 trusts that build of the library, which handles the account's keys, or BB builds it from Signal's source.

[Messaging](docs/spec/messaging.md) · [signal-cli requirements](https://github.com/AsamK/signal-cli/blob/v0.14.9/README.md#installation) · [Native library guide](https://github.com/AsamK/signal-cli/wiki/Provide-native-lib-for-libsignal)

## 16. Does BB keep what a P1 writes to P2 as a friend out of the SQLite file?

**Review severity** High

Settle this before Code item `on-device-check`, the first item that runs BB on P2's own account.

The bot writes each message from P2 or a P1 who is not deactivated to the SQLite file, and BB removes it in the write that answers it ([messaging](docs/spec/messaging.md)). That removal overwrites the message in `bitcoin-buddy.db`, but `bitcoin-buddy.db-wal` keeps its text until SQLite reuses that space or BB closes the database. Android usually stops BB without closing it. A copy of BB's folder can then hold what a P1 wrote to P2 as a friend. The bot writes no message from any other sender.

Not settled:

- Whether a P1's message that no screen uses, such as `thanks`, stays out of the file too. That drops the write that keeps a message signal-cli no longer holds ([messaging](docs/spec/messaging.md)), so it needs an ADR.
- Whether BB clears `bitcoin-buddy.db-wal` after each write. That costs a flush per write, and an open read, such as a backup's, can block it.

## 18. Should BB move its Signal client to presage?

Settle this before Code item `verifiable-build`. It would change that item's Termux target and the phone setup of `on-device-check`.

[ADR-0003](docs/adr/0003-phone-stack.md) keeps signal-cli over [presage](https://github.com/whisperfish/presage). presage inside the BB binary needs no Java and no Debian proot, so it would also settle 15. An Android 14 arm64 emulator ran a Termux-free APK containing presage and BB v0.0.52, and BB replied to a fixture P1.

Not settled:

- Whether BB can use a presage store that keeps unrelated message bodies off disk and keeps protocol state and chat timers. presage saves each received message before BB sees it. A `save_message` that does nothing is the option to test.
- Whether a backup's send carries the backup holder's disappearing-message timer.
- Whether BB tells P2's Note to Self from P2's messages to friends, when both arrive as sent transcripts.
- Whether, on P2's phone, BB links, sends a welcome to a Signal number, replies to a P1 known only by UUID, and recovers after screen-off idle or after Android stops it.
- Whether BB can ship under the AGPL.
- Whether BB pins a git commit. presage's April 2026 fix that tells a timer turned off from messages that expire immediately is on main, after 0.7.0.

## 19. Where is the BB binary published, and how is it signed?

Settle this before Code item `publish-binary`.

[ADR-0079](docs/adr/0079-publish-a-termux-binary-anyone-can-rebuild.md) says P2 installs a published binary that anyone can rebuild to the same SHA-256. It does not say where the binary and its SHA-256 are published, or which key signs them.

## 21. Does Record a lot ask again for a price far from spot?

Settle this before Code item `send-offers`, whose offers are priced from the base price.

The acquisition-price and base-price prompts accept any price from Rs. 1,00,000 to Rs. 10,00,00,000 per bitcoin. That range stops `1`, but not one dropped or extra zero, such as `8,00,000` for `80,00,000`. Edit the base price does not work yet.

Not settled:

- Whether each prompt asks again when its price is more than 50% away from spot.

What the prompts do when the oracle has no spot is a separate issue.

## 24. Does BB read a P1's next digit only after the P1 has the screen?

**Review severity** Medium

Settle this before Code item `on-device-check`, the first item that runs BB on a real phone, where how late a screen arrives can be measured.

BB skips a sender's messages until signal-cli answers the send that shows that sender's screen, so that a repeated `1` never counts as I've paid ([menu](docs/spec/menu.md)). signal-cli answers once Signal's server accepts the send, and the P1's phone can get it later. A custody P1 who taps `1` again on Buy's Confirm or on an offer before the pay screen arrives then marks I've paid. P2 gets a false alert, the sale no longer expires, and the P1 cannot cancel it. No bitcoin moves, because P2 confirms fiat only after it arrives. On a slot lot's offer, a custody P1 who repeats `2` opens the sale on the second payment slot, then cancels it. BB tells that P1, and the offer is gone.

An offer opens its screen without that P1 asking, so one tap is enough there. A P1 types `1` for Buy on the P1 main menu, and an offer to that P1 goes out before the `1` reaches BB. Once signal-cli answers the offer's send, BB reads that `1` on the offer. In custody mode it accepts an offer that P1 has not seen, which opens a sale and reserves its fiat. In self-custody it shows the address prompt, and nothing is reserved.

P2's alert that a P1 marked I've paid opens that sale the same way, when P2 is on the P2 main menu. P2 types `1` for Open sales there, and the alert goes out before that `1` reaches BB. Once signal-cli answers the alert, BB reads that `1` as Confirm fiat. A `1` that P2 repeats to open the first sale in Open sales is Confirm fiat too. Neither confirms fiat, because Confirm fiat first asks whether that fiat arrived, and only `2` answers yes ([menu](docs/spec/menu.md)). A `2` that P2 sends before that question reaches the phone, such as for the second sale in Open sales, still confirms fiat P2 has not checked. No command undoes it, and in self-custody the next payout batch pays that P1's sats.

A repeated `2` on a sale cancels nothing, because Cancel shows a confirm ([menu](docs/spec/menu.md)). A `1` meant for Confirm fiat can still land on that confirm, if P2 sends it before the confirm reaches the phone.

Acknowledge can record a fee P2 did not mean to record too. Its Confirm is `2`, so a repeated `1` records nothing ([menu](docs/spec/menu.md)). A late `2` meant for an earlier confirm can still land on a newer one, for another payout batch or another on-chain fee, before the phone has it. No command changes the fee that BB then records.

Proposal: BB reads that sender's messages once Signal's delivery receipt for that send arrives, in place of signal-cli's answer. That changes a rule that landed with `outbound-queue`, so it needs an ADR.

Not settled:

- Whether a delivery receipt reaches the bot on P2's phone. signal-cli 0.14.9's `JsonReceiptMessage` has `isDelivery` and the `timestamps` of the sends it answers, so its JSON-RPC can carry one. No run has shown one.
- Whether moving I've paid off `1` is enough instead. The row left on `1` takes the repeated tap, and Cancel there would cancel the sale the P1 just opened. It does not help with an offer.
- Whether a digit the P1 typed before the offer arrived always reaches signal-cli before the offer's delivery receipt. If not, the proposal does not settle the offer.

## 25. Does Add take P2's own number as a P1?

Settle this before Code item `on-device-check`, the first item that runs BB on P2's own account.

Friends → Add accepts P2's own number, because a Signal number that is not already a P1 needs only the shape in [messaging](docs/spec/messaging.md) ([menu](docs/spec/menu.md)). BB reads every message from that number as P2's, so that P1 never finishes onboarding or opens a sale, and its welcome and each announcement go to P2's Note to Self. Backups → Backup holder already refuses P2's own number ([backup](docs/spec/backup.md)).

Proposal: Add's Signal-number prompt refuses P2's own number and repeats, as Backup holder does. The rule that deactivating that P1 removes nothing queued to P2 ([p1](docs/spec/p1.md)) then goes too.

## 28. Can a P1 go back to an offer they left?

Settle this before Code item `publish-binary`.

BB holds an offer only as that P1's screen ([menu](docs/spec/menu.md)). Anything that shows that P1 another screen drops the offer, with hours of its 24 left: `0` on the offer, `trade` or `buy`, and an offer on a second offered lot. That P1 can no longer accept it, and no message says so. The offer's own message is still in their chat, and a `1` they send after reading it answers the screen they are on now.

Every P1 who holds an offer on one offered lot gets one on the next, so once P2 records a second offered lot, no P1 can accept on the first. When signal-cli rejects the second offer for a reason other than a network failure, that P1 has neither.

Proposal: BB keeps each offer until it expires, and a wake word shows the latest one, as it shows an open sale's pay screen. `0` there shows the P1 main menu.

## 35. Does sale expiry wait when BB was offline and did not restart?

**Review severity** Medium

Settle this before Code item `publish-binary`. The phone check shows how often it happens.

A sale expiry waits one minute after signal-cli answers `subscribeReceive`, so that BB first reads an I've paid that waited at Signal ([clock](docs/spec/clock.md)). BB subscribes once, when it starts. When P2's phone loses its network for hours, BB keeps running. An I've paid sent meanwhile waits at Signal. When the 24 hours end before the network is back, the sale expires before BB reads it. That P1 is told they did not mark I've paid, and another sale can take those sats. No bitcoin moves, because P2 cannot confirm the fiat of an expired sale, even after it arrives. This was read in the code, not run.

Not settled:

- How BB learns that signal-cli was offline.

## 36. What does BB do with a custody-reserve payout below 546 sats?

**Review severity** Medium

Settle this before Code item `publish-binary`.

Bitcoin nodes do not relay an output that is too small. Bitcoin Core's limit depends on the address type, from 294 sats for a `bc1q` address with one key to 546 sats for an address that starts with `1`. A send-now external sale takes 546 sats or more for that reason. No spec states a least for the custody-reserve payout ([payouts](docs/spec/payouts.md)). It is that small when an acquisition fee of 200 sats is the only thing in it, or a send-later final sale of 200 sats. Below its address type's limit, P2 cannot broadcast it with the plugin off. With the plugin on, Electrum 4.8.1 signs it, as a run on 200 sats showed. BB then records it as sent and broadcasts it every hour, and it never confirms. The lot can lock, because P2 can acknowledge a payout that was not broadcast.

Not settled:

- Whether BB refuses the entry that would make the payout that small, or the lot owes no custody-reserve payout below 546 sats.

# After the phone check

Gemini, Codex, and one unnamed model each reviewed the whole repository, between v0.0.122 and v0.0.125. Claude checked their findings against v0.0.128. This section holds the conclusions, with Claude's severities. Nothing here starts before Code item `on-device-check` is done.

Suggested order: 29, 30, 31, then [Small fixes](#small-fixes). P2 decides 32 and 33.

## 29. How does the bot stop a send that hangs or is out of date?

**Review severity** Medium

Settle this before Code item `publish-binary`, the first item after the phone check.

Each of these was reproduced against a fake signal-cli:

- After a backup, the bot reads the backup holder's chat timer, and sends nothing until signal-cli answers ([`bot.rs:80`](src/bot.rs)). That read has no time limit. While it has no answer, BB replies to no one until it restarts. The read of an outgoing send's file has no time limit either.
- The bot reads an announcement's file before it posts the announcement, and does not look at the queue again ([`bot.rs:69`](src/bot.rs)). A P1 whom P2 deactivates during that read still gets the announcement.
- An answer with no error counts as accepted, even with no timestamp ([`signal_cli.rs:473`](src/adapters/signal_cli.rs)). [Menu](docs/spec/menu.md) asks for a timestamp. In the same way, a file read that returns no data sends an empty file. That last case was read in the code, not run.

Proposal: give both reads a time limit, check that a send is still queued just before posting it, and take an answer only with its timestamp or its data.

Not settled:

- What BB does with a send whose file read runs out of time: try it again, or drop it.

## 30. What does restore check before it installs a backup?

**Review severity** Medium

Settle this before Code item `publish-binary`, the first build whose backups must survive a later one.

Restore replays the lots and clears the tables a restore drops, and checks nothing else ([`restore.rs:41`](src/application/restore.rs)). An encrypted SQLite file with six empty tables, and not the columns BB needs, restored without an error, and BB then could not open it. [Backup](docs/spec/backup.md) says that restore installs nothing when the file is not a BB database.

Proposal: before it installs the copy, restore checks that the file has BB's tables and columns, and reads every record. It checks before BB opens the copy, because opening it creates a missing table.

Not settled:

- Whether restore shows P2 what the file holds. A backup is encrypted to the backup key but not signed, so anyone who has that public key can make a file that restore accepts.

## 31. Does a queued send say what it is for?

**Review severity** Low

Settle this with 28, before Code item `publish-binary`.

BB removes some queued sends that a later change makes wrong, such as a pay screen after a cancel, or an announcement to a P1 whom P2 deactivates. It does not remove these two, which were reproduced after a network failure:

- A P1 gets the offers on two offered lots, one after the other, and can accept only the second.
- After P2 changes the backup holder, BB keeps trying to send the queued backup to the old one. The new one gets a backup only after the old send leaves the queue, or after BB restarts.

Proposal: each queued send records what it is for, and a change that makes it wrong removes it. An offer on a second lot does not make the first one wrong, because that P1 is owed both. 28 decides how a P1 can accept either.

## 32. Does BB check one exchange's price against the other?

Settle this before Code item `publish-binary`.

Spot is the price of CoinDCX's latest trade, and BB asks Zebpay only when CoinDCX gives none ([sale](docs/spec/sale.md)). One odd trade that BB accepts as spot sets the price of each sale a P1 opens with Buy until BB fetches again, which is at least 5 minutes later. An offer is priced from the lot's base price, so it is not affected. The base price stops a sale that is too cheap for P2. Nothing marks a price as too dear for the P1, who sees the price and confirms it before the sale opens.

Not settled:

- Whether BB asks both exchanges, and what it does when they are far apart. Zebpay's price has no time, so BB cannot tell which one is old.

## 33. What starts BB again when it stops?

Settle this before Code item `publish-binary`. The phone check shows how often it happens.

BB exits when its connection to signal-cli fails, and no spec says what starts it again.

BB also answers the messages it had already read before any new one. A write that failed once works after the restart. A message that fails every time would stop BB at every start. No such message is known: about 930,000 random steps, with sales, restarts, and failed sends, found none. Dropping a message after several failures could lose an I've paid, so that needs an ADR.

## Small fixes

- [`address.rs:77`](domain/src/address.rs): The Base58 check has no length limit. A text of 65,536 characters took 2.4 seconds on a Mac. Gemini.
- [`pricing.rs:48`](domain/src/pricing.rs): After the phone's clock is set back, BB takes a kept spot as fresh until the clock is 5 minutes past the time it was fetched, however long that takes. [`price_oracle.rs:53`](src/adapters/price_oracle.rs) reads the age of a CoinDCX trade the same way. Codex.
- [`sqlite.rs:61`](src/adapters/sqlite.rs): The database ignores case only for ASCII letters, so it takes both `Zoë` and `ZOË`. [P1](docs/spec/p1.md) says it refuses the second. The menus do refuse it. Gemini and Codex.
- [`sqlite.rs:303`](src/adapters/sqlite.rs): `lot_event` has no index on its lot, and with the Electrum plugin off the bot reads every lot on each pass of its loop. With 100 lots and 5,100 events, one read took 18 ms, and 6 ms with an index. All three.
- [`sqlite.rs:29`](src/adapters/sqlite.rs): The comment says that an answered message leaves no text in the file. The `-wal` file can still hold it, as 16 says. Claude.
- [`inventory.md:9`](docs/spec/inventory.md): The spec gives a fallback for a lot recorded event with no net sats. The decoder refuses that event, and `AGENTS.md` allows no such fallback. Claude.
- [`__init__.py`](src/bitcoin_buddy/__init__.py): A leftover Python file that nothing uses. Gemini.

## Checked and dropped

- SQLite's settings are right: foreign keys are on, `synchronous` is `FULL`, and the busy timeout is 5 seconds.
- Two lot events cannot share an id. BB sets each event's place inside the write, and the database refuses a repeated one.
- `spawn_blocking` around the spot fetch gains nothing, because the bot waits for each answer. [ADR-0080](docs/adr/0080-fetch-spot-inside-the-messages-write.md) accepts that wait.
- Restore's message when another process holds the lock is the one that [backup](docs/spec/backup.md) asks for.
- The larger refactors wait until the items above are done: serde derives, moving the signal-cli types to the ports, and splitting the large files.

# Review notes

Minor findings that a review left on a pull request. [`review-loop`](.agents/skills/review-loop/SKILL.md) adds them under `## PR <number>`, one line each: the file and line, the defect, and the reviewer. A note is removed when it is fixed or no longer true.

## PR 16

- [`SKILL.md:11`](.agents/skills/review-loop/SKILL.md): The loop runs `review.sh` from the pull request's own checkout, with the user's GitHub login, so on someone else's branch it runs their script. Fix this before the loop runs on an outside contributor's pull request. CodeRabbit, which rated it major.
- [`review.sh:66`](.agents/skills/review-loop/review.sh): Cursor and Antigravity run a checkout's hooks outside any sandbox, so their read-only reviews still run them. Antigravity also starts the checkout's MCP servers. Codex and Gemini.
- [`review.sh:171`](.agents/skills/review-loop/review.sh): CodeRabbit posts its result as a commit status when it cannot create a check run. `coderabbit` reads only check runs, so it waits and exits 5. Codex.
- [`review.sh:197`](.agents/skills/review-loop/review.sh): `coderabbit` saves a request before it posts it, so a stop between the two leaves the request unsent, and the next run waits and exits 5. Codex and CodeRabbit.

## PR 19

- [`signal_cli.rs:326`](src/adapters/signal_cli.rs): Writing a `getAttachment` request is outside the 5 seconds, so the bot waits longer while signal-cli reads nothing. CodeRabbit.

## PR 21

- [`buy.rs:148`](src/application/menu/buy.rs): A `1` or `2` that a P1 sent on a cancelled sale's pay screen can arrive after the pay screen of that P1's next sale. It then marks I've paid on the next sale, or cancels it. BB reads a digit on the screen its sender has now, and `Message` carries no time. The delivery receipt that 24 proposes does not stop it. CodeRabbit.

## PR 31

- [`payouts.md:73`](docs/spec/payouts.md): The spec sends retry-due-payouts every hour, and the bot has no hourly wake. With the plugin off nothing differs, because the bot wakes at the next due time. Code item `electrum-send` needs the hourly wake, for a payout the daemon did not sign. Codex.
- [`lot.rs:569`](domain/src/lot.rs): Replaying a lot checks each sale allocation against every payout batch before it, so the work grows about with the cube of the batches. A lot with 100 batches takes 0.86 ms on a Mac. A set of the batched allocations, built once for each check, would stop that. Codex and CodeRabbit.

## PR 32

- [`payout.rs:51`](src/application/payout.rs): The acknowledgement command panics on an on-chain fee wider than 64 bits, where the lot event is encoded. P2 cannot type one, and the acquisition fee has the same limit. Codex.
- [`payouts.rs:190`](src/application/menu/payouts.rs): If a payout batch is acknowledged outside P2's chat while P2 is at its fee prompt, an invalid fee shows `That was not accepted.` above the list. Nothing in the bot does that today. Gemini.

## PR 33

- [`fake_signal_cli.rs:799`](tests/fake_signal_cli.rs): No test fails when the bot waits a little for one file's answer before it asks for the next file, so an answer that takes almost 5 seconds could come too late. Codex and Gemini.
- [`fake_signal_cli.rs:862`](tests/fake_signal_cli.rs): No test fails when the bot drops the second file that signal-cli holds, because each case shows only the first image. A PDF and then an image in one message would show it. Codex.

## PR 34

- [`findings.jq:15`](.agents/skills/review-loop/findings.jq): In a CodeRabbit thread with no badge line, a badge quoted as code, such as `_🟠 Major_`, sets the severity before a later marker does. No thread seen so far lacks its badge line. Codex.
- [`review.sh:72`](.agents/skills/review-loop/review.sh): The PR 16 notes on `review.sh` cite lines 66, 171, and 197. That code is now at lines 72, 181, and 207. Grok.

## PR 36

- [`custody_reserve.rs:58`](src/application/menu/payouts/custody_reserve.rs): With the Electrum plugin on and every payout batch acknowledged, a custody-reserve payout that has its address still says `Acknowledge each payout batch of this lot first.`, though the lot owes none. With the plugin off, that payout is returned at once. Code item `electrum-send` builds that screen. Codex.
- [`custody_reserve.rs:294`](src/application/menu/payouts/custody_reserve.rs): After a restart that turns the Electrum plugin on or off, a digit that repeats the reserve-address confirm keeps the line it showed about returning the payout. `1` checks again, so no payout is returned without that line. Gemini.

## PR 37

- [`install.sh:174`](scripts/install.sh): `bb start` returns before the loop it starts takes the lock, so a `bb stop` right after it says BB is not running, and BB then starts. Codex and Grok.
- [`install.sh:162`](scripts/install.sh): While the loop stops signal-cli after BB exits, it ignores TERM, so a `bb stop` in that second is lost and BB starts again 10 seconds later. Codex.
- [`install.sh:61`](scripts/install.sh): An upgrade asks for P2's name again and does not use it, because the phone is already linked. Codex.
- [`install.sh:226`](scripts/install.sh): The link code is saved over a file named `bitcoin-buddy-link.png` already in Downloads, and that file is then deleted. Codex and Grok.
- [`install.sh:113`](scripts/install.sh): A build stopped part way leaves its folder and partial `target`, and each rerun makes another. Codex and Grok.
- [`install.sh:31`](scripts/install.sh): Once cargo is installed the check needs 1.5 GB, and its message says 1 GB. Grok.
- [`install.sh:185`](scripts/install.sh): After the loop alone is killed by hand, `bb stop` says BB is not running and keeps Termux's wake lock, and signal-cli and BB can outlive it. Android stops all of Termux, wake lock included. Grok and CodeRabbit.
- [`install.sh:249`](scripts/install.sh): Two installers run at once on one phone share `bb`, so the first can say BB is installed while the second's number runs. CodeRabbit.
- [`install.sh:237`](scripts/install.sh): A code scanned by another account links that account, and a new code leaves that link in place. Signal lists it under that account's Linked devices. CodeRabbit.
- [`install.sh:205`](scripts/install.sh): The boot hook and `bb` exist before Signal is linked, so a start before linking restarts signal-cli every 10 seconds. `bb start` says BB is starting, not that it answers. Grok and CodeRabbit.
- [`install.sh:151`](scripts/install.sh): Another program that takes port 7583 after the check and before signal-cli binds it gets BB's connection. CodeRabbit.
- Not settled: BB cannot follow a change of P2's own Signal number, as its `p2` row, P2's screen, and queued sends stay on the old number. The installer refuses a new number for an existing folder. Codex, Grok, and CodeRabbit.

## PR 38

- [`mod.rs:186`](tests/case_desk/mod.rs): A `payout batch due` act with no `at` runs Pay now, then reads the last unacknowledged batch, so a second Pay now that returns no batch still records and keeps the first batch's id. No case runs Pay now twice. Codex.
- [`sale.md:219`](docs/spec/sale.md): The locked-lot seam states a trailing buy volume, premium, and price that BB never computes with only that lot, because pricing stops at the lot not being open. The seam needs an open later lot to show them, or should drop them. Codex.
- [`lock_lot_menu.rs:143`](tests/lock_lot_menu.rs): No case has two locked lots, so none checks that Archive lists them in the order the lots were recorded. Codex.

## PR 40

- [`referral_at_lock.rs:72`](tests/referral_at_lock.rs): No case locks a lot with a P1C sale and gross profit sats that are not positive, so no P1C sale pins the referral commission sats of 0 there. Codex.
- [`money.rs:49`](domain/src/money.rs): `Sats::share` and `Sats::cut` multiply before they divide, so premium sats near 2^91, from a fiat amount near `u64::MAX` at a base price of about 1 fiat per bitcoin, overflow. CodeRabbit.
- [`referral_at_lock.rs:138`](tests/referral_at_lock.rs): The P1C sales that stand alone are built by appending their lot events, the command ADR-0064 leaves to the lot ledger's seams. The sale command would need spot, base premium, and volume figures the referral seam does not state. Codex.
- [`referral_at_lock.rs:127`](tests/referral_at_lock.rs): `P1cSale` holds fiat and sats as plain integers, not `Fiat` and `Sats`. CodeRabbit.

## PR 39

- [`price_oracle.rs:173`](tests/price_oracle.rs): The fake Kraken gives its ask, bid, and latest trade one value, so no case fails if BB reads the ask or the bid. Codex.
- [`clock.rs:41`](src/adapters/clock.rs): A `TZ` set in Termux overrides the zone Android names, so dates follow `TZ` and not the phone's calendar. Codex.
- [`dollar_desk.rs:353`](tests/dollar_desk.rs): No dollar case prices a buy after more than $1,000 of trailing buy volume, so none pins the −0.5% band. Codex.
- [`clock.md:7`](docs/spec/clock.md): The spec says every time in the specs is India Standard Time, but the dollar-desk purchase case gives UTC times. The code and its test follow the UTC label. Codex and Grok.
- [`price_oracle.rs:455`](tests/price_oracle.rs): A Coinbase quote of 80,000.5 gives the same price whether BB rounds spot before or after the premium. A quote of 80,007.50 would tell them apart. Codex and Grok.

## PR 41

- [`external-sale.md:46`](.agents/skills/verify-bb/features/external-sale.md): The guide says a lot closed at a loss still offers `6. Acquisition fee` and returns its payout batch. A lot closed by send later returns no payout batch, and the screen drops that row once the fee is entered. Codex.

## PR 42

- [`payouts.rs:156`](src/application/menu/payouts.rs): With the plugin on, Acknowledge on a sent payout asks nothing, as menu.md says. A `1` sent twice can land the second on the next screen before it reaches the phone, acknowledge the batch, and make the custody-reserve payout due. This is the delivery gap in 24. Codex.
- [`fixture_daemon.rs:144`](src/dev/fixture_daemon.rs): The fixture's txid counter starts again with each `bitcoin-buddy dev` run, so a dev run on an earlier database can sign a txid that is already recorded. Codex.
- [`fixture_daemon.rs:20`](src/dev/fixture_daemon.rs): The fixture logs only the txid of an add or a broadcast, so no case fails if BB sends a different signed transaction under a recorded txid. Codex.
- [`inventory.rs:138`](src/application/menu/inventory.rs): A Pay now sent from a lot screen drawn before its batch fell due, which the daemon does not sign, replies `Use Pay now to try again.` above a screen with no Pay now. The clock still sends that batch every hour. Codex and CodeRabbit.
- [`fixture_daemon.rs:171`](src/dev/fixture_daemon.rs): `SignAnswer::Holds` stops BB before the fixture signs, so the restart case cannot show that a transaction signed but not recorded is never broadcast. Codex.
- [`command_sequences.rs:543`](tests/command_sequences.rs): The plugin-on runner takes every panic as the fixture's stop, so a BB panic that changes nothing passes the invariants. CodeRabbit.
- [`README.md:35`](.agents/skills/verify-bb/features/README.md): The guide says the dev fixture daemon keeps no log. It keeps one, which the dev terminal does not show. CodeRabbit.

## PR 45

- [`mark_paid.rs:89`](tests/mark_paid.rs): The file opens its desk through `rupee_desk::open` and reads the events through its own `database_file`, so two places name `bitcoin-buddy.db`. A change to one alone makes the assertion read an empty database. Codex.
- [`README.md:26`](tests/README.md): The `tests/rupee_desk/` row says the helper opens the desk's database file. It also sets the desk currency to rupees. Codex.

## PR 46

- [`expire_offer.rs:449`](tests/expire_offer.rs): Wren's `1` is sent after BB's signal-cli connection subscribes. No case covers a message that Signal holds while BB is not connected, because the fake signal-cli keeps no backlog. Codex.
- [`expire_offer.rs:471`](tests/expire_offer.rs): No case shows that BB records the offer expiry before it makes a backup that is due at the same time. Codex.
- [`expire_offer.rs:187`](tests/expire_offer.rs): No case stops BB after it expires the offers of the first of two due lots and before it expires those of the second. Codex.

## PR 47

- [`electrum-plugin.md:47`](docs/spec/electrum-plugin.md): When P2 replaces a payout with a transaction that spends only some of its coins, a later payout can spend the rest. If the replacement then disappears, only one of the two payouts can confirm. Electrum's own fee bump and cancel keep every coin. CodeRabbit.
- [`menu.md:2038`](docs/spec/menu.md): Turn off names a payout by its lot and sats, so it cannot tell two batches of the same sats on one lot apart. Codex and Grok.
- [`electrum-plugin.md:19`](docs/spec/electrum-plugin.md): BB waits up to 5 seconds for each answer, with no limit on the whole, and answers nobody meanwhile. Turn off stops at the first answer that does not come. The broadcast-again command, when BB starts and every hour, goes on to the next payout. One sent payout then takes 10 seconds, 5 for its confirmations and 5 for its broadcast. CodeRabbit.

## PR 48

- [`p1.md:71`](docs/spec/p1.md): The spec says P2 gets an announcement's result once. BB queues it once, and P2 can get it twice when BB stops before it reads signal-cli's answer, as [messaging](docs/spec/messaging.md) says of every send. Codex.
- [`payout.rs:165`](src/application/payout.rs): With the plugin on, a P1 is told that the sats are sent when the daemon signs the batch. When the daemon then rejects the broadcast, the network has no such transaction until an hourly broadcast succeeds. Codex.
- [`sale.md:91`](docs/spec/sale.md): Oversized request says BB reports the sats that the maximum available buys. When that amount is the maximum buy, BB names the maximum buy and no sats, as [menu](docs/spec/menu.md) says. Codex.
- [`check-price.md:7`](.agents/skills/verify-bb/features/check-price.md): `price-spot` says the reply has three lines. It has four. Grok.
- [`purchase.rs:33`](src/application/purchase.rs): Sayings follow the times at which P2 confirmed. When the phone's clock goes back between two confirmations for one P1, both messages end with the first saying. Codex.
- [`bot.rs:89`](src/bot.rs): When P2 deactivates a P1 while signal-cli reads back the file of that P1's announcement copy, the copy still leaves. The bot does not ask BB again before it posts a send whose file is ready. The result counts that copy as neither sent nor failed. Codex.
- [`purchase.rs:91`](src/application/purchase.rs): The receipt of a self-custody P1 says a message comes when the sats are sent. A P1 whom P2 deactivates before then gets none, as [payouts](docs/spec/payouts.md) says. Codex.
- [`messaging.md:140`](docs/spec/messaging.md): The refused announcement file's exact reply leaves out the blank line before `0. Go back`. Codex.
- [`currency.md:194`](docs/spec/currency.md): `1001` on a dollar desk has a blank line before its rows, and the case says the rows are on the lines below. Gemini.
- [`SKILL.md:62`](.agents/skills/verify-bb/SKILL.md): The list of tables leaves out `announcement_copy`. Gemini.
- [`dollar_desk.rs:415`](tests/dollar_desk.rs): The comment on `purchases_row_of_100_confirmed_at` is above another test. Gemini.

## PR 49

- [`expire_sale.rs:680`](tests/expire_sale.rs): The restart case waits until the I've paid is recorded before it stops BB, so no case starts BB with an I've paid that was read and not answered. Codex.
- [`bot.rs:78`](src/bot.rs): No case fails when the `select!` polls the clock before the Signal connection. An I've paid that arrives in the instant the 24 hours end would then lose its sale. Codex.
- [`bot.rs:57`](src/bot.rs): After the first minute, BB makes no backup and releases no send while events keep arriving with no gap, even from a sender it does not answer. CodeRabbit.
- [`clock.md:21`](docs/spec/clock.md): The spec says an I've paid that reached BB in time holds the sale, and does not say that the cutoff is BB's look for a waiting message. CodeRabbit.

## PR 50

- [`review.sh:106`](.agents/skills/review-loop/review.sh): A name in `reviewers` that is not a known reviewer stops the round, but a reviewer already started runs on until it ends. Codex and Gemini.
- [`discuss.md:1`](.agents/skills/review-loop/discuss.md): The prompt counts three reviewers, also while Grok is off. Codex.

## PR 51

- [`electrum_rpc.rs:44`](src/adapters/electrum_rpc.rs): The adapter does not compare the id of an answer with the id it sent. BB sends one request on each connection. Codex.
- [`electrum_rpc.rs:74`](src/adapters/electrum_rpc.rs): The adapter reads until the daemon closes the connection, and ignores `Content-Length`. Electrum 4.8.1 closes it, because BB asks for that. Codex.
- [`electrum_rpc.rs:121`](src/adapters/electrum_rpc.rs): The adapter takes a transaction in hex that has no signature, and one that pays other outputs than BB asked for. Electrum 4.8.1 is not known to answer with either. Codex.
- [`electrum_rpc.rs:132`](src/adapters/electrum_rpc.rs): The adapter counts any result of `addtransaction` as added. The spec names a txid or `false`, and Electrum 4.8.1 gives nothing else. Codex.
- [`payout.rs:265`](src/application/payout.rs): The database reads a sent payout whose signed value is not a transaction, and the broadcast-again command then panics. An earlier build of `bitcoin-buddy dev --deposit-address` wrote such rows. Codex and CodeRabbit.
- [`payout.rs:281`](src/application/payout.rs): BB checks that the wallet holds the earlier transaction, and then adds the payout that spends its change. When P2's replacement of the earlier one reaches the wallet between those two calls, BB adds a payout that cannot confirm, and a later payout can spend its change. P2 then pays those by hand. Electrum has no call that does both, and to take the payout out again BB would need `removelocaltx`, which no ADR allows. Major, and left as it is by choice. Codex.
