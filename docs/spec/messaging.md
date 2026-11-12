# Messaging

Signal is the only P1 and P2 UI. Production uses signal-cli ≥ 0.14.5 on OpenJDK 21, JSON-RPC on loopback from a Debian proot. Development and black-box tests use a TCP dev hub.

## Production

The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. Sends go through one outbound queue. The next send starts only after the previous one has been read. An offer dropped because that P1 has an open sale is removed from this queue before it is sent ([offer](offer.md)). Templates stay seeded; live phone numbers stay out of git.

Seeded: P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`.

## Dev hub

A local TCP hub on port `8765` replaces signal-cli. A client registers as an E.164 sender, then sends text through `bitcoin_buddy::application::menu::dispatch`. That function tries `show_menu`, then `route_reply`, then `later_row`. Each connection is one Signal number. The first line is `register` and that number. The hub answers `ok`. A first line that is not `register` followed by `+` and digits answers `no`. Each following line is one message. The reply is the text `dispatch` returns, followed by a blank line. A reply line that is empty or starts with `.` is sent with one more `.` in front, and the client removes it, so a blank line inside a reply does not end it. When `dispatch` returns no reply, the hub sends only the blank line. An aborted connection, a reset, an interrupt, or a would-block does not stop the hub. Too many open files, running out of memory, or a connection whose session cannot start pauses and tries again. That connection is dropped. The hub stops without needing a free descriptor, so a full file table does not block it. Any other failure to accept a connection stops the process.

## Seams

### `signal_cli_loopback`

`bitcoin_buddy::adapters::signal_cli`

This runs with Code item 36, after Code item 2 ([roadmap](../roadmap.md#code)). Do not test it before then. A fixture stands in for signal-cli. The on-device daemon is not this seam.

With no override, the bot connects to the fixture at `tcp://127.0.0.1:7583`. When settings set the loopback URL to `tcp://127.0.0.1:7584`, the bot connects to the fixture there and does not connect to `tcp://127.0.0.1:7583`. Seeded P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`. The fixture reads `one` before it reads `two`.

### `dev_hub_register_and_send`

`bitcoin_buddy::dev::hub` accepting a seeded register-then-send client

This runs with Code item 2, after Code item 1 ([ADR-0056](../adr/0056-the-dev-hub-follows-the-p1-menu.md), [roadmap](../roadmap.md#code)). Do not test it before then. Given a seeded P2 `+910000000000` and a fixture hub on an ephemeral port, a client sends `register +910000000001`, then `trade`. The outbound reply is the P1 menu that wake word shows ([menu](menu.md)). It does not assert a price, a sale, an offer, a payout, or a P2 screen. The reply arrives within the fixture's reply timeout.
