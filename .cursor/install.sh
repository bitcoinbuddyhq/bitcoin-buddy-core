#!/usr/bin/env bash
# Cloud Agent bootstrap. Idempotent: safe to rerun on a cached or partially prepared checkout.
set -euo pipefail

# The default image ships python3 without ensurepip, so `python3 -m venv` fails cold.
if ! python3 -c 'import ensurepip' 2>/dev/null; then
  sudo apt-get update -qq
  sudo apt-get install -y -qq python3-venv
fi

python3 -m venv .venv
.venv/bin/pip install --quiet -e ".[dev]"
