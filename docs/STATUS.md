# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is GitHub: https://github.com/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `electrum-rpc`: Turn the Electrum plugin on with `electrum_rpc_url`, which P2 sets at Desk → Phone → Electrum on or off, and reach the local Electrum daemon over its JSON-RPC: on the Unix socket in the Electrum datadir when the URL is `auto`, or on an explicit loopback TCP URL. Phone lands with it. Until it lands, only `bitcoin-buddy dev` turns the plugin on. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`menu.md`](spec/menu.md), and [`backup.md`](spec/backup.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
