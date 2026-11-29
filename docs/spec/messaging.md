# Messaging

Signal is the only P1 and P2 UI. Production uses signal-cli ≥ 0.14.5 on OpenJDK 21, JSON-RPC on loopback from a Debian proot. Development and end-to-end tests run the bot against a fake signal-cli.

## Production

The bot runs as P2's own Signal account, and signal-cli is a linked device of it, with P2's Signal app as the primary device ([ADR-0072](../adr/0072-the-bot-runs-as-p2s-own-signal-account.md)). So a message from that account's own number, in Note to Self, is from P2. The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. Until a settings file exists, `bitcoin-buddy --signal-cli` and a loopback URL is that override. On P2's phone, signal-cli runs `daemon --tcp 127.0.0.1:7583 --receive-mode=manual` with `-a` and P2's number. The bot's requests carry no account. The bot subscribes with `subscribeReceive`, so a message that arrives while the bot is not connected waits at Signal until it subscribes. A message to a number other than the one being answered, such as a welcome, an alert, an offer, or an announcement, is a send. Sends go through one outbound queue. The next send starts only after the previous one has been read. Releasing the next queued send is a clock command, sent when that send is due ([spec](README.md)). An offer dropped because that P1 has an open sale is removed from this queue before it is sent ([offer](offer.md)). A backup is a send to the backup holder with its file as a data URI in `attachments` ([backup](backup.md)), so it needs no path that signal-cli can read. signal-cli stamps the disappearing-message timer it has stored for that chat on each send. After signal-cli accepts a backup, the bot reads that timer with `listContacts` and the backup holder's number, as `messageExpirationTime`, where 0 is off. Templates stay seeded; live phone numbers stay out of git.

From Code item `add-p1`, the outbound queue is in the SQLite file, so it survives a restart. A send is recorded in the same write as the change that queues it, such as adding the P1 who gets that welcome, and the queue releases it after that write. A send leaves the queue once the bot reads signal-cli's answer to it, a timestamp or a rejection. A message queued before a restart and not yet written to signal-cli is sent once after it. A send the bot wrote to signal-cli and whose answer it had not read when BB stopped is still first in the queue, and the queue sends it again after the restart. signal-cli chooses each message's timestamp, and its `send` takes no key a recipient dedupes on, so BB cannot know whether that send reached its recipient. The queue sends each message at least once, and the recipient can get that message twice. A backup's send is the exception. BB keeps none across a restart ([backup](backup.md)). A restore empties the queue ([backup](backup.md#restore)).

The bot gives BB each message as one Signal message from its sender, and sends BB's reply to that sender. From Code item `no-reply`, BB gives no reply to a sender that is neither P2 nor a recorded P1 who is not deactivated, and otherwise replies as the menus do ([p1](p1.md)). A send that signal-cli rejects does not stop the bot. A message that reaches P2 while the bot waits for the answer to a send is answered after that send, in the order the messages arrived. The bot answers only a data message whose envelope has a `sourceNumber`, and skips any other `receive`. Until Code item `p2-menu`, that includes P2's Note to Self, which signal-cli delivers as a `syncMessage.sentMessage`. It also skips a message posted in a Signal group chat, which signal-cli delivers as a data message with a `groupInfo`. That message gets no reply and leaves its sender's menu screen as it was. The bot also skips a data message from the account's own number, which another linked device of P2's account can send, so BB reads P2 only from Note to Self. Each `receive` names that number as `account`.

