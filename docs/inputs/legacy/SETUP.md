# Bitcoin Buddy — Android Setup (Termux)

> P2 operator guide for running Bitcoin Buddy on an Android phone.  
> Companion: [`Architecture.md`](Architecture.md) · [`Idea.md`](Idea.md)

This documents the setup path we validated on Termux + Debian proot + signal-cli.

> **Signal ToS & rate limits:** [`docs/signal.md`](signal.md)

> **Local dev (no Signal):** [`docs/dev-terminal.md`](docs/dev-terminal.md) — multi-terminal hub for testing P1/P2 flows on your laptop.

---

## What you need

| Component | Purpose |
|-----------|---------|
| **Termux** | Python bot runtime |
| **Debian (proot-distro)** | Java + signal-cli (linked Signal device) |
| **Signal app** | Primary device; scan QR to link signal-cli |
| **Bitcoin Buddy code** | In `~/bitcoin-buddy` (Termux home — not Downloads) |

---

## Architecture on the phone

```
Signal app (primary)
       ↕
signal-cli daemon  ← Debian proot, TCP 127.0.0.1:7583
       ↕
Bitcoin Buddy bot      ← Termux Python (~/bitcoin-buddy)
       ↕
SQLite             ← $PREFIX/var/lib/bitcoin-buddy/
```

- **No server** — everything runs on the phone.
- **No pydantic / bolt11** on Termux (Rust/native builds fail); config uses stdlib only.
- **Bitcoin** — Buyers paste a mainnet address. P2 pays it manually (`paid <id>`), or enables the Electrum plugin and batches payouts ([`docs/electrum.md`](electrum.md)). Lightning invoices are not accepted. No phoenixd.

---

## 1. Copy project to the phone

`adb` cannot write directly to `/data/data/com.termux/`. Use shared storage, then copy to home.

**On Mac** (example):

```bash
cd /path/to/bitcoin-buddy
git archive --format=zip --prefix=bitcoin-buddy/ -o bitcoin-buddy.zip HEAD
# Send bitcoin-buddy.zip to phone via Signal, save to Downloads
```

**In Termux:**

```bash
termux-setup-storage
cp -r ~/storage/shared/Download/bitcoin-buddy ~/bitcoin-buddy
cd ~/bitcoin-buddy
```

> **Do not** run Python venv from `/storage/emulated/0/...` — symlinks fail. Always use `~/bitcoin-buddy`.

---

## 2. Python environment

```bash
cd ~/bitcoin-buddy
python -m venv .venv
source .venv/bin/activate
pip install -U pip wheel setuptools
pip install -r requirements.txt   # httpx, aiosqlite, tzdata
```

Import without editable install:

```bash
export PYTHONPATH="$HOME/bitcoin-buddy/src:$PYTHONPATH"
python -c "import bitcoin-buddy; print(bitcoin_buddy.__version__)"
# 0.3.0
```

`run_bot.sh` sets `PYTHONPATH` automatically.

### Termux pitfalls we hit

| Problem | Fix |
|---------|-----|
| `Permission denied` creating `.venv` on SD card | Move project to `~/bitcoin-buddy` |
| `pip install -e .` stuck on backend deps | Skip it; use `PYTHONPATH=src` |
| `pydantic-core` / maturin / `ANDROID_API_LEVEL` | Removed pydantic; settings use stdlib `dataclass` + `tomllib` |
| `bolt11` / coincurve build failures | Removed; invoice decode is a stub for now |

---

## 3. Configuration

```bash
cp config/settings.example.toml config/settings.toml
nano config/settings.toml
```

Example:

```toml
operator_phone = "+910000000000"
signal_cli_account = "+910000000000"
signal_cli_socket = "tcp://127.0.0.1:7583"
signal_cli_bin = "/root/signal-cli-0.14.5/bin/signal-cli"

data_dir = "/data/data/com.termux/files/usr/var/lib/bitcoin-buddy"
fiat_currency = "INR"
fiat_symbol = "₹"

inventory_low_threshold_sats = 500_000
oracle_stale_minutes = 15
```

---

## 4. signal-cli (Debian proot)

