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

## 12. Does BB check that signal-cli holds the screenshot?

**Review severity** Medium

Settle this before Code item `send-offers`, whose offers carry the screenshot.

signal-cli logs a failed attachment download and carries on, and the message still gives that file an id (signal-cli 0.14.9, `AttachmentHelper.downloadAttachment`, `MessageEnvelope.Attachment.from`). BB keeps that id ([ADR-0077](docs/adr/0077-an-offered-lot-keeps-signal-clis-id-for-its-screenshot.md)), so P2 can confirm an offered lot whose screenshot signal-cli never saved. Each offer's send would then fail. An announcement's file has the same gap: BB drops each of its sends when signal-cli rejects reading the file ([messaging](docs/spec/messaging.md)).

Proposal: the bot asks signal-cli for each file with `getAttachment` when the message arrives, and gives BB only the files it holds. A screenshot whose download failed then repeats the prompt.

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

## 17. Can a P1 who cannot pay one fiat account get another?

Settle this before Code item `split-lot`.

A split lot puts a sale on the fiat account with the least recovered fiat and reserved fiat, and a tie goes to the account P2 entered first ([fiat account](docs/spec/fiat-account.md)). A cancellation releases the sale, the accounts tie again, and that P1's next sale gets the same account. A P1 whose bank cannot pay that account, or an account that stops taking payment, keeps getting it, and the other account stays idle.

Not settled:

- Whether the pick skips the account of that P1's sale cancelled before I've paid.
- Whether P2 can mark one fiat account of a lot as not taking payment.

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

## 20. Should `p1` store its percents as integers the database checks?

Settle this before Code item `price-sale`, the first that reads the base premium to price a sale.

`p1.base_premium` and `p1.referral_share` are TEXT holding `Percent`'s text, such as `3%` and `50%`. Only `BasePremium` and `ReferralShare` keep them in range, so a statement run on the database file can store `6%` or `abc`. The database file already refuses a duplicate nickname ([p1](docs/spec/p1.md)).

Proposal:

- Store each as INTEGER hundredths of a percent, as `Percent` holds it, so 2.5% is `250`. [ADR-0062](docs/adr/0062-give-sats-fiat-rates-and-percents-their-own-types.md) rules out a float.
- CHECK base premium `100` through `500` (1% through 5%) and referral share `0` through `10000` (0% through 100%). A NULL referral share still passes.
- SQLite cannot change a column's type or add a CHECK in place, so BB rebuilds `p1` and keeps each id, which lot events name a P1 by ([ADR-0074](docs/adr/0074-name-a-p1-in-a-lot-event-by-fss-own-id.md)). A file that `add-p1` or `add-p1c` wrote keeps every P1.
- The database refusals become seam cases in p1.md, next to the nickname case.

## 21. Does Record a lot ask again for a price far from spot?

Settle this before Code item `send-offers`, whose offers are priced from the base price.

The acquisition-price and base-price prompts accept any price from Rs. 1,00,000 to Rs. 10,00,00,000 per bitcoin. That range stops `1`, but not one dropped or extra zero, such as `8,00,000` for `80,00,000`. Edit the base price does not work yet.

Not settled:

- Whether each prompt asks again when its price is more than 50% away from spot.

What the prompts do when the oracle has no spot is a separate issue.

## 22. Is there a floor on the sats of a send-now external sale?

**Review severity** High

Settle this before Code item `payout-batch`, whose batch pays each send-now external sale as its own output.

Bitcoin Core does not relay a transaction with an output below its dust limit. At its default dust relay fee, that limit is 294 sats to a `bc1q` address, 330 to a `bc1p` address, and 546 to a `1…` address (`GetDustThreshold`). An external sale takes any sats above 0 ([external sale](docs/spec/external-sale.md)), so a send-now sale of 100 sats would hold every payment in its lot's payout batch. A send-later sale is paid with the custody-reserve payout, so it is never its own output.

Proposal: External sale refuses send now below 546 sats, the highest of those limits. Send later still records.

## 24. Does BB read a P1's next digit only after the P1 has the screen?

**Review severity** Medium

