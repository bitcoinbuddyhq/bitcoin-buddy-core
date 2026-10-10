# Bitcoin Buddy — Technical Architecture

> Companion docs: [`Idea.md`](Idea.md) (product) · [`Functional.md`](Functional.md) (IVR flows) · [`docs/electrum.md`](electrum.md) (optional wallet)
>
> App **0.5.3**, DB schema **0.2.9** (October 2026). This file describes the running process. Menu copy lives in `src/bitcoin_buddy/ivr/templates.py`.

Each operator runs **one Bitcoin Buddy instance** on their Android phone — no central server. Signal is the UI; Python is the bot; **signal-cli** handles messaging. Buyers paste a **mainnet on-chain address**. The operator pays that address manually, or (Electrum plugin on) queues it for a local Electrum batch. Lightning invoices are rejected for now.

---

## Index

1. [Design goals](#1-design-goals)
2. [Runtime topology (Android)](#2-runtime-topology-android)
3. [Architecture style](#3-architecture-style)
4. [System context](#4-system-context)
5. [Process model](#5-process-model)
6. [Module layout](#6-module-layout)
7. [Layer responsibilities](#7-layer-responsibilities)
8. [Ports & adapters](#8-ports--adapters)
9. [Core domain services](#9-core-domain-services)
10. [Message & state flow](#10-message--state-flow)
11. [Persistence](#11-persistence)
12. [Background jobs](#12-background-jobs)
13. [External integrations](#13-external-integrations)
14. [Configuration & secrets](#14-configuration--secrets)
15. [Deployment & operations](#15-deployment--operations)
16. [Security](#16-security)
17. [Decision log](#17-decision-log)
18. [Open items](#18-open-items)

---

## 1. Design goals

| Goal | Approach |
| --- | --- |
| Runs 24×7 on a phone | Single long-lived asyncio process |
| No Bitcoin Buddy server | All state local to the operator's device |
| Testable pricing and inventory rules | Pure functions in `domain/services` |
| Swap Signal later | `MessagingPort` + signal-cli adapter; dev hub uses a TCP fake |
| PoC-aligned | **Termux + Debian proot + signal-cli** |

Non-goals: multi-instance clustering, web dashboard, NLP, automated fiat detection, automated Lightning pay.

---

## 2. Runtime topology (Android)

```
┌─────────────────────────────────────────────────────────────┐
│  Android phone                                              │
│  Termux                                                     │
│   • Python 3.11+ venv  ← Bitcoin Buddy                          │
│   • SQLite in $PREFIX/var/lib/bitcoin-buddy/                    │
│   • optional Electrum daemon (JSON-RPC, plugin off by default) │
│  Debian proot                                               │
│   • OpenJDK + signal-cli (linked device)                    │
│  Signal app (primary device)                                │
└─────────────────────────────────────────────────────────────┘
```

- **signal-cli** needs Java. It runs in proot; the bot runs in Termux and talks JSON-RPC on `tcp://127.0.0.1:7583`.
- **Electrum** is a separate Termux daemon. Bitcoin Buddy never embeds a wallet. See [`docs/electrum.md`](electrum.md).
- Phone constraints: `termux-wake-lock`, SQLite WAL, one asyncio loop. Durable timers live in `scheduled_jobs` and are replayed on startup.

---

## 3. Architecture style

Hexagonal **where it stays cheap**: domain services have no I/O. IVR handlers are the orchestration layer — they call repositories and domain services directly. A few flows are extracted (`MarkTradePaid`, fiat expiry, on-chain batch). There is no `Lightning` port.

```
Signal / dev TCP
    → MessagingPort
    → MessageDispatcher (operator phone vs whitelist)
    → P1Handler / P2Handler (IVR mixins)
         → domain services (pricing, inventory, settlement, …)
         → SQLite repositories
    → outbound queue → MessagingPort
```

`domain` does not import `infrastructure` or `ivr`. Handlers do.

---

## 4. System context

```mermaid
flowchart LR
  P1[Buyer via Signal]
  P2[Operator via Signal]
  Bot[Bitcoin Buddy Python]
  SC[signal-cli]
  OR[CoinDCX BTCINR]
  EL[Electrum daemon optional]
  DB[(SQLite)]

  P1 --> SC
  P2 --> SC
  SC <--> Bot
  Bot --> OR
  Bot --> EL
  Bot --> DB
```

| Actor | Interface |
| --- | --- |
| Buyer | Signal text. Wake word `trade`. Live menu: buy, history, price, FAQ |
| Operator | Same channel, menu-first, plus typed shortcuts |
| signal-cli | JSON-RPC receive, send, attachments |
| Oracle | CoinDCX `BTCINR` last price. INR only. Stale after 65 minutes |
| Electrum | Opt-in. Balance, receive address, batch pay, withdraw |
| SQLite | Single file under `data_dir` |

---

## 5. Process model

One asyncio loop in `bitcoin_buddy.main`, wired by `bootstrap/wiring.py`:

| Task | Responsibility |
| --- | --- |
| Ingest | `messaging.receive()` → chat log → `MessageDispatcher` |
| Outbound | Single queue so sends do not overlap |
| Scheduler | Poll `scheduled_jobs` (default every 30s); run due jobs on startup |
| Paced sends | Broadcast offers leave on a delay so Signal is not burst at once |

Startup: load TOML config, open SQLite and migrate, refresh the oracle, connect signal-cli, restore due jobs, schedule the next oracle refresh and the Tuesday on-chain reminder. Shutdown cancels tasks and disconnects messaging.

Local tests do not need Signal. `bitcoin_buddy.dev.hub` speaks the same dispatcher over TCP (`config/settings.dev.toml`).

---

## 6. Module layout

```
src/bitcoin_buddy/
├── main.py                 # asyncio entry
├── config/settings.py      # stdlib TOML + BITCOIN_BUDDY_* env
├── domain/
│   ├── models/             # Trade, Contact, SIP, states
│   └── services/           # pricing, inventory, settlement, broadcast, SIP, reports
├── application/
│   ├── dispatcher.py
│   ├── ports/              # messaging, oracle, electrum, invoice decoder
│   ├── job_handlers.py     # fiat expiry, SIP, broadcast expiry, on-chain reminder
│   ├── services/           # fiat expiry, on-chain batch
│   ├── use_cases/          # mark_trade_paid
│   └── chat_log.py         # pseudonymous chat analytics
├── ivr/
│   ├── templates.py        # message copy
│   ├── p1/                 # buy, history, price, FAQ (SIP code present; menu disabled)
│   └── p2/                 # pending, inventory, friends, reports, misc, wallet
├── infrastructure/
│   ├── signal_cli/
│   ├── electrum/
│   ├── oracle/http_oracle.py
│   ├── bolt11/             # decoder kept; buy flow does not accept invoices yet
│   └── persistence/        # schema.sql + migrate() in database.py
├── bootstrap/wiring.py
└── dev/                    # hub, client, simulated clock
```

Tests: `tests/unit/`, `tests/e2e/` (dev hub TCP), `tests/stress/`.

---

## 7. Layer responsibilities

### 7.1 Domain

Quote math, FIFO reserve/release, lot floor and breakeven lock, referral commission, broadcast window, SIP schedule, on-chain vs Lightning address classification. No asyncio, HTTP, or SQL.

### 7.2 Application

Dispatcher, job scheduler, oracle refresh, chat log, buyer notifications, on-chain batch builder. Returns `HandlerResult` (replies, operator alerts, paced sends).

### 7.3 IVR

Parses menu digits and free text, holds conversation state, and calls repositories. It is not a pure presentation layer.

### 7.4 Infrastructure

| Adapter | Port | Notes |
| --- | --- | --- |
| `SignalCliClient` | `MessagingPort` | JSON-RPC; dev hub swaps in `DevMessagingAdapter` |
| `HttpOracle` | spot fetch | CoinDCX BTCINR |
| `ElectrumRpcClient` | `ElectrumPort` | Used only when `config.electrum_enabled` |
| `Bolt11Decoder` | `InvoiceDecoderPort` | Present; live buy path rejects `lnbc…` |
| SQLite repos | — | One connection, WAL, `unit_of_work` for trade mutations |

---

## 8. Ports & adapters

### 8.1 MessagingPort

Receive an async stream of inbound messages. Send text or an attachment. Inbound fields include sender, body, timestamp, and an optional attachment path. Group chats are not a product surface.

### 8.2 Invoice / destination

Buyers paste a mainnet address (`1…`, `3…`, `bc1…`, or a `bitcoin:` link). `btc_destination` checks it. A Lightning invoice gets the “not accepted yet” reply. The BOLT11 amount check remains in the invoice mixin and is not on the live path.

Custodial friends (`contacts.p2_custody`) skip this step. After fiat confirm the trade completes in the operator’s custody. No address, no Electrum output.

### 8.3 Settlement

After the operator confirms fiat:

| Case | What happens |
| --- | --- |
| On-chain address, Electrum **on** | Trade → `awaiting_onchain_batch`. Operator runs the batch from menu 8 or Wallet |
| On-chain address, Electrum **off** | Operator pays outside the bot and sends `paid <id>` |
| Operator custody | Trade completes on fiat confirm. Sats stay reserved to that friend |
| Lightning invoice | Not accepted on the buy path |

Tuesday 09:00 Asia/Kolkata the scheduler reminds the operator if the on-chain queue is non-empty. Referral commission is **accrued** on complete. There is no in-bot payout menu.

### 8.4 Oracle

`HttpOracle.fetch_spot` reads CoinDCX ticker market `BTCINR`. Anything other than INR raises. Default stale window is **65 minutes** (`oracle_stale_minutes`). Refresh is throttled to **5 minutes**. A stale oracle blocks new quotes.

### 8.5 Repositories

`Contact`, `Session`, `Trade`, `Inventory`, `Commission`, `Sip`, `Config`, `ChatMessage`, `ScheduledJob`. Schema changes are version stamps inside `database.migrate()`, not a separate migrations package. Latest stamp: **0.2.9**.

---

## 9. Core domain services

| Module | Role |
| --- | --- |
| `pricing` | Spot quote, premium bands, 1% floor, tier hints, broadcast base |
| `inventory` | FIFO reserve, release, consume, floor gate |
| `lot_recovery` | Breakeven lock and profit-stack sats |
| `settlement` | Premium fiat and referrer split |
| `broadcast` | Two-hour FCFS lock at lot base |
| `sip` | Weekly / monthly / quarterly slots; daily prepaid funding |
| `btc_destination` | Mainnet address vs Lightning invoice |
| `onchain_schedule` | Next Tuesday reminder |
| `reports` | P&L and volume for a period |
| `trade_state` | Status guards |

---

## 10. Message & state flow

Role detection:

1. Sender equals `operator_phone` → P2 handler.
2. Else active whitelist contact → P1 handler.
3. Else deactivated contact gets one rejection line. Unknown senders are ignored.

Buyer session is inactive until `trade`. Operator session is menu-first. One session row per phone. Trade mutations use a SQLite transaction.

P1 menu items **2, 3, and 5** (sell, SIP, refer) reply “coming soon”. SIP schedules are created by the operator under Manage friends. The P1 installment and daily-buy code still runs when a SIP is due.

---

## 11. Persistence

| Decision | Choice |
| --- | --- |
| Engine | SQLite WAL |
| Path | `{data_dir}/bitcoin-buddy.db` |
| Baseline | `infrastructure/persistence/schema.sql` (0.1.0) |
| Upgrades | `migrate()` stamps through **0.2.9** |

| Table | Purpose |
| --- | --- |
| `config` | Oracle snapshot, Electrum on/off, commission default, operator settings |
| `contacts` | Whitelist, premium, referrer, custody flag, default trade amount |
| `sessions` | State + JSON context |
| `inventory_lots` | FIFO lots, broadcast lock, breakeven, profit stack |
| `inventory_reservations` | Open trade allocations |
| `inventory_allocations` | Completed lot consumption |
| `trades` | Status, quote, destination (`bolt11` column stores the address), fees |
| `commissions` | Accrued referral rows |
| `sips` | Schedule, prepaid fiat, funding due |
| `external_sales` | Off-bot sales, including queued on-chain payouts |
| `scheduled_jobs` | Durable timers |
| `chat_messages` | Pseudonymous HMAC hashes and redacted bodies |
| `buyer_manual_purchases` | CSV history the buyer imports; does not change volume bands |

---

## 12. Background jobs

| Job | Action |
| --- | --- |
| `fiat_expiry` | 24h after quote confirm: cancel, release inventory, notify |
| `sip_due` | Start an installment, or a daily buy for a custodial friend |
| `sip_no_response` | 24h with no confirm: skip, notify both sides |
| `broadcast_expiry` | Release a broadcast lock after 24 hours |
| `oracle_refresh` | Pull CoinDCX; reschedule |
| `onchain_payout_reminder` | Tuesday reminder when the Electrum queue is non-empty |

Deadlines are written to `scheduled_jobs` before any in-memory wait.

---

## 13. External integrations

### 13.1 signal-cli

Linked-device automation is unofficial. Risk is accepted per operator. See [`docs/signal.md`](signal.md). Whitelist only — no messaging strangers.

### 13.2 Bitcoin

- Buyer destination is an on-chain address. The bot does not hold those keys.
- Electrum plugin (default **off**): deposit address when adding a lot, Wallet menu, batch payout of queued trades and external sales. RPC URL `auto` reads `~/.electrum/daemon`.
- With the plugin off, the operator pays from any wallet and marks the trade paid.

### 13.3 Oracle

Single source: CoinDCX BTCINR. No multi-source median.

---

## 14. Configuration & secrets

`config/settings.toml`, overridden by `BITCOIN_BUDDY_*`. Dev hub uses `config/settings.dev.toml` and `BITCOIN_BUDDY_DEV=1`.

| Key | Role |
| --- | --- |
| `operator_phone` | Who is P2 |
| `signal_cli_account` / `signal_cli_socket` | Linked account and JSON-RPC endpoint |
| `data_dir` | DB, logs, backups |
| `fiat_currency` / `fiat_symbol` | INR / ₹. Oracle refuses other currencies |
| `p2_fiat_id` | UPI or bank handle shown to buyers |
| `oracle_stale_minutes` | Default 65 |
| `inventory_low_threshold_sats` | Default 500_000 |
| `electrum_rpc_url` / user / password | `auto` or explicit HTTP |
| `onchain_payout_reminder_hour` / `_tz` | Default 9, `Asia/Kolkata` |

Electrum’s own wallet password stays in Electrum. Bitcoin Buddy does not store it.

---

## 15. Deployment & operations

Install and keep-alive: [`SETUP.md`](SETUP.md). Entry point: `bitcoin-buddy` (`python -m bitcoin_buddy.main`).

Logs: `{data_dir}/logs/`, level from `BITCOIN_BUDDY_LOG_LEVEL`. No remote telemetry.

Backups: Misc → Backups. SQLite online backup under `{data_dir}/backups/`, exportable to Note to Self. Electrum wallet files are separate (`~/.electrum`).

Misc also exports the pseudonymous chat analytics DB and can update signal-cli on device. Analytics export must not include the HMAC key or the full `bitcoin-buddy.db`.

---

## 16. Security

| Threat | Mitigation |
| --- | --- |
| Phone theft | Device encryption. Trade history is on the phone. Electrum seeds are Electrum’s problem and must be backed up separately |
| Rogue sender | Whitelist. Unknown numbers get silence |
| Bad destination | Mainnet address check before the fiat step. Lightning invoices rejected |
| Double-assigned sats | Transaction around reserve and consume |
| Electrum batch | Plugin is off until the operator turns it on. Disable is blocked while a payout is queued |
| Signal linked device | Same risk as any linked Signal client |

---

## 17. Decision log

| # | Question | Decision |
| --- | --- | --- |
| 1 | How BTC leaves | On-chain address. Electrum batch optional. Lightning pay not on the live path |
| 2 | Signal bridge | signal-cli JSON-RPC in proot |
| 3 | Oracle | CoinDCX BTCINR. Stale at 65 minutes |
| 4 | Runtime | Termux Python asyncio. Dev hub for tests |
| 5 | Volume bands | Sum of completed buys in 30 days, plus unspent daily-SIP prepaid |
| 6 | DB | SQLite WAL. Schema stamp 0.2.9 |
| 7 | Referrer payout | Accrue in `commissions`. Operator pays outside the bot |
| 8 | Low inventory | 500_000 sats, configurable |
| 9 | Custody | Per friend, set at whitelist. Daily SIP requires it |

---

## 18. Open items

| Item | Notes |
| --- | --- |
| Lightning invoices | Decoder and retry copy exist; buy flow rejects them |
| Buyer SIP / sell / refer menus | Marked “later” on the P1 menu. Operator can still set SIPs |
| Graduation and fiat redeem | Named in [`CONTEXT.md`](CONTEXT.md). Not implemented |
| Hindi / i18n | Templates only; no locale tables |
| signal-cli attachment reliability | CSV and backup export fall back to a file path in chat |

---

*High-level sync with the tree under `src/bitcoin_buddy/`, October 2026.*
