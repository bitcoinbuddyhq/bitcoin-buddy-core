# Messaging

Signal is the only P1 and P2 UI. Production uses signal-cli ≥ 0.14.5 on OpenJDK 21, JSON-RPC on loopback from a Debian proot. Development and black-box tests use a TCP dev hub.

## Production

The bot runs as P2's own Signal account, so a message from that account's own number, in Note to Self, is from P2. The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. A message to a number other than the one being answered, such as a welcome, an alert, an offer, or an announcement, is a send. Sends go through one outbound queue. The next send starts only after the previous one has been read. An offer dropped because that P1 has an open sale is removed from this queue before it is sent ([offer](offer.md)). Templates stay seeded; live phone numbers stay out of git.

Seeded: P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`.

## Dev hub

A local TCP hub on port `8765` replaces signal-cli. A client registers as an E.164 sender, then sends text through `bitcoin_buddy::application::menu::dispatch`. That function tries `show_menu`, then `route_reply`, then `later_row`. From Code item `no-reply`, the hub sends each message through `bitcoin_buddy::application::p1::reply_to_sender` instead. It gives no reply to a sender that is neither P2 nor a recorded P1 who is not deactivated, and otherwise returns what `dispatch` returns. Each connection is one Signal number. The first line is `register` and that number. The hub answers `ok`. A first line that is not `register` followed by `+` and digits answers `no`. Each following line is one message. The reply is the text that call returns, followed by a blank line. A reply line that is empty or starts with `.` is sent with one more `.` in front, and the client removes it, so a blank line inside a reply does not end it. When that call returns no reply, the hub sends only the blank line. The hub takes P2's number, `+910000000000` unless `--p2` names another, and a client registered as that number is P2. `--spot` makes the hub use a fixed-spot fake at the price oracle port, a boundary where [`tests/README.md`](../../tests/README.md) allows a fake, with that spot in fiat per bitcoin ([ADR-0058](../adr/0058-a-slice-lands-the-screens-that-call-it.md)). Without it, there is no spot. The hub delivers each send to the connection registered as its recipient, framed like a reply. When no connection is registered as that number, the hub holds the send until that number registers or the hub stops. A registering client gets `ok` first, then the sends held for its number, in the order they were made. When two connections register as one number, the most recent one gets the sends. An aborted connection, a reset, an interrupt, or a would-block does not stop the hub. Too many open files, running out of memory, or a connection whose session cannot start pauses and tries again. That connection is dropped. The hub stops without needing a free descriptor, so a full file table does not block it. Any other failure to accept a connection stops the process.

## Seams

### `signal_cli_loopback`

`bitcoin_buddy::adapters::signal_cli`

This runs with Code item `signal-cli`, after Code item `dev-hub` ([roadmap](../roadmap.md#code)). Do not test it before then. A fixture stands in for signal-cli. The on-device daemon is not this seam.

With no override, the bot connects to the fixture at `tcp://127.0.0.1:7583`. When settings set the loopback URL to `tcp://127.0.0.1:7584`, the bot connects to the fixture there and does not connect to `tcp://127.0.0.1:7583`. Seeded P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`. The fixture reads `one` before it reads `two`.

### `dev_hub_register_and_send`

`bitcoin_buddy::dev::hub` accepting a seeded register-then-send client

The first case runs with Code item `dev-hub`, after Code item `p1-menu` ([ADR-0056](../adr/0056-the-dev-hub-follows-the-p1-menu.md), [roadmap](../roadmap.md#code)). Do not test it before then. The later cases run with Code items `record-lot`, `add-p1`, `no-reply`, and `price-sale`, as each one names.

Given a fixture hub on an ephemeral port with P2 `+910000000000`, a client sends `register +910000000001`, then `trade`. The outbound reply is the P1 menu that wake word shows ([menu](menu.md)). It does not assert a price, a sale, an offer, a payout, or a P2 screen. The reply arrives within the fixture's reply timeout. That case holds only before Code item `no-reply`, while the hub answers any registered number and `+910000000001` has not been added.

With Code item `record-lot`, a client registered as `+910000000000` sends `menu` and gets the P2 main menu ([menu](menu.md)).

With Code item `add-p1`, that P2 client adds `+910000000001` through P1s → Add, with the values the `add_p1` seam in [p1](p1.md) gives that number. A client already registered as `+910000000001` receives the welcome from adding Ada ([menu](menu.md)). Standing alone, a client that registers as `+910000000001` only after that add receives `ok`, then that welcome.

With Code item `no-reply`, the first case changes: P2 first adds `+910000000001` as above, and then that P1's `trade` shows the P1 menu. A client that sends `register +910000000009`, then `trade`, gets no reply within the fixture's reply timeout. P2's `menu` still shows the P2 main menu.

With Code item `price-sale`, a fixture hub started with spot 8,000,000 per bitcoin shows that spot on that P1's Check bitcoin price.
