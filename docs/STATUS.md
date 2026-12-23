# Status

The scaffold, the first domain-modeling slice, and the stack decision are done. Specify is done. Source of truth is GitHub: https://github.com/bitcoinbuddyhq/bitcoin-buddy-core. Default development environment is Cursor Cloud against that repo.

Project check, setup, and layout: [`tests/README.md`](../tests/README.md).

**Next:** `verifiable-build`: Build the BB binary for Termux, `aarch64-linux-android`, in a Docker image pinned by digest, so a second build of the same commit on another machine gives the same SHA-256. The on-device check installs that build. See [ADR-0079](adr/0079-publish-a-termux-binary-anyone-can-rebuild.md). The slice procedure is the development loop in [`AGENTS.md`](../AGENTS.md).
