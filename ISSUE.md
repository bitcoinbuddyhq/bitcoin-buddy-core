# Issues

Open questions to settle later.

## 1. Which Signal numbers does Add reject?

Settle this before Code item `add-p1`.

`+91000000` is accepted as a Signal number. It has the shape that [messaging](docs/spec/messaging.md) states, `+`, then 1 to 15 digits, the first not `0`. It is too short for India. [P1](docs/spec/p1.md) does not say which Signal numbers Add rejects.

Proposal:

- `SignalNumber` keeps checking the shape only. The signal-cli adapter drops a message whose sender does not parse, so a country rule there could drop a P1's messages.
- The Add prompt checks the length. A number that starts with `+91` has exactly 10 more digits. Any other number gets the shape check only. A rejected value repeats the prompt, as [menu](docs/spec/menu.md) states.
- The check is length only. Every seeded number has a `0` after `+91`, so a check for real Indian mobile numbers would reject them all.

Not settled:

- Whether a P1's number can be outside India.
- Whether Add's confirm shows the whole number. No format check catches a wrong digit in a number of the right length.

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

## 6. Which rejected sends does BB send again?

Settle this before Code item `add-p1`, whose outbound queue drops a send on any rejection.

BB drops a reply that signal-cli rejects, and that sender's screen has already moved ([menu](docs/spec/menu.md)). In signal-cli 0.14.5's source, a send that failed on the network gets the JSON-RPC error `-1`, `Failed to send message`, as a send to a number that is not on Signal does. A rate limit gets `-5`. So a P1 whose reply was lost to a network failure is on a screen that P1 has not seen, and that P1's next digit is a row on it. A restart keeps that screen and does not send the reply again. From Code item `record-lot`, the lost reply can be the one to Record a lot's confirm. The lot is recorded and P2 is on Inventory, where a repeated `1` starts Record a lot again, and a second confirm records a second lot that P2 cannot remove. [Messaging](docs/spec/messaging.md) says a send leaves the outbound queue on a rejection, so a welcome or an offer is lost the same way.

Proposal: BB drops a send only when the number is not on Signal. It keeps a send that failed on the network or on a rate limit.

Not settled:

- How BB tells a network failure from a number that is not on Signal. Both get `-1`. The error's `data` may name each recipient's failure, and its shape is not checked.
- When BB sends a kept reply again. Today only a start does.
- What that sender's next message does while the reply is kept. Read on the new screen, its reply takes the kept reply's place.
- How a case runs it. The fake signal-cli cannot fail a send on the network.

## 7. What happens to a message BB has read and not yet answered when BB stops?

Settle this before Code item `add-p1`, whose fake signal-cli holds a send until its recipient subscribes.

A message that reaches P2 while the bot waits for the answer to a send is kept in memory until that send is answered ([messaging](docs/spec/messaging.md)). In signal-cli 0.14.5's source, signal-cli acknowledges a message to Signal once it has stored it, before it gives it to the bot. So when BB stops while a send waits, each message it had read and not answered is lost. Its sender gets no reply, and that sender's screen stays as it was. At a start, the bot subscribes before it sends the unanswered reply again ([menu](docs/spec/menu.md#restart)), so that send is one where this happens.

Proposal: at a start, the bot sends the unanswered reply again before it subscribes, so a message that arrives during that send waits at Signal.

Not settled:

- The same loss while any other send waits. Whether BB keeps a message it has read until it has answered it.
- How a case runs the proposal. Until Code item `add-p1`, the fake signal-cli drops a send to a number with no subscribed connection.

## 8. Refuse a second bot in the same data directory

Settle this before Code item `on-device-check`.

Nothing stops `bitcoin-buddy` from starting twice with one database file. In signal-cli 0.14.5's source, each received message goes to every subscriber. Against the fake signal-cli, each bot got every message and answered it, so a P1 read every reply twice, on 233 of 233 answered inputs. No screen was wrong. A bot reads the sender's screen before it opens its write, so a second bot that reads after the first one's write would answer the same digit on the screen the first one moved to. That run did not show it. A reviewer's run did: `0` from More returned to the P1 main menu in one bot and to chat in the other, and the P1 read both replies.

In PR 101's review, both bots read P2's Confirm screen before either recorded the lot. One confirmation recorded two open lots, so Inventory showed 2,133,332 sats for sale when P2 had entered 1,066,666.

Proposal: BB takes an exclusive file lock in the data directory before it subscribes to Signal and holds it for the life of the process. A second start for the same directory exits with `BB is already running for this data directory.` The OS releases the lock when the first process exits or crashes.

Whether the bot also reads the screen inside its write remains open.

## 9. Does every screen show fiat as `Rs.` in Indian grouping?

Settle this before Code item `add-p1`, whose default-trade-amount prompt is the next screen that shows a fiat amount.

Inventory, a lot's screen, and Record a lot's confirm show fiat as `Rs. 75,00,000` ([menu](docs/spec/menu.md)). Every other screen the specs pin shows the amount alone, grouped in thousands, as in `Your sale of 46,480 expired.`

Not settled:

- Whether every screen shows fiat as Inventory does.

## 10. Does Record a lot refuse a base price of 1?

Settle this before Code item `below-base-price`.

The base-price prompt accepts `1`. The confirm shows `Base price: Rs. 1 per bitcoin`, and confirm stores it. A sale is refused only when its price is below that base price, so a base price of 1 refuses almost none. Edit the base price does not work yet.

Not settled:

- Whether the base-price prompt repeats on `1`.

## 11. Does a rejected value say why?

Settle this before Code item `add-p1`, whose Add has the next prompts that reject a value.

[Menu](docs/spec/menu.md) says a value the prompt rejects repeats the prompt. Most prompts give no reason. A text or a PDF at the screenshot prompt gets the prompt again, with nothing above it. The default-trade-amount prompts already say why they reject.

Not settled:

- Whether every rejected value shows one generic line above the prompt, or each prompt shows its own reason.

## 12. Does BB check that signal-cli holds the screenshot?

Settle this before Code item `send-offers`, whose offers carry the screenshot.

signal-cli logs a failed attachment download and carries on, and the message still gives that file an id (signal-cli 0.14.5, `AttachmentHelper.downloadAttachment`, `MessageEnvelope.Attachment.from`). BB keeps that id ([ADR-0077](docs/adr/0077-an-offered-lot-keeps-signal-clis-id-for-its-screenshot.md)), so P2 can confirm an offered lot whose screenshot signal-cli never saved. Each offer's send would then fail.

Proposal: the bot asks signal-cli for each file with `getAttachment` when the message arrives, and gives BB only the files it holds. A screenshot whose download failed then repeats the prompt.
