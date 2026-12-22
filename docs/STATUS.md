# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is GitHub: https://github.com/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `electrum-rpc`: Let P2 turn the Electrum plugin on and off at Desk → Phone → Electrum on or off, with a warning of unconfirmed payouts at Turn off, and reach the local Electrum daemon over its JSON-RPC, only on its Unix socket. Phone lands with it. Until it lands, only `bitcoin-buddy dev` turns the plugin on. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`menu.md`](spec/menu.md), and [`backup.md`](spec/backup.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
