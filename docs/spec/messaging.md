# Messaging

Signal is the only P1 and P2 UI. Production uses signal-cli ≥ 0.14.5 on OpenJDK 21, JSON-RPC on loopback from a Debian proot. Development and black-box tests use a TCP dev hub that speaks the same inbound and outbound message protocol.

## Production

The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. Sends go through one outbound queue. The next send starts only after the previous one has been read. An offer dropped because that P1 has an open sale is removed from this queue before it is sent ([offer](offer.md)). Templates stay seeded; live phone numbers stay out of git.

Seeded: P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`.

## Dev hub

A local TCP hub on port `8765` replaces signal-cli. A client registers as an E.164 sender, then sends text the bot handles through the same dispatcher used in production.

## Seams

### `signal_cli_loopback`

`bitcoin_buddy::adapters::signal_cli`

signal-cli on loopback slice, after the TCP dev hub slice ([roadmap](../roadmap.md#code)). Do not test it before then. A fixture stands in for signal-cli. The on-device daemon is not this seam.

With no override, the bot connects to the fixture at `tcp://127.0.0.1:7583`. When settings set the loopback URL to `tcp://127.0.0.1:7584`, the bot connects to the fixture there and does not connect to `tcp://127.0.0.1:7583`. Seeded P2 `+910000000000` sends body `one`, then body `two`, to `+910000000001`. The fixture reads `one` before it reads `two`.

### `dev_hub_register_and_send`

`bitcoin_buddy::dev::hub` accepting a seeded register-then-send client

TCP dev hub slice, which follows every inventory slice ([roadmap](../roadmap.md#code)). Do not test it before then. Given a seeded P2 `+910000000000` and a fixture hub on an ephemeral port, a registered client can send one inbound body and receive the bot's outbound replies over the same socket protocol within the fixture's reply timeout.
