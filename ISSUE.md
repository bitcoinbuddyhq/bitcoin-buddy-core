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

## 5. How does a lot event share a write with a screen and a queued send?

Settle this before Code item `record-lot`, whose screen is the first written with a lot event.

`Database::append` commits one lot event in its own write. [Menu](docs/spec/menu.md) writes the screen in one write with what the message did. [Messaging](docs/spec/messaging.md) records a send in the same write as the change that queues it. [Clock](docs/spec/clock.md) records what a clock command did to one lot in one write, and a sale expiry can append several lot events to one lot.

Proposal: the Code item opens the write, and the append checks and inserts inside it.

## 6. Does the lot ledger refuse a sale of 0 fiat?

Settle this before Code item `reserve-fiat`.

The lot ledger accepts a sale of 0 fiat. It reserves no fiat, so the lot can lock while that sale is open, and its fiat confirmation then returns the lot to settlement pending. [Lot](docs/spec/lot.md) says a locked lot stays locked. No sale a P1 opens and no offer has 0 fiat, because their Code items check the default minimum buy before the append.

Not settled:

- Whether the lot ledger refuses it, as it refuses 0 sats.
