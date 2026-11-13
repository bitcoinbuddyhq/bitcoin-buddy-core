# Messaging

Signal is the only P1 and P2 UI. Production uses signal-cli ≥ 0.14.5 on OpenJDK 21, JSON-RPC on loopback from a Debian proot. Development and end-to-end tests run the bot against a fake signal-cli.

## Production

The bot runs as P2's own Signal account, so a message from that account's own number, in Note to Self, is from P2. The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. Until a settings file exists, `bitcoin-buddy --signal-cli` and a loopback URL is that override. On P2's phone, signal-cli runs `daemon --tcp 127.0.0.1:7583 --receive-mode=manual` with `-a` and P2's number. The bot's requests carry no account. The bot subscribes with `subscribeReceive`, so a message that arrives while the bot is not connected waits at Signal until it subscribes. A message to a number other than the one being answered, such as a welcome, an alert, an offer, or an announcement, is a send. Sends go through one outbound queue. The next send starts only after the previous one has been read. Releasing the next queued send is a clock command, sent when that send is due ([spec](README.md)). An offer dropped because that P1 has an open sale is removed from this queue before it is sent ([offer](offer.md)). Templates stay seeded; live phone numbers stay out of git.

The bot gives BB each message as one Signal message from its sender, and sends BB's reply to that sender. From Code item `no-reply`, BB gives no reply to a sender that is neither P2 nor a recorded P1 who is not deactivated, and otherwise replies as the menus do ([p1](p1.md)). A send that signal-cli rejects does not stop the bot. The bot answers only a data message whose envelope has a `sourceNumber`, and skips any other `receive`. Until Code item `record-lot`, that includes P2's Note to Self, which signal-cli delivers as a `syncMessage.sentMessage`. It also skips a message posted in a Signal group chat, which signal-cli delivers as a data message with a `groupInfo`. That message gets no reply and leaves its sender's menu screen as it was.

Seeded: P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`.

## Fake signal-cli

`bitcoin-buddy dev` runs a fake signal-cli at `tcp://127.0.0.1:8765` for P2 `+910000000000`, and the bot against it through the signal-cli adapter, in one process. It prints that URL. The fake speaks signal-cli's JSON-RPC, one JSON object per line in each direction. A request with no `account` acts as P2, as signal-cli started with `-a` does. A request with an `account` acts as that number, as in signal-cli's multi-account mode. `subscribeReceive` subscribes the connection to that account's messages and answers with a subscription id. `send` delivers its `message` to each number in `recipient`, as a data message from the sending account, in a `receive` notification to every connection subscribed as that number. It then answers with a `timestamp`. The fake can also deliver a message posted in a Signal group chat from a number to P2, as a data message with a `groupInfo`, and records no send for it. The fake records each send it reads, one entry per recipient, in the order it reads them. Until Code item `add-p1`, a send to a number with no subscribed connection reaches no one. From Code item `add-p1`, the fake holds that send until a connection subscribes as that number, and that connection then gets the held sends in the order they were made. Any other method gets the JSON-RPC error `-32601`, and a request the fake cannot read gets `-32600`. The connection stays open after either. A failed accept does not stop the fake.

`bitcoin-buddy client` and a Signal number is a terminal on `tcp://127.0.0.1:8765` as that number. A Signal number is `+`, then 1 to 15 digits, the first not `0`. Every request the terminal writes names that number as its `account`. Each line typed is a `send` to P2, and an empty line sends nothing. Each message the terminal receives is printed, then a blank line. When its input ends, the terminal sends nothing more. It keeps printing messages until 2 seconds pass with none, then exits with status 0. A bad Signal number, a bad loopback URL, or an unknown command exits with status 1 and a message on stderr.

From Code item `record-lot`, a send from P2 to P2 reaches P2's other connections the way P2's Note to Self reaches signal-cli, as a `syncMessage.sentMessage` whose `destinationNumber` is P2, and the bot reads it as a message from P2.

