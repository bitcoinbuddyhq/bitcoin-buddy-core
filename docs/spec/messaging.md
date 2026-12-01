# Messaging

Signal is the only P1 and P2 UI. Production uses the JVM build of signal-cli ≥ 0.14.5 in a Debian proot, with JSON-RPC on loopback ([ADR-0003](../adr/0003-phone-stack.md)). signal-cli 0.14.5 requires Java 25 or later and a compatible native `libsignal-client` library. Its JVM distribution bundles the Linux library for x86_64. An aarch64 Debian proot needs a compatible Linux aarch64 library. [signal-cli requirements](https://github.com/AsamK/signal-cli/blob/v0.14.5/README.md#installation)

Development and end-to-end tests run the bot against a fake signal-cli.

## Production

The bot runs as P2's own Signal account, and signal-cli is a linked device of it, with P2's Signal app as the primary device ([ADR-0072](../adr/0072-the-bot-runs-as-p2s-own-signal-account.md)). So a message from that account's own number, in Note to Self, is from P2. The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. Until a settings file exists, `bitcoin-buddy --signal-cli` and a loopback URL is that override. On P2's phone, signal-cli runs `daemon --tcp 127.0.0.1:7583 --receive-mode=manual --no-receive-stdout` with `-a` and P2's number, and with `--trust-new-identities always`. A friend who reinstalls Signal has a new safety number, and with signal-cli's default, every send to that friend is rejected as an untrusted identity until someone trusts the new key on the phone. With `always`, BB sends to that friend after any change of key, including a friend whose safety number P2 verified, where the Signal app asks P2 first. BB chooses reaching a friend who reinstalled over that check. With the default, every reinstall silences that friend until P2 trusts the new key on the phone. The bot's requests carry no account. The bot subscribes with `subscribeReceive`, so a message that arrives while the bot is not connected waits at Signal until it subscribes. A message to a number other than the one being answered, such as a welcome, an alert, an offer, or an announcement, is a send. Sends go through one outbound queue. The next send starts only after the previous one has been read. Releasing the next queued send is a clock command, sent when that send is due ([spec](README.md)). An offer dropped because that P1 has an open sale is removed from this queue before it is sent ([offer](offer.md)). A backup is a send to the backup holder with its file as a data URI in `attachments` ([backup](backup.md)), so it needs no path that signal-cli can read. signal-cli stamps the disappearing-message timer it has stored for that chat on each send. After signal-cli accepts a backup, the bot reads that timer with `listContacts` and the backup holder's number, as `messageExpirationTime`, where 0 is off. Templates stay seeded; live phone numbers stay out of git.

From Code item `outbound-queue`, the outbound queue is in the SQLite file, so it survives a restart. A send is recorded in the same write as the change that queues it, such as adding the P1 who gets that welcome, and the queue releases it after that write. A send leaves the queue once the bot reads signal-cli's answer to it, a timestamp or a rejection BB does not keep. A message queued before a restart and not yet written to signal-cli is sent once after it. A send the bot wrote to signal-cli and whose answer it had not read when BB stopped is still first in the queue, and the queue sends it again after the restart. signal-cli chooses each message's timestamp, and its `send` takes no key a recipient dedupes on, so BB cannot know whether that send reached its recipient. The queue sends each message at least once, and the recipient can get that message twice. A backup's send is the exception. BB keeps none across a restart ([backup](backup.md)). A restore empties the queue ([backup](backup.md#restore)).

The bot gives BB each message as one Signal message from its sender, and sends BB's reply to that sender. From Code item `no-reply`, BB gives no reply to a sender that is neither P2 nor a recorded P1 who is not deactivated, and otherwise replies as the menus do ([p1](p1.md)). A send that signal-cli rejects does not stop the bot. The bot gives BB each message as it reads it, also while a request waits for signal-cli's answer. BB keeps a rejected send when the error's `data.response.results` gives its recipient the type `NETWORK_FAILURE`, since sending it again can reach that recipient. The bot sends it again after 60 seconds, by the clock port, until signal-cli answers with a timestamp or a rejection BB does not keep. BB drops a send on any other rejection, including `RATE_LIMIT_FAILURE` ([ADR-0072](../adr/0072-the-bot-runs-as-p2s-own-signal-account.md#rate-limits)) and one with no `data`. Until a kept send goes, the bot sends nothing else to its recipient, so each recipient gets BB's sends in the order BB made them. Sends to other recipients go, and a kept send does not hold any message that reaches P2, so BB records each message when it arrives, and a sale's 24 hours never end on an I've paid that arrived in time. BB drops a pay screen it has not sent when its sale is no longer open, so a P1 never gets payment instructions for a sale P2 cannot confirm. Until Code item `outbound-queue`, a message that reaches P2 while the bot waits for the answer to a send is answered after that send, in the order the messages arrived. From that item, BB records each message when the bot reads it, also while a send waits for its answer, and its reply waits its turn in that recipient's order. signal-cli acknowledges a message to Signal before the bot reads it, so the bot's copy is the only one. From Code item `outbound-queue`, the bot writes each message it gives BB to the SQLite file when it reads it, and BB removes it in the write that answers it. That write overwrites the message in the SQLite file. `bitcoin-buddy.db-wal` can still hold it until SQLite reuses that space, or BB closes the database. After a restart, BB answers each message left there before any new one and before any clock command, in the order they arrived, because the bot read each one before BB stopped. The bot answers only a data message whose envelope has a `sourceNumber`, and skips any other `receive`. Until Code item `p2-menu`, that includes P2's Note to Self, which signal-cli delivers as a `syncMessage.sentMessage`. It also skips a message posted in a Signal group chat, which signal-cli delivers as a data message with a `groupInfo`. That message gets no reply and leaves its sender's menu screen as it was. The bot also skips a data message from the account's own number, which another linked device of P2's account can send, so BB reads P2 only from Note to Self. Each `receive` names that number as `account`.

`bitcoin-buddy` and `bitcoin-buddy dev` each take an exclusive lock on `bitcoin-buddy.lock` in the database's folder before they open the database, and hold it until the process ends. Two bots on one database would each answer every message, and one confirm could record two lots. A start for a folder whose lock another process holds writes `BB is already running for this data directory.` on stderr and exits with status 1. It opens no database and does not connect to signal-cli. The OS releases the lock when the process that holds it exits or is killed.

Seeded: P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`.

## Fake signal-cli

`bitcoin-buddy dev` runs a fake signal-cli at `tcp://127.0.0.1:8765` for P2 `+910000000000`, and the bot against it through the signal-cli adapter, in one process. It prints that URL. When that URL is in use, it exits with status 1 and says on stderr that another `bitcoin-buddy dev` may be running. The fake speaks signal-cli's JSON-RPC, one JSON object per line in each direction. A request with no `account` acts as P2, as signal-cli started with `-a` does. A request with an `account` acts as that number, as in signal-cli's multi-account mode. `subscribeReceive` subscribes the connection to that account's messages and answers with a subscription id. `send` delivers its `message` to each number in `recipient`, as a data message from the sending account, in a `receive` notification to every connection subscribed as that number. It then answers with a `timestamp`. The fake can also deliver a message posted in a Signal group chat from a number to P2, as a data message with a `groupInfo`, and records no send for it. The fake can hold its answers to P2's sends until it is told to write them, as a send on P2's phone waits on the network. From Code item `accept-offer`, it can hold only its answers to P2's sends to one number. It records each such send and delivers its message before it holds the answer. The fake can take a number off Signal. From Code item `outbound-queue`, it can put that number back. A send to a number off Signal reaches no one, and the fake records it apart from its record of sends. A send to one number off Signal gets the JSON-RPC error `-1`, `Failed to send message`, as signal-cli answers a send to a number that is not on Signal. From Code item `outbound-queue`, the fake can fail P2's sends to one number on the network until it is told to stop. Each such send reaches no one and gets the JSON-RPC error `-1`, `Failed to send message`, whose `data.response.results` holds that number with the type `NETWORK_FAILURE`. The fake records each send it reads, one entry per recipient, in the order it reads them. A send to a number with no subscribed connection reaches no one. Any other method gets the JSON-RPC error `-32601`, and a request the fake cannot read gets `-32600`. The connection stays open after either. A failed accept does not stop the fake.

`bitcoin-buddy client` and a Signal number is a terminal on `tcp://127.0.0.1:8765` as that number. A Signal number is `+`, then 1 to 15 digits, the first not `0`. Every request the terminal writes names that number as its `account`. Each line typed is a `send` to P2, and an empty line sends nothing. Each message the terminal receives is printed, then a blank line. When its input ends, the terminal sends nothing more. It keeps printing messages until 2 seconds pass with none, then exits with status 0. A bad Signal number, a bad loopback URL, or an unknown command exits with status 1 and a message on stderr. When nothing listens at `tcp://127.0.0.1:8765`, the terminal exits with status 1 and says on stderr to start `bitcoin-buddy dev`.

From Code item `p2-menu`, a send from P2 to P2 reaches P2's other connections the way P2's Note to Self reaches signal-cli, as a `syncMessage.sentMessage` whose `destinationNumber` is P2, and the bot reads it as a message from P2. The fake can also deliver a message P2 sent another number from P2's phone to P2's connections, as a `syncMessage.sentMessage` whose `destinationNumber` is that number, and records no send for it. The fake can also deliver a data message from P2's own number to P2's connections, and records no send for it. Neither message gets a reply, and each leaves P2's screen as it was. `bitcoin-buddy dev` keeps its database as `bitcoin-buddy.db` in `~/.bitcoin-buddy-dev`, so no fixture record reaches the folder `bitcoin-buddy` uses ([backup](backup.md)).

From Code item `offered-lot`, the fake can deliver a message with a file, which P2 sent in Note to Self from P2's phone, to P2's connections, as a `syncMessage.sentMessage` whose `destinationNumber` is P2. Its `attachments` give each file's `id`, `filename`, and `contentType`, as signal-cli's do, and its `message` is null when it has no text. The fake records no send for it. The bot gives BB each file's id, file name, and content type with the message, a file with a null `filename` by its id as its file name, and a null `message` as no text.

From Code item `backup`, each entry in a `send`'s `attachments` is a data URI that names its file, and the fake records each file's name and bytes with that send. The fake keeps a timer for each number, 0 until a test sets it, and `listContacts` with a number reports it as `messageExpirationTime`. A test can make the fake reject `listContacts`, or leave it unanswered.

From Code item `check-price`, `bitcoin-buddy dev --spot` and a spot in fiat per bitcoin runs the bot with a fixed-spot fake at the price oracle port, a boundary where [`tests/README.md`](../../tests/README.md) allows a fake ([ADR-0058](../adr/0058-a-slice-lands-the-screens-that-call-it.md)). Without it, the price oracle gives none.

## Seams

### Message: signal-cli on loopback

The `bitcoin-buddy` binary connects to signal-cli on loopback, and the outbound queue releases sends BB has queued through it. A fake signal-cli checks where the bot connects and the order the sends arrive in, that it holds the answer to a send when told, and that it rejects a send to a number off Signal as signal-cli does.

This runs with Code item `signal-cli`, after Code item `p1-menu` ([roadmap](../roadmap.md#code)). The fake signal-cli stands in for signal-cli. The on-device daemon is not this seam.

Given a fake with P2 `+910000000000` at `tcp://127.0.0.1:7583`, `bitcoin-buddy` run with no arguments connects there. Within 4 seconds, the fake counts one connection. Given fakes at `tcp://127.0.0.1:7583` and `tcp://127.0.0.1:7584`, `bitcoin-buddy --signal-cli tcp://127.0.0.1:7584` connects there and not to `tcp://127.0.0.1:7583`. Within 4 seconds, the fake at `tcp://127.0.0.1:7584` counts one connection, and the fake at `tcp://127.0.0.1:7583` counts none.

With Code item `signal-cli`, given a fake with P2 `+910000000000` at `tcp://127.0.0.1:0` and `bitcoin-buddy --signal-cli` with its URL connected to it, a second `bitcoin-buddy --signal-cli` with that URL and the same home folder exits within 4 seconds with status 1 and stderr `BB is already running for this data directory.`, and the fake counts one connection. Once the first is killed, a third start with that home folder connects, and within 4 seconds the fake counts two connections.

Seeded P2 `+910000000000`, connected to a fake at `tcp://127.0.0.1:0`, sends body `one`, then body `two`, to `+910000000001`. The fake reads `one` before it reads `two`. The fake's record of sends lists `one` from `+910000000000` to `+910000000001`, then `two` from `+910000000000` to `+910000000001`.

With Code item `signal-cli`, seeded P2 `+910000000000` is connected to a fake at `tcp://127.0.0.1:0`, and `+910000000002` is off Signal. P2's send of body `one` to `+910000000002` gets the JSON-RPC error `-1`, `Failed to send message`, and the fake's record of sends stays empty.

With Code item `signal-cli`, seeded P2 `+910000000000` is connected to a fake at `tcp://127.0.0.1:0` that holds its answers to P2's sends. P2 sends body `one` to `+910000000001`. After 500 milliseconds, the send has not returned. Once the fake writes the held answer, the send returns within 4 seconds, and the fake's record of sends lists `one` from `+910000000000` to `+910000000001`.

### Message: terminal on the fake signal-cli

A terminal, or a P1's own connection, subscribed as a Signal number on the fake signal-cli sends messages to P2. The bot, connected to the same fake, answers each one through BB.

The first four cases run with Code item `signal-cli`, after Code item `p1-menu`, whose menu is the first reply a terminal can check. A later place in the Code list would leave that menu with no way to use it by hand until then ([ADR-0063](../adr/0063-development-runs-the-bot-against-a-fake-signal-cli.md), [roadmap](../roadmap.md#code)). Do not test it before Code item `signal-cli`. The later cases run with Code items `p2-menu`, `outbound-queue`, `add-p1`, `no-reply`, and `check-price`, as each one names.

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

Both messages that reached P2 while the bot waited got answers, in the order they arrived. From Code item `outbound-queue`, the connection receives neither, because both reached P2 before signal-cli answered the send that showed that menu ([menu](menu.md)). It then sends `5` again and receives the first screen above.

With Code item `signal-cli`, the same fake and bot, the fake holds its answers to P2's sends. A connection subscribed as `+910000000001` sends `trade` to P2 and receives its reply. A connection subscribed as `+910000000002` sends `trade` to P2, and the fake then takes `+910000000002` off Signal. `+910000000001` sends `5`, and the fake writes the held answer. From Code item `outbound-queue`, the fake writes the held answer before `+910000000001` sends `5`. Within 4 seconds, `+910000000001` receives exactly the `1. Sell` screen above, and the fake's record of sends to numbers off Signal lists the P1 menu from `+910000000000` to `+910000000002`. The bot's send to `+910000000002` was rejected, and the rejection did not stop the bot.

Those four cases hold only before Code item `no-reply`, while the bot answers any number and no P1 has been added.

With Code item `p2-menu`, a terminal subscribed as `+910000000000` sends `menu` to P2, in Note to Self, and gets the P2 main menu ([menu](menu.md)).

With Code item `p2-menu`, the fake first delivers `1`, which P2 sent `+910000000001` from P2's phone, to P2's connections. Then that terminal sends `menu`, and its input ends. Within 4 seconds, the terminal's screen reads exactly the P2 main menu once, then a blank line, and nothing more. The message to `+910000000001` got no reply.

With Code item `p2-menu`, a connection subscribed as `+910000000000` sends `menu` to P2, in Note to Self, and receives the P2 main menu. The fake then delivers `trade` to P2's connections, as a data message from `+910000000000`, and that connection sends `5`. Its next message, within 4 seconds, is exactly `To be implemented.` with the P2 main menu ([menu](menu.md)). The data message got no reply and left P2's screen as it was.

With Code item `p2-menu`, the fake holds its answers to P2's sends. A connection subscribed as `+910000000001` sends `trade` to P2 and receives the P1 menu above, and BB stops. The fake then stops holding answers. After BB starts again on the same database file, within 4 seconds that connection receives the P1 menu again. It sends `5` and receives exactly the `1. Sell` screen above. Two seconds later, BB stops and starts again, and that connection receives nothing within 2 seconds. From Code item `no-reply`, P2 first adds `+910000000001`, with the values the add-a-P1 seam in [p1](p1.md) gives that number.

With Code item `offered-lot`, a connection subscribed as `+910000000000` sends, in Note to Self, the messages that bring P2 to Record a lot's screenshot prompt ([menu](menu.md)). The fake then delivers file `rate.png` of type `image/png`, with no text, which P2 sent in Note to Self from P2's phone, to P2's connections. That connection receives that file message, and its next message, within 4 seconds, is exactly the comment menu ([menu](menu.md)). Standing alone, that file has id `9bd8f2c1.png` and a null `filename`, and that connection's `2` on the comment menu gets the confirm with `Screenshot: 9bd8f2c1.png`.

With Code item `add-p1`, that P2 terminal adds `+910000000001` through Friends → Add, with the values the add-a-P1 seam in [p1](p1.md) gives that number. A terminal already subscribed as `+910000000001` receives the welcome from adding Ada ([menu](menu.md)).

With Code item `add-p1`, a fault at the persistence port stops BB right after the write that adds `+910000000001` as above. The terminal subscribed as `+910000000001` has received nothing. After BB starts again on the same database file, within 4 seconds that terminal receives the welcome from adding Ada. The fake's record of sends lists that welcome from `+910000000000` to `+910000000001` once.

With Code item `add-p1`, the fake fails P2's sends to `+910000000001` on the network, and P2 adds `+910000000001` as above. The terminal subscribed as `+910000000001` receives nothing. P2 then sends `menu`, and within 4 seconds P2's connection receives the P2 main menu. That terminal sends `trade` and receives nothing. The fake stops failing those sends. The clock moves 59 seconds, and within 2 seconds that terminal receives nothing. The clock moves 1 more second. Within 4 seconds that terminal receives the welcome from adding Ada, then the P1 menu that `trade` shows ([menu](menu.md)). The fake's record of sends lists that welcome from `+910000000000` to `+910000000001` twice.

With Code item `expire-sale`, the worked self-custody P1 has an open sale of fiat 46,480 on the pay screen, with no I've paid, and the fake fails P2's sends to that P1 on the network. One minute before the 24 hours end, that P1 sends `1`, I've paid. When the 24 hours end, the sale stays open, and reserved fiat stays 46,480. Standing alone, the fake fails those sends from before that P1's address opens the sale, so the pay screen is kept, and that P1 never marks I've paid. When the 24 hours end, the sale expires. The fake stops failing those sends, and the clock moves 60 seconds. Within 4 seconds that P1 receives the sale-expiry message ([menu](menu.md)), and the fake's record of sends lists no pay screen sent after the sale expired.

With Code item `outbound-queue`, P2 is at Record a lot's confirm for the worked lot, and the fake fails P2's sends to `+910000000000` on the network. P2's `1` records the lot. P2's next `1` gets no reply and records no second lot. The fake stops failing those sends, and the clock moves 60 seconds. Within 4 seconds P2's connection receives Inventory with one lot.

With Code item `outbound-queue`, P2 is at Record a lot's confirm for the worked lot, and the fake takes `+910000000000` off Signal. P2's `1` records the lot, and signal-cli rejects the reply, so BB drops it. The fake puts `+910000000000` back on Signal. P2's next `1` gets no reply and records no second lot. P2's `menu` receives the P2 main menu.

With Code item `accept-offer`, Ada, in custody mode, is on an offer, and the fake fails P2's sends to `+910000000001` on the network. Ada's `1` accepts the offer and opens a sale. Ada's next `1` gets no reply. The sale is not marked I've paid, and P2 is not told. Standing alone, the fake holds its answers to P2's sends to `+910000000001` instead. Ada's `1` accepts the offer, and the fake delivers the pay screen and holds the answer. Ada's next `1` gets no reply. The sale is not marked I've paid, and P2 is not told. Once the fake writes that answer, Ada's `1` marks I've paid. Standing alone, the fake takes `+910000000001` off Signal before Ada's `1` accepts the offer, so signal-cli rejects the pay screen and BB drops it. Ada's next `1` gets no reply. The sale is not marked I've paid, and P2 is not told. The fake puts `+910000000001` back on Signal. Ada's `1` still gets no reply. Ada's `trade` receives the pay screen, and then Ada's `1` marks I've paid.

With Code item `announce`, the worked self-custody P1 is on the pay screen of an open sale of fiat 46,480, and the fake fails P2's sends to that P1 on the network. P2 announces `Desk note`, and that send is kept. That P1's `1` marks I've paid.

With Code item `expire-sale`, the worked self-custody P1 has an open sale of fiat 46,480 on the pay screen, with no I've paid, and the fake holds its answers to P2's sends to `+910000000000`. P2 sends `menu`. Five seconds before the 24 hours end, that P1 sends `1`, I've paid. When the 24 hours end, the fake still holds that answer, the sale stays open, and reserved fiat stays 46,480.

With Code item `no-reply`, the first four cases change. In each, P2 first adds `+910000000001` as above. In the fourth, P2 also adds `+910000000002` with the values the add-a-P1 seam in [p1](p1.md) gives that number. Then, in the first two, that P1's `trade` shows the P1 menu once, and the last two hold as stated. A terminal subscribed as `+910000000009` that sends `trade` gets no reply within 2 seconds. P2's `menu` still shows the P2 main menu.

With Code item `check-price`, the bot run with the fixed-spot fake at spot 8,000,000 per bitcoin shows `Spot: Rs. 80,00,000 per bitcoin` on a P1's Check bitcoin price.

### Message: in the SQLite file

BB answers a message and closes the database. The case gives BB the message as the bot does, with no bot and no signal-cli.

With Code item `outbound-queue`, `+910000000007` with no screen sends `hello from a friend` and gets no reply. Once BB closes the database, no file in its folder holds `hello from a friend`.