Seeded: P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`.

## Fake signal-cli

`bitcoin-buddy dev` runs a fake signal-cli at `tcp://127.0.0.1:8765` for P2 `+910000000000`, and the bot against it through the signal-cli adapter, in one process. It prints that URL. When that URL is in use, it exits with status 1 and says on stderr that another `bitcoin-buddy dev` may be running. The fake speaks signal-cli's JSON-RPC, one JSON object per line in each direction. A request with no `account` acts as P2, as signal-cli started with `-a` does. A request with an `account` acts as that number, as in signal-cli's multi-account mode. `subscribeReceive` subscribes the connection to that account's messages and answers with a subscription id. `send` delivers its `message` to each number in `recipient`, as a data message from the sending account, in a `receive` notification to every connection subscribed as that number. It then answers with a `timestamp`. The fake can also deliver a message posted in a Signal group chat from a number to P2, as a data message with a `groupInfo`, and records no send for it. The fake can hold its answers to P2's sends until it is told to write them, as a send on P2's phone waits on the network. From Code item `add-p1`, it can hold only its answers to P2's sends to one number. It records each such send and delivers its message before it holds the answer. The fake can take a number off Signal. A send to a number off Signal reaches no one, and the fake records it apart from its record of sends. A send to one number off Signal gets the JSON-RPC error `-1`, `Failed to send message`, as signal-cli answers a send to a number that is not on Signal. The fake records each send it reads, one entry per recipient, in the order it reads them. Until Code item `add-p1`, a send to a number with no subscribed connection reaches no one. From Code item `add-p1`, the fake holds that send until a connection subscribes as that number, and that connection then gets the held sends in the order they were made. Any other method gets the JSON-RPC error `-32601`, and a request the fake cannot read gets `-32600`. The connection stays open after either. A failed accept does not stop the fake.

`bitcoin-buddy client` and a Signal number is a terminal on `tcp://127.0.0.1:8765` as that number. A Signal number is `+`, then 1 to 15 digits, the first not `0`. Every request the terminal writes names that number as its `account`. Each line typed is a `send` to P2, and an empty line sends nothing. Each message the terminal receives is printed, then a blank line. When its input ends, the terminal sends nothing more. It keeps printing messages until 2 seconds pass with none, then exits with status 0. A bad Signal number, a bad loopback URL, or an unknown command exits with status 1 and a message on stderr. When nothing listens at `tcp://127.0.0.1:8765`, the terminal exits with status 1 and says on stderr to start `bitcoin-buddy dev`.

From Code item `p2-menu`, a send from P2 to P2 reaches P2's other connections the way P2's Note to Self reaches signal-cli, as a `syncMessage.sentMessage` whose `destinationNumber` is P2, and the bot reads it as a message from P2. The fake can also deliver a message P2 sent another number from P2's phone to P2's connections, as a `syncMessage.sentMessage` whose `destinationNumber` is that number, and records no send for it. The fake can also deliver a data message from P2's own number to P2's connections, and records no send for it. Neither message gets a reply, and each leaves P2's screen as it was. `bitcoin-buddy dev` keeps its database as `bitcoin-buddy.db` in `~/.bitcoin-buddy-dev`, so no fixture record reaches the folder `bitcoin-buddy` uses ([backup](backup.md)).

From Code item `offered-lot`, the fake can deliver a message with a file, which P2 sent in Note to Self from P2's phone, to P2's connections, as a `syncMessage.sentMessage` whose `destinationNumber` is P2. Its `attachments` give each file's `id`, `filename`, and `contentType`, as signal-cli's do, and its `message` is null when it has no text. The fake records no send for it. The bot gives BB each file's id, file name, and content type with the message, a file with a null `filename` by its id as its file name, and a null `message` as no text.

From Code item `backup`, each entry in a `send`'s `attachments` is a data URI that names its file, and the fake records each file's name and bytes with that send. The fake keeps a timer for each number, 0 until a test sets it, and `listContacts` with a number reports it as `messageExpirationTime`.

From Code item `price-sale`, `bitcoin-buddy dev --spot` and a spot in fiat per bitcoin runs the bot with a fixed-spot fake at the price oracle port, a boundary where [`tests/README.md`](../../tests/README.md) allows a fake ([ADR-0058](../adr/0058-a-slice-lands-the-screens-that-call-it.md)). Without it, the price oracle gives none.

