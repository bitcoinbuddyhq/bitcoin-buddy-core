# Electrum wallet (Termux) + Bitcoin Buddy P2 Wallet menu

Bitcoin Buddy’s P2 **Wallet** menu talks to a local **Electrum daemon** over JSON-RPC.  
Use this on the Android phone (Termux) next to Bitcoin Buddy — not the official Electrum Play Store APK (that app does not expose RPC).

Companion: [`docs/termux-setup.md`](termux-setup.md) · [`config/settings.example.toml`](config/settings.example.toml)

---

## Plugin (off by default)

Electrum is an **opt-in plugin**. With it off (the default):

- All payouts are **manual / external** (same as Lightning today: pay outside the bot, then `paid`)
- Main menu has **no** Wallet item and **no** on-chain batch badge
- Inventory add skips deposit addresses; external sales skip the Electrum queue rail

**When on:** Inventory add shows an unused Electrum address after the BTC amount (“Continue when ready” — no on-chain wait). If `getunusedaddress` fails, P2 sees the error and can Retry; the wizard does not skip to acquisition. The power command `inventory add` still creates the lot immediately and appends the address or the same error.

**Enable from Signal (P2):** `menu` → **6. Misc** → **5. Electrum: Off** → confirm **1. Enable**.

That sets a runtime flag in the DB (`config.electrum_enabled`). No Bitcoin Buddy restart needed. You still need `electrum_rpc_*` in settings so RPC works once the plugin is on.

**Disable:** Misc → **5. Electrum: On**. Blocked while any on-chain payouts are still queued (clear via batch or `paid <id>` first).

---

## What runs where

| Piece | Role |
| --- | --- |
| Electrum daemon (Termux) | Holds the wallet; JSON-RPC on localhost |
| Bitcoin Buddy bot | P2 menu → `getbalance` / `getunusedaddress` |
| Official Electrum Android APK | Separate GUI wallet — **no** API for Bitcoin Buddy |

```
P2 (Signal Note to Self)
       ↕
Bitcoin Buddy  →  HTTP JSON-RPC  →  electrum daemon (Termux)
```

---

## Install Electrum in Termux

Use **F-Droid Termux** (not the abandoned Play Store Termux).

```bash
pkg update && pkg upgrade
pkg install electrum
```

Check:

```bash
electrum version
electrum help
```

If Electrum complains about cryptography:

```bash
pkg install python-cryptography
```

Avoid `pip install cryptography` unless you must — it often fails on Termux.

Optional storage access (for backups outside Termux home):

```bash
termux-setup-storage
```

`pkg` is the supported install. Termux’s `electrum` package **lags electrum.org** (auto-updates are off in the Termux recipe). As of 2026-09, the site was **4.8.1** while `pkg` still shipped **4.7.1**. Bitcoin Buddy only needs the daemon JSON-RPC; 4.7.1 is enough. `pkg upgrade electrum` will not jump to a version Termux has not packaged.

Check what you have:

```bash
electrum version
```

---

## Newer than Termux `pkg` (upstream tarball)

Only if you need a release Termux has not packaged. Do **not** `pip install electrum` from PyPI, `pip install jnius`, or `pip install cryptography`.