Settle this before Code item `on-device-check`, the first item that runs BB on a real phone, where how late a screen arrives can be measured.

BB skips a sender's messages until signal-cli answers the send that shows that sender's screen, so that a repeated `1` never counts as I've paid ([menu](docs/spec/menu.md)). signal-cli answers once Signal's server accepts the send, and the P1's phone can get it later. A custody P1 who taps `1` again on Buy's Confirm or on an offer before the pay screen arrives then marks I've paid. P2 gets a false alert, the sale no longer expires, and the P1 cannot cancel it. No bitcoin moves, because P2 confirms fiat only after it arrives.

An offer opens its screen without that P1 asking, so one tap is enough there. A P1 types `1` for Buy on the P1 main menu, and an offer to that P1 goes out before the `1` reaches BB. Once signal-cli answers the offer's send, BB reads that `1` on the offer. In custody mode it accepts an offer that P1 has not seen, which opens a sale and reserves its fiat. In self-custody it shows the address prompt, and nothing is reserved.

P2 can repeat a tap too. P2 taps `2` to open the second sale in Open sales, and taps it again before that sale's screen reaches the phone. The second `2` is Cancel there. It cancels a sale P2 only meant to open, and tells that P1 not to pay it.

Proposal: BB reads that sender's messages once Signal's delivery receipt for that send arrives, in place of signal-cli's answer. That changes a rule that landed with `outbound-queue`, so it needs an ADR.

Not settled:

- Whether a delivery receipt reaches the bot on P2's phone. signal-cli 0.14.9's `JsonReceiptMessage` has `isDelivery` and the `timestamps` of the sends it answers, so its JSON-RPC can carry one. No run has shown one.
- Whether moving I've paid off `1` is enough instead. The row left on `1` takes the repeated tap, and Cancel there would cancel the sale the P1 just opened. It does not help with an offer.
- Whether a digit the P1 typed before the offer arrived always reaches signal-cli before the offer's delivery receipt. If not, the proposal does not settle the offer.
- Whether P2's Cancel gets a confirm step, which would stop that repeated tap without waiting for a receipt.

## 25. Does Add take P2's own number as a P1?

Settle this before Code item `on-device-check`, the first item that runs BB on P2's own account.

Friends → Add accepts P2's own number, because a Signal number that is not already a P1 needs only the shape in [messaging](docs/spec/messaging.md) ([menu](docs/spec/menu.md)). BB reads every message from that number as P2's, so that P1 never finishes onboarding or opens a sale, and its welcome and each announcement go to P2's Note to Self. Backups → Backup holder already refuses P2's own number ([backup](docs/spec/backup.md)).

Proposal: Add's Signal-number prompt refuses P2's own number and repeats, as Backup holder does. The rule that deactivating that P1 removes nothing queued to P2 ([p1](docs/spec/p1.md)) then goes too.

## 27. What does a P1 get when their fiat is confirmed?

Settle this before Code item `confirm-fiat`.

Confirm fiat sends the confirm-fiat command ([menu](docs/spec/menu.md), [lot](docs/spec/lot.md)). No spec says what that P1 receives, or which screen they have after. A sale expiry sends that P1 a message that shows the P1 main menu, and a cancellation leaves them no screen ([menu](docs/spec/menu.md)). After a restart, the pay screen of a sale that ended another way is no screen.

Not settled: whether Confirm fiat sends that P1 a message, and which screen it shows.

## 28. Can a P1 go back to an offer they left?

Settle this before Code item `expire-offer`, which ends each offer that was not accepted.

BB holds an offer only as that P1's screen ([menu](docs/spec/menu.md)). Anything that shows that P1 another screen drops the offer, with hours of its 24 left: `0` on the offer, `trade` or `buy`, and an offer on a second offered lot. That P1 can no longer accept it, and no message says so. The offer's own message is still in their chat, and a `1` they send after reading it answers the screen they are on now.

Every P1 who holds an offer on one offered lot gets one on the next, so once P2 records a second offered lot, no P1 can accept on the first. When signal-cli rejects the second offer for a reason other than a network failure, that P1 has neither.

