# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `add-p1`: Add a P1. Its welcome goes on the outbound queue. A rate-limited send goes again, and the fake signal-cli holds a send until its recipient subscribes. Specified in [`p1.md`](spec/p1.md), [`menu.md`](spec/menu.md), and [`messaging.md`](spec/messaging.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
