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

Settle this before Code item `reserve-fiat`.

The lot ledger accepts a sale of 0 fiat. It reserves no fiat, so the lot can lock while that sale is open, and its fiat confirmation then returns the lot to settlement pending. [Lot](docs/spec/lot.md) says a locked lot stays locked. No sale a P1 opens and no offer has 0 fiat, because their Code items check the default minimum buy before the append.

Not settled:

- Whether the lot ledger refuses it, as it refuses 0 sats.

## 8. Refuse a second bot in the same data directory

Settle this before Code item `on-device-check`.

Nothing stops `bitcoin-buddy` from starting twice with one database file. In signal-cli 0.14.5's source, each received message goes to every subscriber. Against the fake signal-cli, each bot got every message and answered it, so a P1 read every reply twice, on 233 of 233 answered inputs. No screen was wrong. A bot reads the sender's screen before it opens its write, so a second bot that reads after the first one's write would answer the same digit on the screen the first one moved to. That run did not show it. A reviewer's run did: `0` from More returned to the P1 main menu in one bot and to chat in the other, and the P1 read both replies.

In PR 101's review, both bots read P2's Confirm screen before either recorded the lot. One confirmation recorded two open lots, so Inventory showed 2,133,332 sats for sale when P2 had entered 1,066,666.

Proposal: BB takes an exclusive file lock in the data directory before it subscribes to Signal and holds it for the life of the process. A second start for the same directory exits with `BB is already running for this data directory.` The OS releases the lock when the first process exits or crashes.

Whether the bot also reads the screen inside its write remains open.

## 10. Does Record a lot refuse a base price of 1?

Settle this before Code item `below-base-price`.

The base-price prompt accepts `1`. The confirm shows `Base price: Rs. 1 per bitcoin`, and confirm stores it. A sale is refused only when its price is below that base price, so a base price of 1 refuses almost none. Edit the base price does not work yet.

Not settled:

- Whether the base-price prompt repeats on `1`.

## 12. Does BB check that signal-cli holds the screenshot?

Settle this before Code item `send-offers`, whose offers carry the screenshot.

signal-cli logs a failed attachment download and carries on, and the message still gives that file an id (signal-cli 0.14.5, `AttachmentHelper.downloadAttachment`, `MessageEnvelope.Attachment.from`). BB keeps that id ([ADR-0077](docs/adr/0077-an-offered-lot-keeps-signal-clis-id-for-its-screenshot.md)), so P2 can confirm an offered lot whose screenshot signal-cli never saved. Each offer's send would then fail.

Proposal: the bot asks signal-cli for each file with `getAttachment` when the message arrives, and gives BB only the files it holds. A screenshot whose download failed then repeats the prompt.
