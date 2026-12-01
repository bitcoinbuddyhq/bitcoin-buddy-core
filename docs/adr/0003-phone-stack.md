# 0003 — Run BB on one phone

Each P2 instance stays on one Android phone with no BB server. A hosted or container runtime, lock files, package-only Electrum, remote wallet RPC, and automated Lightning add moving parts the phone PoC already proved unnecessary. Persistence is one local SQLite file in WAL mode, spot comes from an HTTP price oracle, the phone process is a Rust binary, and the loop runs on tokio, because a database server, a bundled exchange, or another runtime would be one more moving part.

BB reaches Signal through signal-cli ([messaging](../spec/messaging.md)). [presage](https://github.com/whisperfish/presage) is a Rust library that links as a secondary device, sends attachments, reads sent transcripts, which carry Note to Self, and tracks a chat's disappearing-message timer, so BB could hold its Signal client in its own process, with no Java and no Debian proot. BB keeps signal-cli because it is the more mature client. As of November 2026, signal-cli ships a release about once a month, 25 since January 2025, and more systems run it: [signal-cli-rest-api](https://github.com/bbernhard/signal-cli-rest-api), which wraps signal-cli, has over 1M Docker pulls, and Home Assistant's Signal notifications go through it. presage's main branch is active, but its last release, 0.7.0, is from May 2025. The bot, the fake signal-cli, and the messaging seams are also built on signal-cli's JSON-RPC.

## Considered options for Signal

- presage inside the BB binary. It has many active contributors, where signal-cli's releases come from one maintainer. With no release since 0.7.0 and no crates.io package, BB would pin a git commit and take Signal's server changes from presage's main branch. It is AGPL-3.0-only, so BB would ship under the AGPL. BB would replace the signal-cli adapter, the fake signal-cli, and the messaging seams.
- Signal's own Android code in an APK, as Molly does by forking Signal's app. BB would add a Kotlin layer to link, receive, and send, with the same licence and upkeep costs.
- signal-cli inside an APK. signal-cli targets Java 25, its README names no Android support, and the one Android fork found stops at v0.6.0.
