# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is Origin: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `backup-schedule`: A backup falls due one hour after a change and seven days after the latest one, a rejected backup goes again in an hour, and a due backup goes at once after a restart. Specified in [`backup.md`](spec/backup.md), [`messaging.md`](spec/messaging.md), and [`clock.md`](spec/clock.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