## Seams

### Message: signal-cli on loopback

The `bitcoin-buddy` binary connects to signal-cli on loopback, and the outbound queue releases sends BB has queued through it. A fake signal-cli checks where the bot connects and the order the sends arrive in, that it holds the answer to a send when told, and that it rejects a send to a number off Signal as signal-cli does.

This runs with Code item `signal-cli`, after Code item `p1-menu` ([roadmap](../roadmap.md#code)). The fake signal-cli stands in for signal-cli. The on-device daemon is not this seam.

Given a fake with P2 `+910000000000` at `tcp://127.0.0.1:7583`, `bitcoin-buddy` run with no arguments connects there. Within 4 seconds, the fake counts one connection. Given fakes at `tcp://127.0.0.1:7583` and `tcp://127.0.0.1:7584`, `bitcoin-buddy --signal-cli tcp://127.0.0.1:7584` connects there and not to `tcp://127.0.0.1:7583`. Within 4 seconds, the fake at `tcp://127.0.0.1:7584` counts one connection, and the fake at `tcp://127.0.0.1:7583` counts none.

Seeded P2 `+910000000000`, connected to a fake at `tcp://127.0.0.1:0`, sends body `one`, then body `two`, to `+910000000001`. The fake reads `one` before it reads `two`. The fake's record of sends lists `one` from `+910000000000` to `+910000000001`, then `two` from `+910000000000` to `+910000000001`.

With Code item `signal-cli`, seeded P2 `+910000000000` is connected to a fake at `tcp://127.0.0.1:0`, and `+910000000002` is off Signal. P2's send of body `one` to `+910000000002` gets the JSON-RPC error `-1`, `Failed to send message`, and the fake's record of sends stays empty.

With Code item `signal-cli`, seeded P2 `+910000000000` is connected to a fake at `tcp://127.0.0.1:0` that holds its answers to P2's sends. P2 sends body `one` to `+910000000001`. After 500 milliseconds, the send has not returned. Once the fake writes the held answer, the send returns within 4 seconds, and the fake's record of sends lists `one` from `+910000000000` to `+910000000001`.

### Message: terminal on the fake signal-cli

A terminal, or a P1's own connection, subscribed as a Signal number on the fake signal-cli sends messages to P2. The bot, connected to the same fake, answers each one through BB.

The first four cases run with Code item `signal-cli`, after Code item `p1-menu`, whose menu is the first reply a terminal can check. A later place in the Code list would leave that menu with no way to use it by hand until then ([ADR-0063](../adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md), [roadmap](../roadmap.md#code)). Do not test it before Code item `signal-cli`. The later cases run with Code items `p2-menu`, `add-p1`, `no-reply`, and `price-sale`, as each one names.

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

With Code item `signal-cli`, the same fake and bot, the fake holds its answers to P2's sends. A connection subscribed as `+910000000001` sends `trade` to P2 and receives its reply, so the bot waits for the answer to that send. That connection then sends `5`, then `1`, and the fake writes the held answer. Within 4 seconds, the connection receives exactly this:

```
1. Sell
2. Refer a friend
0. Go back
```

Then it receives exactly this:

```
To be implemented.
1. Sell
2. Refer a friend
0. Go back
```

Both messages that reached P2 while the bot waited got answers, in the order they arrived.

With Code item `signal-cli`, the same fake and bot, the fake holds its answers to P2's sends. A connection subscribed as `+910000000001` sends `trade` to P2 and receives its reply. A connection subscribed as `+910000000002` sends `trade` to P2, and the fake then takes `+910000000002` off Signal. `+910000000001` sends `5`, and the fake writes the held answer. Within 4 seconds, `+910000000001` receives exactly the `1. Sell` screen above, and the fake's record of sends to numbers off Signal lists the P1 menu from `+910000000000` to `+910000000002`. The bot's send to `+910000000002` was rejected, and the rejection did not stop the bot.

Those four cases hold only before Code item `no-reply`, while the bot answers any number and no P1 has been added.

With Code item `p2-menu`, a terminal subscribed as `+910000000000` sends `menu` to P2, in Note to Self, and gets the P2 main menu ([menu](menu.md)).

With Code item `p2-menu`, the fake first delivers `1`, which P2 sent `+910000000001` from P2's phone, to P2's connections. Then that terminal sends `menu`, and its input ends. Within 4 seconds, the terminal's screen reads exactly the P2 main menu once, then a blank line, and nothing more. The message to `+910000000001` got no reply.

With Code item `p2-menu`, a connection subscribed as `+910000000000` sends `menu` to P2, in Note to Self, and receives the P2 main menu. The fake then delivers `trade` to P2's connections, as a data message from `+910000000000`, and that connection sends `5`. Its next message, within 4 seconds, is exactly `To be implemented.` with the P2 main menu ([menu](menu.md)). The data message got no reply and left P2's screen as it was.

With Code item `p2-menu`, the fake holds its answers to P2's sends. A connection subscribed as `+910000000001` sends `trade` to P2 and receives the P1 menu above, and BB stops. The fake then stops holding answers. After BB starts again on the same database file, within 4 seconds that connection receives the P1 menu again. It sends `5` and receives exactly the `1. Sell` screen above. Two seconds later, BB stops and starts again, and that connection receives nothing within 2 seconds. From Code item `no-reply`, P2 first adds `+910000000001`, with the values the add-a-P1 seam in [p1](p1.md) gives that number.

With Code item `offered-lot`, a connection subscribed as `+910000000000` sends, in Note to Self, the messages that bring P2 to Record a lot's screenshot prompt ([menu](menu.md)). The fake then delivers file `rate.png` of type `image/png`, with no text, which P2 sent in Note to Self from P2's phone, to P2's connections. That connection receives that file message, and its next message, within 4 seconds, is exactly the comment menu ([menu](menu.md)). Standing alone, that file has id `9bd8f2c1.png` and a null `filename`, and that connection's `2` on the comment menu gets the confirm with `Screenshot: 9bd8f2c1.png`.

With Code item `add-p1`, that P2 terminal adds `+910000000001` through Friends → Add, with the values the add-a-P1 seam in [p1](p1.md) gives that number. A terminal already subscribed as `+910000000001` receives the welcome from adding Ada ([menu](menu.md)). Standing alone, a terminal that subscribes as `+910000000001` only after that add receives that welcome as its first message.

With Code item `add-p1`, a fault at the persistence port stops BB right after the write that adds `+910000000001` as above. The terminal subscribed as `+910000000001` has received nothing. After BB starts again on the same database file, within 4 seconds that terminal receives the welcome from adding Ada. The fake's record of sends lists that welcome from `+910000000000` to `+910000000001` once.

With Code item `add-p1`, the fake holds its answers to P2's sends to `+910000000001`, and P2 adds `+910000000001` as above. The fake records the welcome, delivers it, and holds the answer, and BB stops. The fake then stops holding answers. After BB starts again on the same database file, within 4 seconds the fake's record of sends lists that welcome from `+910000000000` to `+910000000001` twice, and the terminal subscribed as `+910000000001` has received it twice. BB stops and starts again once more. The record still lists that welcome twice.

With Code item `no-reply`, the first four cases change. In each, P2 first adds `+910000000001` as above. In the fourth, P2 also adds `+910000000002` with the values the add-a-P1 seam in [p1](p1.md) gives that number. Then, in the first two, that P1's `trade` shows the P1 menu once, and the last two hold as stated. A terminal subscribed as `+910000000009` that sends `trade` gets no reply within 2 seconds. P2's `menu` still shows the P2 main menu.

With Code item `price-sale`, the bot run with the fixed-spot fake at spot 8,000,000 per bitcoin shows that spot on that P1's Check bitcoin price.
