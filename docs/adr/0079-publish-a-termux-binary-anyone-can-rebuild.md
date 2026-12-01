# Publish one Termux binary that anyone can rebuild

P2 installs a published BB binary rather than building BB on the phone, so anyone who rebuilds the tagged commit must get the same SHA-256. BB is built for `aarch64-linux-android` and runs natively in Termux, reaching signal-cli in the Debian proot over loopback, because only signal-cli needs Java and Debian, and BB then does not depend on the proot's setup. The build runs in a linux/amd64 Docker image pinned by digest, with the Rust toolchain, the Android NDK, and its API level pinned. The C compiler that builds SQLite also changes the binary, and the NDK's Linux tools are x86_64 only.

## Considered options

- A static musl binary in the proot. It needs no NDK.
- Nix or Guix, which pin the compiler down to its sources. Nix needs a Linux builder on macOS, and Guix runs only on Linux.
