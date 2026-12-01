# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `rate-limit`: A rate-limited send goes again. The fake signal-cli rate-limits P2's sends to one number, holds its answers to P2's sends to one number, and holds a send until its recipient subscribes. Specified in [`messaging.md`](spec/messaging.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