Use **signal-cli 0.14.5** or newer. Versions before 0.14.5 drop incoming messages with
`getServerGuid(...) must not be null` after a Signal server change (June 2026).
See [signal-cli #2059](https://github.com/AsamK/signal-cli/issues/2059).

### Which download? (ARM phone vs x86)

Most Android phones are **aarch64**. signal-cli release assets are confusing:

| Asset | Works on ARM Termux? | Notes |
|-------|----------------------|-------|
| `signal-cli-*-Linux-native.tar.gz` | **No** | amd64 GraalVM binary → `cannot execute: required file not found` |
| `signal-cli-*.tar.gz` (JRE) | **Yes, after patch** | Needs ARM `libsignal_jni.so` injected into the jar (below) |
| `Linux-native_arm64` (old docs) | **No** | Asset removed; URL 404s on current releases |

**x86_64** Termux/emulator: you can use `signal-cli-0.14.5-Linux-native.tar.gz` directly
(install the extracted `signal-cli` binary to `/root/.local/bin/signal-cli`) and skip the
lib injection step.

### Install on aarch64 (validated Jul 2026)

Run in Termux — downloads happen **inside Debian proot**, not on your laptop:

```bash
proot-distro login debian -- bash -lc '
  set -euo pipefail
  apt-get update -qq
  apt-get install -y -qq openjdk-21-jre-headless wget zip ca-certificates curl

  cd /root
  wget https://github.com/AsamK/signal-cli/releases/download/v0.14.5/signal-cli-0.14.5.tar.gz
  tar -xzf signal-cli-0.14.5.tar.gz

  SCDIR=/root/signal-cli-0.14.5
  JAR=$(ls "$SCDIR"/lib/libsignal-client-*.jar)
  VER=$(basename "$JAR" .jar | sed "s/libsignal-client-//")
  echo "libsignal-client version: $VER"

  LIBTAR="libsignal_jni.so-v${VER}-aarch64-unknown-linux-gnu.tar.gz"
  wget "https://github.com/exquo/signal-libs-build/releases/download/libsignal_v${VER}/${LIBTAR}"
  tar -xzf "$LIBTAR"

  zip -d "$JAR" "*signal_jni*" 2>/dev/null || true
  zip -uj "$JAR" libsignal_jni.so

  "$SCDIR/bin/signal-cli" --version
'
```

Expected: `signal-cli 0.14.5`. Then set in `config/settings.toml`:

```toml
signal_cli_bin = "/root/signal-cli-0.14.5/bin/signal-cli"
```

Upgrading signal-cli does **not** require re-linking — account data stays in
`/root/.local/share/signal-cli/`.

Native-library details: [signal-cli wiki — Provide native lib for libsignal](https://github.com/AsamK/signal-cli/wiki/Provide-native-lib-for-libsignal).

### Link Signal (one time)

Signal app → **Settings → Linked devices → Link new device**, then:

```bash
cd ~/bitcoin-buddy
./scripts/link_signal.sh +910000000000
```

Scan the QR. Confirm (0.14.5 may print `Command only works in multi-account mode` for
`listAccounts` — that is normal; use `listDevices` instead):

```bash
proot-distro login debian -- bash -lc '
  /root/signal-cli-0.14.5/bin/signal-cli -a +910000000000 listDevices
'
```

### Start daemon (Session 1 — keep running)

**signal-cli 0.14+** requires `host:port`, not port alone:

```bash
proot-distro login debian -- bash -lc '
  /root/signal-cli-0.14.5/bin/signal-cli -a +910000000000 daemon --tcp 127.0.0.1:7583 --receive-mode on-connection
'
```

Or with project script (reads `signal_cli_bin` from `settings.toml`):

```bash
~/bitcoin-buddy/scripts/start.sh          # daemon + bot together
# or daemon only:
~/bitcoin-buddy/scripts/signal_cli_daemon.sh start
```

Expected log:

```
INFO  DaemonCommand - Starting daemon in single-account mode for +910000000000
```

### Test send (while daemon runs)

Do **not** run a second `signal-cli send` CLI — config is locked by the daemon. Use JSON-RPC:

```bash
pkg install netcat-openbsd
printf '%s\n' '{"jsonrpc":"2.0","method":"send","params":{"recipient":["+91XXXXXXXXXX"],"message":"hello"},"id":1}' \
  | nc 127.0.0.1 7583
```

If you see `Config file is in use by another instance, waiting...` on a CLI `send`, the daemon is running correctly.

---

## 5. Start Bitcoin Buddy bot (Session 2)

```bash
cd ~/bitcoin-buddy
source .venv/bin/activate
export PYTHONPATH="$HOME/bitcoin-buddy/src:$PYTHONPATH"
python -m bitcoin_buddy.main
```

Expected log:

```
INFO  signal-cli adapter ready (tcp://127.0.0.1:7583)
INFO  Bitcoin Buddy running (operator=+910000000000)
```

Or:

```bash
~/bitcoin-buddy/scripts/run_bot.sh
```

Combined helper (daemon + bot):

```bash
~/bitcoin-buddy/scripts/start.sh
```

---

## 6. Keep running

```bash
# Battery: Android Settings → Apps → Termux → Unrestricted

# Background (logs under Termux $PREFIX, not ~/home)
mkdir -p $PREFIX/var/lib/bitcoin-buddy/logs
nohup ~/bitcoin-buddy/scripts/signal_cli_daemon.sh start >> $PREFIX/var/lib/bitcoin-buddy/logs/signal-cli.log 2>&1 &
sleep 3
nohup ~/bitcoin-buddy/scripts/run_bot.sh >> $PREFIX/var/lib/bitcoin-buddy/logs/bitcoin-buddy.log 2>&1 &

# Tail daemon log
tail -f $PREFIX/var/lib/bitcoin-buddy/logs/signal-cli.log
```

**termux-boot:** see [`scripts/install.sh`](scripts/install.sh) — writes `~/.termux/boot/bitcoin-buddy`.

---

## 7. Current status (what works vs next)

| Done | Not yet |
|------|---------|
| Code on phone in `~/bitcoin-buddy` | Full buy flow (quote → invoice → fiat) |
| Python venv + import | Oracle price feed |
| `config/settings.toml` | Inventory tracking |
| signal-cli linked + daemon | Trade confirm / paid commands |
| Bot process starts | SIP scheduling |
| **P1 main menu** (Signal replies) | Purchase history data |
| **P2 main menu + status + whitelist** | Accounting / CSV export |
| SQLite sessions + contacts | Commission payout |

### Try it

1. Start with `~/bitcoin-buddy/scripts/start.sh` (or daemon + bot in two sessions — see §5).
2. **P2 (operator):** Signal → **Note to Self** → send `menu`.
3. **P2 whitelist** (from Note to Self or any P2 session):
   ```
   whitelist +919876543210 3
   ```
4. **P1 (friend's phone):** they message **`+910000000000`** (normal 1:1 chat) → welcome + main menu.

Termux should show after `menu` in Note to Self:

```text
INFO signal receive <- +910000000000: menu
INFO signal send -> +910000000000: ...
```

**Milestone reached:** Signal messages flow in and out; IVR menus respond.  
**Next implementation step:** buy flow (oracle + quote + invoice validation).

---

## Quick reference

```bash
# All-in-one (daemon + bot)
bash ~/bitcoin-buddy/scripts/start.sh

# Session 1 — daemon only
proot-distro login debian -- bash -lc \
  '/root/signal-cli-0.14.5/bin/signal-cli -a +910000000000 daemon --tcp 127.0.0.1:7583 --receive-mode on-connection'

# Session 2 — bot only (daemon must already be running)
bash ~/bitcoin-buddy/scripts/run_bot.sh

# Logs
tail -f $PREFIX/var/lib/bitcoin-buddy/logs/signal-cli.log
```

---

## Troubleshooting

| Symptom | Cause | Fix |
|---------|-------|-----|
| `tar: Permission denied` on venv | Project on `/storage/...` | `cp -r` to `~/bitcoin-buddy` |
| `No module named 'bitcoin-buddy'` | Package not installed | `export PYTHONPATH="$HOME/bitcoin-buddy/src:$PYTHONPATH"` |
| `pip` / pydantic Rust error | pydantic-core needs compile | Use current code (no pydantic) |
| `signal-cli: command not found` | Not in proot PATH | Set `signal_cli_bin` in `settings.toml` |
| `Invalid tcp bind address: 7583` | signal-cli 0.14+ | Use `127.0.0.1:7583` |
| `Config file is in use` | Daemon already running | Use JSON-RPC or stop daemon first |
| `cannot execute: required file not found` | Used `Linux-native.tar.gz` on ARM | Use JRE `.tar.gz` + ARM lib inject (§4) |
| `Missing required native library dependency: libsignal-client` | JRE build on aarch64 without ARM lib | Inject `libsignal_jni.so` (§4) |
| `curl: 404` for `Linux-native_arm64` | Asset no longer published | Use §4 install (0.14.5 JRE + exquo lib) |
| `getServerGuid(...) must not be null` in daemon log | signal-cli older than 0.14.5 | Upgrade to 0.14.5 (§4); no re-link needed |
| No `signal receive <-` in bot log | Daemon not forwarding envelopes | Check daemon log; restart after upgrade |
| Log file not found at `~/var/lib/bitcoin-buddy/...` | Wrong path | Use `$PREFIX/var/lib/bitcoin-buddy/logs/` |
| **No reply in Note to Self** | Old bot and/or old signal-cli | Update Bitcoin Buddy + signal-cli 0.14.5 (§4, §8) |

Note to Self works for **P2** with current Bitcoin Buddy code and signal-cli 0.14.5+. Friend numbers still need whitelisting for **P1**.

---

## 8. Note to Self (P2) and whitelisting (P1)

### Why Note to Self failed before

Two separate issues were fixed:

1. **Bitcoin Buddy** — Note to Self arrives as **`syncMessage.sentMessage`**, not `dataMessage`.
   Bitcoin Buddy parses that path in `client.py`.
2. **signal-cli** — versions before **0.14.5** dropped sealed-sender envelopes with
   `getServerGuid(...) must not be null`. Upgrade per §4.

| Sender | What happens |
|--------|----------------|
| **Note to Self** (`+910000000000` → self) | P2 menu + commands |
| **Other number, not whitelisted** | Silently ignored (no reply) |
| **Whitelisted number** | P1 buyer menu |

### Test P2 in Note to Self

1. signal-cli **0.14.5** installed (§4) with `signal_cli_bin` set in `settings.toml`
2. `bash ~/bitcoin-buddy/scripts/start.sh`
3. Signal → **Note to Self** → send `menu`

Termux should show:

```text
INFO signal receive <- +910000000000: menu
INFO signal send -> +910000000000: ...
```

Alternative if the Signal app UI is flaky: `./scripts/p2_cmd.sh menu` (JSON-RPC inject).

### Whitelist a friend (Termux)

```bash
cd ~/bitcoin-buddy
./scripts/whitelist_contact.sh +919876543210 3
```

Then they message **`+910000000000`** (normal 1:1 chat, not Note to Self).

### Verify the pipeline

**A — Bot sees nothing** (Termux session 2, after sending from friend's phone):

```bash
# restart bot with debug logs
cd ~/bitcoin-buddy && source .venv/bin/activate
export PYTHONPATH="$HOME/bitcoin-buddy/src:$PYTHONPATH"
export BITCOIN_BUDDY_LOG_LEVEL=DEBUG
python -m bitcoin_buddy.main
```

Look for: `signal receive <- +91...: menu`

**B — Test send from Termux** (daemon must be running):

```bash
pkg install netcat-openbsd
printf '%s\n' '{"jsonrpc":"2.0","method":"send","params":{"account":"+910000000000","recipient":["+91FRIEND"],"message":"test from jsonrpc"},"id":1}' | nc 127.0.0.1 7583
```

Friend should receive `test from jsonrpc`. If yes, daemon send works; focus on receive.

**C — Start order**

1. signal-cli 0.14.5 daemon with `--receive-mode on-connection`
2. Bot (`Bitcoin Buddy running…`)
3. Send `menu` in Note to Self (or from a whitelisted friend's phone for P1)

**D — P2 without a second phone**

Use **Note to Self** (preferred) or `./scripts/p2_cmd.sh menu`.

---

*Last updated: July 2026 — validated on Termux aarch64 +910000000000 with signal-cli 0.14.5.*