From Code item `price-sale`, `bitcoin-buddy dev --spot` and a spot in fiat per bitcoin runs the bot with a fixed-spot fake at the price oracle port, a boundary where [`tests/README.md`](../../tests/README.md) allows a fake ([ADR-0058](../adr/0058-a-slice-lands-the-screens-that-call-it.md)). Without it, there is no spot.

## Seams

### Message: signal-cli on loopback

The `bitcoin-buddy` binary connects to signal-cli on loopback, and the outbound queue releases sends BB has queued through it. A fake signal-cli checks where the bot connects and the order the sends arrive in.

This runs with Code item `signal-cli`, after Code item `p1-menu` ([roadmap](../roadmap.md#code)). The fake signal-cli stands in for signal-cli. The on-device daemon is not this seam.

Given a fake with P2 `+910000000000` at `tcp://127.0.0.1:7583`, `bitcoin-buddy` run with no arguments connects there. Within 4 seconds, the fake counts one connection. Given fakes at `tcp://127.0.0.1:7583` and `tcp://127.0.0.1:7584`, `bitcoin-buddy --signal-cli tcp://127.0.0.1:7584` connects there and not to `tcp://127.0.0.1:7583`. Within 4 seconds, the fake at `tcp://127.0.0.1:7584` counts one connection, and the fake at `tcp://127.0.0.1:7583` counts none.

Seeded P2 `+910000000000`, connected to a fake at `tcp://127.0.0.1:0`, sends body `one`, then body `two`, to `+910000000001`. The fake reads `one` before it reads `two`. The fake's record of sends lists `one` from `+910000000000` to `+910000000001`, then `two` from `+910000000000` to `+910000000001`.

### Message: terminal on the fake signal-cli

A terminal subscribed as a Signal number on the fake signal-cli sends messages to P2. The bot, connected to the same fake, answers each one through BB.

The first two cases run with Code item `signal-cli`, after Code item `p1-menu` ([ADR-0056](../adr/0056-the-dev-hub-follows-the-p1-menu.md), [ADR-0063](../adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md), [roadmap](../roadmap.md#code)). Do not test it before then. The later cases run with Code items `record-lot`, `add-p1`, `no-reply`, and `price-sale`, as each one names.

Given a fake at `tcp://127.0.0.1:0` with P2 `+910000000000` and the bot connected to it, a terminal subscribed as `+910000000001` types `trade`, a send to P2, and its input ends. Within 4 seconds, the terminal's screen reads exactly the P1 menu that wake word shows ([menu](menu.md)), then a blank line, and nothing more, because the terminal has stopped:

```
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat
```

It does not assert a price, a sale, an offer, a payout, or a P2 screen.

With Code item `signal-cli`, the same fake and bot, and the same terminal subscribed as `+910000000001`, the fake first delivers `trade` from `+910000000001`, posted in a Signal group chat, to P2. Then the terminal types `trade`, a send to P2, and its input ends. Within 4 seconds, the terminal's screen reads exactly the P1 menu above once, then a blank line, and nothing more. The message posted in the Signal group chat got no reply.

Those two cases hold only before Code item `no-reply`, while the bot answers any number and `+910000000001` has not been added.

With Code item `record-lot`, a terminal subscribed as `+910000000000` sends `menu` to P2, in Note to Self, and gets the P2 main menu ([menu](menu.md)).

With Code item `add-p1`, that P2 terminal adds `+910000000001` through P1s → Add, with the values the add-a-P1 seam in [p1](p1.md) gives that number. A terminal already subscribed as `+910000000001` receives the welcome from adding Ada ([menu](menu.md)). Standing alone, a terminal that subscribes as `+910000000001` only after that add receives that welcome as its first message.

With Code item `no-reply`, the first two cases change. In each, P2 first adds `+910000000001` as above, and then that P1's `trade` shows the P1 menu once. A terminal subscribed as `+910000000009` that sends `trade` gets no reply within 2 seconds. P2's `menu` still shows the P2 main menu.

With Code item `price-sale`, the bot run with the fixed-spot fake at spot 8,000,000 per bitcoin shows that spot on that P1's Check bitcoin price.
