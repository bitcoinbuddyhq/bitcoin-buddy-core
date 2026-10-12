# Messaging

Signal is the only P1 and P2 UI. Production uses signal-cli ≥ 0.14.5 on OpenJDK 21, JSON-RPC on loopback from a Debian proot. Development and black-box tests use a TCP dev hub that speaks the same inbound and outbound message protocol.

This seam belongs to the TCP dev hub slice, which follows every inventory slice in the [roadmap](../roadmap.md#code). Do not test it before then.

## Production

The bot connects to signal-cli at `tcp://127.0.0.1:7583` unless settings override that loopback URL. Sends are serialized through one outbound queue. Templates stay seeded; live phone numbers stay out of git.

## Dev hub

A local TCP hub on port `8765` replaces signal-cli. A client registers as an E.164 sender, then sends text the bot handles through the same dispatcher used in production.

## Seams

### `dev_hub_register_and_send`

`bitcoin_buddy::dev::hub` accepting a seeded register-then-send client

TCP dev hub slice. Given a seeded P2 `+910000000000` and a fixture hub on an ephemeral port, a registered client can send one inbound body and receive the bot's outbound replies over the same socket protocol within the fixture's reply timeout.
