#!/usr/bin/env bash
# Cloud Agent bootstrap. Idempotent: safe to rerun on a cached or partially prepared checkout.
set -euo pipefail

# Git identity is part of bootstrap so Cloud install stays one command.
bash scripts/apply-git-identity.sh

export RUSTUP_HOME=/usr/local/rustup
export CARGO_HOME=/usr/local/cargo
export PATH="$CARGO_HOME/bin:$PATH"

if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
  sudo mkdir -p "$RUSTUP_HOME" "$CARGO_HOME"
  sudo chown -R "$(id -u):$(id -g)" "$RUSTUP_HOME" "$CARGO_HOME"
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs \
    | sh -s -- -y --no-modify-path --default-toolchain none --profile minimal
fi

# rustup proxies need RUSTUP_HOME. A login shell does not source rustup's rc snippet,
# so these wrappers put the toolchain on the default PATH.
install_wrapper() {
  local name="$1"
  sudo tee "/usr/local/bin/$name" >/dev/null <<EOF
#!/bin/sh
export RUSTUP_HOME=/usr/local/rustup
export CARGO_HOME=/usr/local/cargo
export PATH="\$CARGO_HOME/bin:\$PATH"
exec "\$CARGO_HOME/bin/$name" "\$@"
EOF
  sudo chmod 755 "/usr/local/bin/$name"
}

for bin in rustup cargo rustc rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver; do
  if [[ -x "$CARGO_HOME/bin/$bin" ]]; then
    install_wrapper "$bin"
  fi
done

if ! command -v cc >/dev/null 2>&1; then
  sudo apt-get update -qq
  sudo apt-get install -y -qq build-essential pkg-config
fi

# rust-toolchain.toml selects the compiler, rustfmt, and clippy.
rustup show
cargo fetch --locked
cargo build --locked --workspace --all-targets