Example below uses **4.8.1** — swap the version to match [electrum.org](https://electrum.org/).

### 1. Stop the old daemon and fetch the tarball

```bash
electrum stop
pkg install python-cryptography libsecp256k1 gnupg

wget https://download.electrum.org/4.8.1/Electrum-4.8.1.tar.gz
wget https://download.electrum.org/4.8.1/Electrum-4.8.1.tar.gz.asc
gpg --verify Electrum-4.8.1.tar.gz.asc

tar -xvf Electrum-4.8.1.tar.gz
mv Electrum-4.8.1 ~/electrum-4.8.1
chmod +x ~/electrum-4.8.1/run_electrum
```

Verify the GPG signature before extracting.

### 2. Put `electrum` on `PATH`

The tarball is not on `PATH` until you add a launcher. Put `~/bin` **ahead** of the old `pkg` binary:

```bash
mkdir -p ~/bin
cat > ~/bin/electrum << 'EOF'
#!/data/data/com.termux/files/usr/bin/sh
exec python "$HOME/electrum-4.8.1/run_electrum" "$@"
EOF
chmod +x ~/bin/electrum
```

In `~/.bashrc` (and `~/.zshrc` if you use zsh):

```bash
export PATH="$HOME/bin:$PATH"
```

Then:

```bash
source ~/.bashrc   # or ~/.zshrc
which electrum     # should be ~/bin/electrum
```

Uninstall the Termux package so 4.7.1 cannot win:

```bash
pkg uninstall electrum
```

Wallet data stays in `~/.electrum`; the new binary can use the same wallet.

### 3. Patch Android APK detection (`jnius`)

Termux sets `ANDROID_DATA`, so stock Electrum thinks it is the official APK and imports `jnius` (that module exists only in the APK):

```
ModuleNotFoundError: No module named 'jnius'
```

Apply the same patch Termux uses on its package (do **not** install `jnius`):

```bash
cd ~/electrum-4.8.1
find . -type f \( -name '*.py' -o -name 'run_electrum' \) -print0 \
  | xargs -0 grep -l "ANDROID_DATA" \
  | xargs sed -i "s/'ANDROID_DATA' in os.environ/False/g"
```

### 4. Point Electrum at Termux `libsecp256k1`

4.8.1 looks for a **versioned** `libsecp256k1.so.N` under `packages/electrum_ecc/`. Termux ships an unversioned `libsecp256k1.so`, so you get:

```
Error: Failed to load libsecp256k1.
```

Symlink the Termux library to the names it searches:

```bash
pkg install libsecp256k1
ls "$PREFIX/lib"/libsecp256k1*

ln -sf "$PREFIX/lib/libsecp256k1.so" \
  ~/electrum-4.8.1/packages/electrum_ecc/libsecp256k1.so
ln -sf "$PREFIX/lib/libsecp256k1.so" \
  ~/electrum-4.8.1/packages/electrum_ecc/libsecp256k1.so.0
ln -sf "$PREFIX/lib/libsecp256k1.so" \
  ~/electrum-4.8.1/packages/electrum_ecc/libsecp256k1.so.2
```

If Python deps are still missing:

```bash
pip install -r ~/electrum-4.8.1/contrib/requirements/requirements.txt
```

### 5. Confirm and start the daemon

```bash
electrum version          # 4.8.1
electrum daemon -d
electrum load_wallet
```

Bitcoin Buddy with `electrum_rpc_url = "auto"` still follows `~/.electrum/daemon`.

If later native wheels fail, go back to `pkg install electrum` (4.7.1) until Termux packages a newer release.

---

## Create or restore a wallet

```bash
electrum create
# or
electrum restore
```

Write the seed down offline. Do not paste it into chats.

Wallets live under `~/.electrum/wallets/` (default file is usually `default`). Unload, then delete one wallet:

```bash
electrum list_wallets
electrum close_wallet
electrum stop
rm ~/.electrum/wallets/default
```

Wiping **`~/.electrum`** resets wallets, config, RPC credentials, and the daemon lockfile. Stop first:

```bash
electrum stop
rm -rf ~/.electrum
```

Then `electrum create` (or `restore`), `electrum daemon -d`, `electrum load_wallet`. Coins stay on-chain; the seed still controls them. Bitcoin Buddy `electrum_rpc_url = "auto"` picks up the new socket and credentials.

Text UI (optional):

```bash
electrum --gui=text
```

---

## Run the daemon

On Termux/Linux, Electrum defaults to a **unix domain socket** (not TCP port 7777).  
`electrum getinfo` works via that socket even when nothing listens on `127.0.0.1:7777`.

```bash
electrum daemon -d
electrum load_wallet
electrum getinfo
electrum getbalance
```

Bitcoin Buddy should use `electrum_rpc_url = "auto"` so it reads `~/.electrum/daemon` and connects to the same socket. Credentials are taken from `~/.electrum/config` when user/password settings are empty.

Stop the daemon:

```bash
electrum stop
```

### Optional: force TCP (port 7777)

Only needed if you want HTTP on localhost instead of the unix socket:

```bash
electrum setconfig rpcport 7777
electrum stop
electrum daemon -d
electrum load_wallet
electrum getconfig rpcuser
electrum getconfig rpcpassword
```

Then set Bitcoin Buddy to `electrum_rpc_url = "http://127.0.0.1:7777"` plus user/password.

### Background service (if available)

Some Termux Electrum packages ship a service script:

```bash
sv-enable electrum
sv up electrum
```

Still run `electrum load_wallet` after the daemon is up (or automate that in your own start script).

---

## Bitcoin Buddy config

In production settings (e.g. `config/settings.toml` on the phone), prefer:

```toml
electrum_rpc_url = "auto"
electrum_rpc_user = ""
electrum_rpc_password = ""
```

`"auto"` follows Electrum’s lockfile (`~/.electrum/daemon`) — usually a unix socket on Termux.  
RPC auth is read from `~/.electrum/config` when user/password are left blank.

Other URL forms:

| `electrum_rpc_url` | Meaning |
| --- | --- |
| `auto` | Discover socket/port from Electrum lockfile |
| `unix:///path/to/daemon_rpc_socket` | Explicit unix socket |
| `http://127.0.0.1:7777` | TCP (requires `electrum setconfig rpcport 7777`) |

Env overrides:

```bash
export BITCOIN_BUDDY_ELECTRUM_RPC_URL=auto
```

Restart Bitcoin Buddy after changing config.

---

## P2 Wallet menu

Requires the Electrum plugin to be **enabled** (Misc → Electrum).

From Note to Self: `menu` → **7. Wallet**

| Digit | Action | Electrum RPC |
| --- | --- | --- |
| `1` | Get balance | `getbalance` |
| `2` | Receive (unused on-chain address) | `getunusedaddress` |
| `3` | On-chain payouts (batch queue) | — |
| `4` | Withdraw (address, amount, sat/vB fee) | `payto` + `broadcast` |
| `0` | Back to main menu | — |

Balance shows confirmed / unconfirmed BTC and sats; Lightning balance is shown when Electrum returns it.

Implementation:

| Path | Role |
| --- | --- |
| [`src/bitcoin_buddy/infrastructure/electrum/client.py`](src/bitcoin_buddy/infrastructure/electrum/client.py) | JSON-RPC client |
| [`src/bitcoin_buddy/ivr/p2/wallet.py`](src/bitcoin_buddy/ivr/p2/wallet.py) | P2 menu handlers |
| [`src/bitcoin_buddy/application/ports/electrum.py`](src/bitcoin_buddy/application/ports/electrum.py) | Port types |

---

## Lightning (daemon / CLI)

Electrum supports Lightning on the daemon. Bitcoin Buddy’s Wallet menu covers **balance**, **on-chain receive**, **batch payouts**, and **withdraw**. There is no `lnpay` / LN send from the bot.

CLI examples (same daemon):

```bash
electrum lnpay lnbc1...
electrum list_channels
```

Python / JSON-RPC can call the same methods (`lnpay`, etc.) if you extend the bot later.

---

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `pkg install electrum` fails | `pkg update && pkg upgrade`; try `termux-change-repo` |
| `pkg upgrade electrum` stays on 4.7.1 | Termux has not packaged the site’s newer release yet — see [Newer than Termux pkg](#newer-than-termux-pkg-upstream-tarball) |
| `No module named 'jnius'` on tarball | Termux sets `ANDROID_DATA`; patch as in step 3 above. Do not `pip install jnius` |
| `Failed to load libsecp256k1` on tarball | `pkg install libsecp256k1` and symlink into `packages/electrum_ecc/` (step 4) |
| Crypto / wheel errors | `pkg install python-cryptography` |
| P2: “Electrum plugin is off” | Misc → 5 → enable Electrum |
| P2: “Electrum RPC is not configured” | Set `electrum_rpc_url = "auto"` (or a URL) and restart Bitcoin Buddy |
| P2: Connection refused on `127.0.0.1:7777` | Electrum is on a unix socket — use `electrum_rpc_url = "auto"` (not TCP) |
| P2: lockfile not found | `electrum daemon -d` then `electrum load_wallet` |
| Wallet / auth errors | `electrum load_wallet`; or set rpcuser/rpcpassword to match `electrum getconfig` |
| Balance always wrong after restart | Daemon came up without a loaded wallet — load it again |

---

## Security notes

- Keep RPC on **localhost** only (`127.0.0.1`). Do not expose `rpcport` on the LAN or internet.
- Treat `rpcpassword` like a wallet key.
- Phone sleep can kill or suspend the daemon; use Termux wake locks / services if you need reliability.
- Prefer small test amounts when first wiring Bitcoin Buddy ↔ Electrum.
- Official Electrum Android APK previously had JSON-RPC disabled so other apps could not control the wallet — do not re-enable RPC carelessly on shared devices.

---

## Quick checklist

1. `pkg install electrum` (or the [upstream tarball](#newer-than-termux-pkg-upstream-tarball) if you need a newer version)
2. `electrum create` (or `restore`)
3. `electrum setconfig rpcport 7777`
4. `electrum daemon -d` → `electrum load_wallet`
5. Copy `rpcuser` / `rpcpassword` into Bitcoin Buddy settings
6. Restart Bitcoin Buddy → P2 `menu` → `6` → `5` (enable Electrum) → `7` → `1` / `2`
