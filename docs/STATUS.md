# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `backup`: Back up the database to the backup holder, encrypted to the backup key, and restore a backup on a phone. Desk and its Backups row land with it. Specified in [`backup.md`](spec/backup.md), [`menu.md`](spec/menu.md), [`messaging.md`](spec/messaging.md), [`clock.md`](spec/clock.md), and [`lot.md`](spec/lot.md). See [ADR-0065](adr/0065-send-backups-to-a-backup-holder.md) and [ADR-0067](adr/0067-a-restored-lot-pays-by-hand.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
