# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is GitHub: https://github.com/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `electrum-send`: With the Electrum plugin on, send the payout through the local Electrum daemon. Specified in [`electrum-plugin.md`](spec/electrum-plugin.md), [`payouts.md`](spec/payouts.md), [`lot.md`](spec/lot.md), [`menu.md`](spec/menu.md), and [`clock.md`](spec/clock.md). See [ADR-0039](adr/0039-an-external-wallet-builds-and-signs-every-transaction.md), [ADR-0066](adr/0066-record-the-signed-payout-transaction-before-it-is-broadcast.md), and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
