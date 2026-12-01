# Issues

Open questions to settle later.

A settled item is removed. The others keep their numbers.

## 2. What does an acquisition fee of 0 do?

Settle this before Code item `acquisition-fee`.

The lot ledger records it. When nothing else is owed, the lot then owes no custody-reserve payout, because that payout would move 0 sats. [Payouts](docs/spec/payouts.md) says an entered acquisition fee makes one owed, and does not say what 0 does.

## 3. Which addresses does BB accept, and can P2 correct one?

Settle this before Code item `reserve-fiat`, whose Buy is the first prompt for an address.

The lot ledger refuses an address that is not given, and accepts any other text. A mistyped reserve address cannot be replaced, because the lot ledger refuses a second one. A mistyped send-now recipient stays in its payout batch.

Proposal:

- The lot ledger takes an address type that only a valid mainnet address makes, checksum included, so no screen can skip the check. The domain crate has no dependencies, so how to check it is an ADR.
- A checksum does not catch a valid address that is the wrong one, so P2 can replace the reserve address until the custody-reserve payout is returned or sent.

Not settled:

- Whether P2 can correct a send-now recipient. With the plugin on, the daemon may not sign a batch that holds a bad one, and that batch can also hold P1s' purchases.

## 4. Where does BB keep a self-custody purchase's destination?

Settle this before Code item `reserve-fiat`.

[Menu](docs/spec/menu.md) says the accepted address is the purchase's destination, and that the open-a-sale and accept-an-offer commands carry no destination. No spec says where BB keeps it, and [payouts](docs/spec/payouts.md) pays to it after a restart.

Proposal: both commands carry it, and the sale opened keeps it with self-custody, in the same write. A custody-mode sale has none.

## 5. Does the lot ledger refuse a sale of 0 fiat?

**Review severity** Medium

Settle this before Code item `reserve-fiat`.

The lot ledger accepts a sale of 0 fiat. It reserves no fiat, so the lot can lock while that sale is open, and its fiat confirmation then returns the lot to settlement pending. [Lot](docs/spec/lot.md) says a locked lot stays locked. No sale a P1 opens and no offer has 0 fiat, because their Code items check the default minimum buy before the append.

Not settled:

- Whether the lot ledger refuses it, as it refuses 0 sats.

## 8. Does the bot read the sender's screen inside its write?

Settle this before Code item `on-device-check`.

A bot reads the sender's screen before it opens its write. Two bots on one database once answered one digit on two screens, and one confirm recorded two lots. A second bot on one data directory now exits ([messaging](docs/spec/messaging.md)), so no case seen since needs the read inside the write.

## 10. Does Record a lot refuse a base price of 1?

Settle this before Code item `below-base-price`.

The base-price prompt accepts `1`. The confirm shows `Base price: Rs. 1 per bitcoin`, and confirm stores it. A sale is refused only when its price is below that base price, so a base price of 1 refuses almost none. Edit the base price does not work yet.

Not settled:

- Whether the base-price prompt repeats on `1`.

## 12. Does BB check that signal-cli holds the screenshot?

**Review severity** Medium

Settle this before Code item `send-offers`, whose offers carry the screenshot.

signal-cli logs a failed attachment download and carries on, and the message still gives that file an id (signal-cli 0.14.5, `AttachmentHelper.downloadAttachment`, `MessageEnvelope.Attachment.from`). BB keeps that id ([ADR-0077](docs/adr/0077-an-offered-lot-keeps-signal-clis-id-for-its-screenshot.md)), so P2 can confirm an offered lot whose screenshot signal-cli never saved. Each offer's send would then fail.

Proposal: the bot asks signal-cli for each file with `getAttachment` when the message arrives, and gives BB only the files it holds. A screenshot whose download failed then repeats the prompt.

## 13. How does BB restrict access to P2's Signal RPC?

**Review severity** Critical

Settle this before Code item `on-device-check`.

The documented phone setup exposes Signal RPC on unauthenticated loopback TCP. Another app on P2's phone that can reach the port can receive messages from P2's personal account and send as P2. The phone setup needs an RPC channel that other apps cannot access. [Messaging](docs/spec/messaging.md) · [ADR 0072](docs/adr/0072-the-bot-runs-as-p2s-own-signal-account.md) · [Android security guidance](https://developer.android.com/privacy-and-security/security-tips#ip-networking)

## 14. Does signal-cli keep message bodies out of stdout on P2's phone?

**Review severity** Medium

Settle this before Code item `on-device-check`.

By default, signal-cli prints decrypted message bodies to stdout after BB subscribes, including conversations outside BB. The documented launch now uses `--no-receive-stdout`. Verify on P2's phone that messages still reach BB and the daemon keeps their bodies out of stdout. [Messaging](docs/spec/messaging.md) · [signal-cli daemon options](https://github.com/AsamK/signal-cli/blob/v0.14.5/man/signal-cli.1.adoc#daemon)

## 15. Which Java runtime and native library does P2's phone need?

**Review severity** High

Settle this before Code item `on-device-check`.

signal-cli 0.14.5 requires Java 25 or later and a compatible native `libsignal-client` library. Its JVM distribution bundles the Linux library for x86_64. If P2's Debian proot runs on aarch64, provide a compatible Linux aarch64 library. Verify the daemon starts and BB can subscribe with the installed runtime and library on P2's phone. [Messaging](docs/spec/messaging.md) · [signal-cli requirements](https://github.com/AsamK/signal-cli/blob/v0.14.5/README.md#installation) · [Native library guide](https://github.com/AsamK/signal-cli/wiki/Provide-native-lib-for-libsignal)

## 16. Does BB write a message from a sender it does not answer?

**Review severity** High

Settle this before Code item `no-reply`, the first item that tells a P1 from a sender who is neither P2 nor a P1.

The bot writes each message it gives BB to the SQLite file, and BB removes it in the write that answers it ([messaging](docs/spec/messaging.md)). That removal overwrites the message in `bitcoin-buddy.db`, but `bitcoin-buddy.db-wal` keeps its text until SQLite reuses that space or BB closes the database. Android usually stops BB without closing it. On P2's personal account, a copy of BB's folder can then hold conversations outside BB. [ADR 0072](docs/adr/0072-the-bot-runs-as-p2s-own-signal-account.md) says BB drops what it does not answer.

Proposal: from `no-reply`, BB writes no message from a sender who is neither P2 nor a recorded P1 who is not deactivated, so that text reaches no file.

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