Proposal: BB keeps each offer until it expires, and a wake word shows the latest one, as it shows an open sale's pay screen. `0` there shows the P1 main menu.

# Review notes

Minor findings that a review left on a pull request. [`review-loop`](.agents/skills/review-loop/SKILL.md) adds them under `## PR <number>`, one line each: the file and line, the defect, and the reviewer. A note is removed when it is fixed or no longer true.

## PR 16

- [`SKILL.md:11`](.agents/skills/review-loop/SKILL.md): The loop runs `review.sh` from the pull request's own checkout, with the user's GitHub login, so on someone else's branch it runs their script. Fix this before the loop runs on an outside contributor's pull request. CodeRabbit, which rated it major.
- [`review.sh:66`](.agents/skills/review-loop/review.sh): Cursor runs a checkout's hooks outside its sandbox, so its read-only review still runs them. Codex.
- [`review.sh:106`](.agents/skills/review-loop/review.sh): In a single-branch clone, the fetch leaves `origin/main` absent, and `models` stops with git's error. Codex.
- [`review.sh:162`](.agents/skills/review-loop/review.sh): When one reviewer is down and the other agrees, `discuss` exits 1 and does not print `aligned`. Codex, Grok, and CodeRabbit.
- [`review.sh:141`](.agents/skills/review-loop/review.sh): When both reviews of a round failed, `discuss` finds no ids and prints `aligned`. `models` prints `DROPPED` for both first. Grok and CodeRabbit.
- [`review.sh:169`](.agents/skills/review-loop/review.sh): CodeRabbit posts its result as a commit status when it cannot create a check run. `coderabbit` reads only check runs, so it waits and exits 5. Codex.
- [`review.sh:201`](.agents/skills/review-loop/review.sh): After a push during its wait, `coderabbit` exits 4 and does not ask for the new commit. A second run asks. Codex.
- [`review.sh:195`](.agents/skills/review-loop/review.sh): `coderabbit` saves a request before it posts it, so a stop between the two leaves the request unsent, and the next run waits and exits 5. Codex and CodeRabbit.
- [`findings.jq:11`](.agents/skills/review-loop/findings.jq): CodeRabbit's markdown severity badge, such as `_🟠 Major_`, prints as `unknown`. Codex.
- [`findings.jq:6`](.agents/skills/review-loop/findings.jq): A type parameter in a finding's text is removed as if it were HTML, so `Option<String>` prints as `Option`. Codex.
- [`discuss.md:15`](.agents/skills/review-loop/discuss.md): It does not say that `asked` also covers a fix larger than the pull request, as `SKILL.md` does. Codex.
- [`review.md:7`](.agents/skills/review-loop/review.md): It tells reviewers not to report a settled finding again, so they can leave out a `fixed` one that a later commit brings back. CodeRabbit.
- [`SKILL.md:45`](.agents/skills/review-loop/SKILL.md): "Repeat this step" can be read as item 3 alone, and not as the whole CodeRabbit step. CodeRabbit.

## PR 17

- [`pricing.rs:176`](domain/src/pricing.rs): No test fails when BB chooses between "there is no maximum available" and "sats are not available for sale now" by the default minimum buy's price in place of the named amount's price. Codex.
- [`buy.rs:373`](src/application/menu/buy.rs): No test fails when an accepted address that no longer opens a sale shows the address prompt again in place of the reason. Codex.
- [`pricing.rs:168`](domain/src/pricing.rs): Naming an amount below the default minimum buy computes the maximum available on every open lot, where one check that the minimum fits would decide the reply. Codex.

## PR 21

- [`outbound.rs:131`](src/adapters/sqlite/outbound.rs): A cancel finds that P1's unsent pay screens by recipient and text, so it also drops an unsent announcement whose text is exactly that pay screen. A column on `outbound` that names the screen a send shows would tell them apart. Codex.
- [`messaging.md:13`](docs/spec/messaging.md): "A P1 never gets payment instructions for a sale P2 cannot confirm" says too much. Signal can still deliver a pay screen it accepted before the cancel. Codex.
