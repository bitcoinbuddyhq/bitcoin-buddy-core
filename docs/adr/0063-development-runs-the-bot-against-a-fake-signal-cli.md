# Development runs the bot against a fake signal-cli

The TCP dev hub spoke a line protocol of its own, ran on threads where [ADR-0003](0003-phone-stack.md) says tokio, and called `dispatch` itself, so no end-to-end test ran the signal-cli adapter. Code item 2, `dev-hub`, and item 36, `signal-cli`, tested one seam twice. A fake signal-cli that speaks signal-cli's JSON-RPC over loopback TCP now replaces the hub, and the bot and the development terminal reach it through `bitcoin_buddy::adapters::signal_cli`. Item 2 becomes `signal-cli` and absorbs item 36. P2's phone runs signal-cli with `-a` and `--receive-mode=manual`. With `-a`, the bot's requests carry no account, so the bot needs no number setting. In manual mode, a message waits at Signal while the bot is down, and the answer to `subscribeReceive` tells the bot it is subscribed. The fake gives a terminal signal-cli's multi-account vocabulary, a request that names its account. The on-device check confirms the daemon flags. Where [ADR-0056](0056-the-dev-hub-follows-the-p1-menu.md), [ADR-0057](0057-a-slice-follows-the-slices-that-create-its-givens.md), and [ADR-0058](0058-a-slice-lands-the-screens-that-call-it.md) name the dev hub, the fake signal-cli now does that job.

## Considered options

- Keep the hub and add the adapter at item 36. Two seams would test one transport, and the adapter would stay untested until late in the Code list.
- A multi-account daemon. The production binary would need P2's number, and signal-cli's man page does not show `subscribeReceive` with an account.
- On-start receive. A message that arrives while the bot is down is lost, and there is no handshake.
- A port trait with an in-process fake. End-to-end tests would still skip the adapter.
