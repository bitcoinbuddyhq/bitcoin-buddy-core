# Issues

Open questions to settle later.

A settled item is removed. The others keep their numbers.

## 3. Can P2 correct a reserve address?

Settle this before Code item `custody-reserve-payout`, whose reserve address P2 gives.

A checksum does not catch a valid address that is the wrong one. A mistyped reserve address cannot be replaced, because the lot ledger refuses a second one. P2 cannot correct a send-now recipient either ([external sale](docs/spec/external-sale.md)).

Proposal: P2 can replace the reserve address until the custody-reserve payout is returned or sent.

## 8. Does the bot read the sender's screen inside its write?

Settle this before Code item `on-device-check`.

A bot reads the sender's screen before it opens its write. Two bots on one database once answered one digit on two screens, and one confirm recorded two lots. A second bot on one data directory now exits ([messaging](docs/spec/messaging.md)), so no case seen since needs the read inside the write.

## 13. How does BB restrict access to P2's Signal RPC?

**Review severity** Critical

Settle this before Code item `on-device-check`.

The documented phone setup exposes Signal RPC on unauthenticated loopback TCP. Another app on P2's phone that can reach the port can receive messages from P2's personal account and send as P2. The phone setup needs an RPC channel that other apps cannot access. [Messaging](docs/spec/messaging.md) · [ADR 0072](docs/adr/0072-the-bot-runs-as-p2s-own-signal-account.md) · [Android security guidance](https://developer.android.com/privacy-and-security/security-tips#ip-networking)

## 14. Does signal-cli keep message bodies out of stdout on P2's phone?

**Review severity** Medium

Settle this before Code item `on-device-check`.

By default, signal-cli prints decrypted message bodies to stdout after BB subscribes, including conversations outside BB. The documented launch now uses `--no-receive-stdout`. Verify on P2's phone that messages still reach BB and the daemon keeps their bodies out of stdout. [Messaging](docs/spec/messaging.md) · [signal-cli daemon options](https://github.com/AsamK/signal-cli/blob/v0.14.9/man/signal-cli.1.adoc#daemon)

## 15. Which Java runtime and native library does P2's phone need?

**Review severity** High

Settle this before Code item `on-device-check`.

signal-cli 0.14.9 requires Java 25 or later and a compatible native `libsignal-client` library. Its JVM distribution bundles the Linux library for x86_64. If P2's Debian proot runs on aarch64, provide a compatible Linux aarch64 library. Verify the daemon starts and BB can subscribe with the installed runtime and library on P2's phone. [Messaging](docs/spec/messaging.md) · [signal-cli requirements](https://github.com/AsamK/signal-cli/blob/v0.14.9/README.md#installation) · [Native library guide](https://github.com/AsamK/signal-cli/wiki/Provide-native-lib-for-libsignal)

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

P2 can repeat a tap too. P2 taps `1` to open the first sale in Open sales, and taps it again before that sale's screen reaches the phone. The second `1` is Confirm fiat there, which has no confirm, so it confirms fiat for a sale P2 only meant to open and tells that P1 it arrived. BB has no command that undoes it. A repeated `2` cancels nothing, because Cancel shows a confirm ([menu](docs/spec/menu.md)). A `1` meant for Confirm fiat can still land on that confirm, if P2 sends it before the confirm reaches the phone.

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

Settle this before Code item `expire-offer`, which ends each offer that was not accepted.

BB holds an offer only as that P1's screen ([menu](docs/spec/menu.md)). Anything that shows that P1 another screen drops the offer, with hours of its 24 left: `0` on the offer, `trade` or `buy`, and an offer on a second offered lot. That P1 can no longer accept it, and no message says so. The offer's own message is still in their chat, and a `1` they send after reading it answers the screen they are on now.

Every P1 who holds an offer on one offered lot gets one on the next, so once P2 records a second offered lot, no P1 can accept on the first. When signal-cli rejects the second offer for a reason other than a network failure, that P1 has neither.

Proposal: BB keeps each offer until it expires, and a wake word shows the latest one, as it shows an open sale's pay screen. `0` there shows the P1 main menu.

# Review notes

Minor findings that a review left on a pull request. [`review-loop`](.agents/skills/review-loop/SKILL.md) adds them under `## PR <number>`, one line each: the file and line, the defect, and the reviewer. A note is removed when it is fixed or no longer true.

## PR 16

- [`SKILL.md:11`](.agents/skills/review-loop/SKILL.md): The loop runs `review.sh` from the pull request's own checkout, with the user's GitHub login, so on someone else's branch it runs their script. Fix this before the loop runs on an outside contributor's pull request. CodeRabbit, which rated it major.
- [`review.sh:66`](.agents/skills/review-loop/review.sh): Cursor and Antigravity run a checkout's hooks outside any sandbox, so their read-only reviews still run them. Antigravity also starts the checkout's MCP servers. Codex and Gemini.
- [`review.sh:108`](.agents/skills/review-loop/review.sh): In a single-branch clone, the fetch leaves `origin/main` absent, and `models` stops with git's error. Codex.
- [`review.sh:143`](.agents/skills/review-loop/review.sh): When every review of a round failed, `discuss` finds no ids and prints `aligned`. `models` prints `DROPPED` for each first. Grok and CodeRabbit.
- [`review.sh:171`](.agents/skills/review-loop/review.sh): CodeRabbit posts its result as a commit status when it cannot create a check run. `coderabbit` reads only check runs, so it waits and exits 5. Codex.
- [`review.sh:203`](.agents/skills/review-loop/review.sh): After a push during its wait, `coderabbit` exits 4 and does not ask for the new commit. A second run asks. Codex.
- [`review.sh:197`](.agents/skills/review-loop/review.sh): `coderabbit` saves a request before it posts it, so a stop between the two leaves the request unsent, and the next run waits and exits 5. Codex and CodeRabbit.
- [`findings.jq:11`](.agents/skills/review-loop/findings.jq): CodeRabbit's markdown severity badge, such as `_🟠 Major_`, prints as `unknown`. Codex.
- [`findings.jq:6`](.agents/skills/review-loop/findings.jq): A type parameter in a finding's text is removed as if it were HTML, so `Option<String>` prints as `Option`. Codex.
- [`discuss.md:15`](.agents/skills/review-loop/discuss.md): It does not say that `asked` also covers a fix larger than the pull request, as `SKILL.md` does. Codex.
- [`review.md:7`](.agents/skills/review-loop/review.md): It tells reviewers not to report a settled finding again, so they can leave out a `fixed` one that a later commit brings back. CodeRabbit.
- [`SKILL.md:45`](.agents/skills/review-loop/SKILL.md): "Repeat this step" can be read as item 3 alone, and not as the whole CodeRabbit step. CodeRabbit.

## PR 17

- [`pricing.rs:176`](domain/src/pricing.rs): No test fails when BB chooses between "there is no maximum available" and "sats are not available for sale now" by the default minimum buy's price in place of the named amount's price. Codex.
- [`buy.rs:373`](src/application/menu/buy.rs): No test fails when an accepted address that no longer opens a sale shows the address prompt again in place of the reason. Codex.
- [`pricing.rs:168`](domain/src/pricing.rs): Naming an amount below the default minimum buy computes the maximum available on every open lot, where one check that the minimum fits would decide the reply. Codex.

## PR 19

- [`signal_cli.rs:331`](src/adapters/signal_cli.rs): The bot asks for one file at a time, and stops at the first that gets no answer within 5 seconds. It never asks for the later files of that message. Write every request first, then wait for the answers under the one deadline. Codex and Grok.
- [`fake_signal_cli.rs:729`](tests/fake_signal_cli.rs): No test fails when each file gets its own 5 seconds, because the bot stops at the first that times out. Codex.
- [`signal_cli.rs:327`](src/adapters/signal_cli.rs): An answer that becomes readable between the 5-second deadline and the bot's one look at it still counts. Codex. Grok does not agree that this is a defect.
- [`signal_cli.rs:326`](src/adapters/signal_cli.rs): Writing a `getAttachment` request is outside the 5 seconds, so the bot waits longer while signal-cli reads nothing. CodeRabbit.
- [`bot.rs:46`](src/bot.rs): The loop sends what is due before it handles what it read while it checked P2's files. Code item `expire-sale` must handle an I've paid read then before it sends sale expiry, or a sale ends on an I've paid that arrived in time. Claude.

## PR 20

- [`p1.rs:62`](src/adapters/sqlite/p1.rs): No test fails when BB stores a percent as another number in its range and undoes it on read, so nothing pins that BB stores `5%` as `500`. Codex.

## PR 21

- [`outbound.rs:131`](src/adapters/sqlite/outbound.rs): A cancel or a fiat confirmation finds that P1's unsent pay screens by recipient and text, so it also drops an unsent announcement whose text is exactly that pay screen. A column on `outbound` that names the screen a send shows would tell them apart. Codex.
- [`messaging.md:13`](docs/spec/messaging.md): "A P1 never gets payment instructions for a sale P2 cannot confirm" says too much. Signal can still deliver a pay screen it accepted before the cancel. Codex.
- [`buy.rs:148`](src/application/menu/buy.rs): A `1` or `2` that a P1 sent on a cancelled sale's pay screen can arrive after the pay screen of that P1's next sale. It then marks I've paid on the next sale, or cancels it. BB reads a digit on the screen its sender has now, and `Message` carries no time. The delivery receipt that 24 proposes does not stop it. CodeRabbit.

## PR 24

- [`purchases.rs:140`](tests/purchases.rs): No test fails when a row in Purchases ends in the date its sale opened, because the helper opens each sale and confirms its fiat at one time. Codex.
- [`purchases.rs:332`](tests/purchases.rs): No test fails when a restart takes a P1 from the second page of Purchases back to the first. Codex.
- [`inventory.md:28`](.agents/skills/verify-bb/features/inventory.md): The Acquisition fee step expects `Lot 1: closing`, but the Lot sales step before it now confirms Asha's sale, so the lot is settlement pending. Open another sale first, or run this step before P2 confirms. Codex.

## PR 27

- [`mod.rs:645`](src/application/mod.rs): If code calls `Bb::set_default_minimum_buy` while Record a lot waits at its confirm, a cap can fall below the new minimum, and Confirm panics. P2 cannot do this in the menus, because opening Desk leaves Record a lot. Return P2 to the fiat accounts instead. Codex and CodeRabbit.
- [`external_sale.rs:268`](src/application/menu/inventory/external_sale.rs): Bank details that P2 typed as numbered lines, such as `2. IFSC: ...`, look like rows of the fiat account menu. `2` opens BB's row 2, and the confirm names that account. Other screens also show typed text as typed. Codex, which rated it major.
- [`SKILL.md:123`](.agents/skills/verify-shown-screen/SKILL.md): It says the seam tests cover a P1 that `send_offers` skips for the caps. No test gives that P1 an earlier offer and checks that it still opens a sale. Codex.
- [`record-lot.md:45`](.agents/skills/verify-bb/features/record-lot.md): "4/7 takes any text as a fiat account" is true only of the fiat-account prompt, and 4/7 is also the how-paid, add-another, and cap screens. Codex.

## PR 28

- [`lot.toml:429`](docs/spec/cases/lot.toml): No case appends a send-now external sale below 546 sats, so no test fails when the lot ledger stops refusing one. The record command refuses it first. Codex.
- [`external_sale.rs:906`](tests/external_sale.rs): The send-now sale of 1 sat is now below 546 sats too, so it no longer reaches the check of a price above the most fiat BB holds. Send later still reaches it. Codex.

## PR 29

- [`slot_lot.rs:623`](tests/slot_lot.rs): The acceptance that the lot ledger refuses on a taken payment slot also has another payment slot's fiat, so the test passes when only the fiat is checked. The sequence tests pin that a taken payment slot takes no more. Codex.
- [`slot_lot.rs:329`](tests/slot_lot.rs): No test names an amount with two slot lots open, so none fails when BB lists the newer lot's free payment slots first, or lists a fiat that both lots have twice. Codex.
- [`slot_lot.rs:387`](tests/slot_lot.rs): The offered payment slots share one volume tier, so no test fails when BB prices each row with the first row's premium. Codex.

## PR 30

- [`review.sh:158`](.agents/skills/review-loop/review.sh): `discuss` takes any answer that starts with `AGREE` as agreement, so `AGREE that this is a defect. The verdict should be fix.` counts as agreed. Codex.
- [`SKILL.md:8`](.agents/skills/review-loop/SKILL.md): The skill does not tell the operator to keep the loop off an outside contributor's pull request, where Antigravity starts the checkout's MCP servers. Codex and Grok.

## PR 31

- [`payouts.md:73`](docs/spec/payouts.md): The spec sends retry-due-payouts every hour, and the bot has no hourly wake. With the plugin off nothing differs, because the bot wakes at the next due time. Code item `electrum-send` needs the hourly wake, for a payout the daemon did not sign. Codex.
- [`payout_batch.rs:95`](tests/payout_batch.rs): No test fails when a purchase falls due by the time its sale opened, because the helper opens the sale and confirms its fiat at one time. Codex, Grok, and Gemini.
- [`payout_batch.rs:317`](tests/payout_batch.rs): No test has two lots whose batches fall due at different times, because both are recorded at 15:00. Codex.
- [`inventory.md:30`](.agents/skills/verify-bb/features/inventory.md): The Pay now step never opens the lot's screen. Send `menu`, `3`, `2` before its first `7`, and again after P2 confirms Asha's fiat. Codex, Grok, and CodeRabbit.
- [`desk.md:28`](.agents/skills/verify-bb/features/desk.md): Pay now leaves P2 on the lot's screen, so the Payout batches step needs `menu` before its `2`. Grok.
- [`desk.md:39`](.agents/skills/verify-bb/features/desk.md): "Only Pay now makes a payout batch in dev" is wrong for a dev data folder kept over 168 hours. Codex.
- [`lot.rs:569`](domain/src/lot.rs): Replaying a lot checks each sale allocation against every payout batch before it, so the work grows about with the cube of the batches. A lot with 100 batches takes 0.86 ms on a Mac. A set of the batched allocations, built once for each check, would stop that. Codex and CodeRabbit.

## PR 32

- [`payout.rs:51`](src/application/payout.rs): The acknowledgement command panics on an on-chain fee wider than 64 bits, where the lot event is encoded. P2 cannot type one, and the acquisition fee has the same limit. Codex.
- [`payouts.rs:190`](src/application/menu/payouts.rs): If a payout batch is acknowledged outside P2's chat while P2 is at its fee prompt, an invalid fee shows `That was not accepted.` above the list. Nothing in the bot does that today. Gemini.
- [`menu.md:247`](docs/spec/menu.md): The Payouts `1` text says that the other confirms are on `1`, but the menu tree puts the custody-reserve payout's Confirm on `2`. The tree is right. Code item `custody-reserve-payout` builds that screen. Codex.
- [`desk.md:30`](.agents/skills/verify-bb/features/desk.md): The Payout batches step ends on Payouts, so the Acknowledge step needs `1`, then `1`, to open the batch first. CodeRabbit.
