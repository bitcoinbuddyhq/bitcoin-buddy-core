# Bitcoin Buddy

> Working name. Not final.

Signal-native, friend-mediated bitcoin OTC. Growth is paid for by an automated single-level referral commission. P2 runs a 24x7 bot on their Android phone — no server — so normie friends (P1) buy bitcoin through Signal chat only — no trading apps, dashboards, or exchange accounts on P1's side. There is no Bitcoin Buddy company; each P2 runs their own instance.

- **This doc** — personas, scope, rules every trade must follow
- [`Functional.md`](Functional.md) — menus, copy, states
- [`Architecture.md`](Architecture.md) — technical architecture
- [`SETUP.md`](SETUP.md) — Android / Termux deployment
- [`roadmap.md`](roadmap.md) — post-MVP capabilities
- [§8](#8-open-questions) — open questions

## Index

1. [Problem & Vision](#1-problem--vision)
2. [Personas](#2-personas)
3. [User Flows](#3-user-flows)
4. [Pricing & Commission](#4-pricing--commission)
5. [Privacy & Trust](#5-privacy--trust)
6. [Scope & Constraints](#6-scope--constraints)
7. [Settlement](#7-settlement)
8. [Open Questions](#8-open-questions)
9. [Decision Log](#9-decision-log)
10. [Future](#10-future)
11. [Glossary](#11-glossary)

---

## 1. Problem & Vision

Orange-pillers already sell BTC to friends manually: source sats, charge a premium, send to their wallet, settle in local fiat on trust. That breaks down past a handful of friends — manual math, inventory, referrals, always-on availability.

Bitcoin Buddy automates it: one trusted P2, a small circle of P1 and their referrals (P1C). Buyers paste a mainnet Bitcoin address (or the operator holds the sats). Signal is the only UI. Bitcoin Buddy is a *bridge* between P1's social trust and bitcoin settlement — not a wallet, not a company-run service.

Not a centralized exchange, trustless P2P protocol, or company-run service. Not for strangers, high-volume OTC, or regulated MSB scale (§6.3). Self-custody friends keep their own keys. A friend can be marked custodial so P2 holds until a later exit that is not built yet ([`CONTEXT.md`](CONTEXT.md)).

---

## 2. Personas

### P2 — Operator

Bitcoin-knowledgeable individual with ~10–20 friends who trust them as their bitcoin person. Earns premium per trade; bears inventory and settlement risk.

Acquires BTC off-device and logs lots in the bot.[^inventory-acquisition] Runs Bitcoin Buddy on Signal. Confirms fiat manually, then pays the buyer's on-chain address — by hand, or via the optional Electrum batch — and marks `paid <id>`.[^manual-fiat][^manual-ln] A friend can instead be marked custodial: no address, sats stay with P2 after fiat confirm. Inventory, floor, P&L, commissions — in-bot ([`Functional.md`](Functional.md) §10).

**Out of role:** building software (Bitcoin Buddy provides that); trade math by hand; manual commission ledgers; being a counterparty to strangers.

### P1 — Buyer

Non-technical friend of P2. Signal, plus a wallet that can show a receive address unless P2 custodies for them. Live menu: buy, history, price, FAQ. Sell, SIP, and refer are still “coming soon” on that menu; P2 sets SIPs ([`Functional.md`](Functional.md) §3, §6).

### P1C — Referred

Same as P1 functionally — the "C" is only a relationship label. Introduced by P1 (Signal intro, contact share, etc.). **P2 confirms attribution with both P1 and P1C**, then whitelists with `referred_by = P1`. Trades pay referral commission to P1. Flow: [`Functional.md`](Functional.md) §8, §11.4.

---

## 3. User Flows

P1: menu IVR, no NLP.[^llm-chat] P2: power commands + operator menu ([`Functional.md`](Functional.md) §10). Onboarding, referral, SIP, commission payout: [`Functional.md`](Functional.md) §3–§9. Post-MVP: terse P1 shortcuts (e.g. `buy 5000`).[^power-user]

### Rules every trade must follow

- FIFO inventory reserved on quote confirm; released on cancel, fiat timeout, or P2 cancel.
- Reject quote if available sats (after reservations) cannot cover it.
- Price locked from P1 quote confirm through settlement; P2 absorbs drift during manual confirm — the premium has room for that.
- 1-day fiat window after quote confirm; else auto-cancel.
- Forward-only after fiat sent; issues handled socially.[^cancel-after-fiat]
- Manual P2 fiat confirm before LN pay.[^manual-fiat]
- After fiat confirm, P2 pays the on-chain address (manually or Electrum batch) and marks `paid <id>`. Custodial friends complete on confirm, with no send.[^manual-ln]
- Destination is a mainnet address. Lightning invoices are rejected. A bad address can be retried; payout failure asks for a new one ([`Functional.md`](Functional.md) §4.3).

---

## 4. Pricing & Commission

Numbers and formulas: [`Functional.md`](Functional.md) §2.

- Premium: per-buyer base (~1–5%) at onboarding; trailing 30-day volume discounts; 1% floor. **Tier is per buyer, not per circle** — referrers do not share or inherit each other's volume bands.
- Rate: P1 quotes always **spot + premium**; P2 bears inventory loss when cost > spot. **Broadcast sale** is the exception — offers use the lot acquisition price as base. Stale oracle → no new quotes. Amounts in local currency only.[^btc-denominated-input]
- Referral: default **50% of premium** to referring P1, from P2 margin — not added to buyer price.[^p2-pays-vs-p1c-pays] P2 may set a global default or per-referrer override ([`Functional.md`](Functional.md) §2.6, §10.1). Single-level only.[^multi-level] **P1C's own referrals do not pay commission upstream to the P1 who referred them.**
- Example (illustrative): P1C trades {fiat_symbol}5,000 at 5% → premium {fiat_symbol}250 → P2 keeps {fiat_symbol}125, referrer gets {fiat_symbol}125.
- Min and max trade size are in [`Functional.md`](Functional.md) §2.4. On-chain miner fees are the operator's, not a Bitcoin Buddy fee.

---

## 5. Privacy & Trust

| | Real-time detail | Monthly aggregates | Commission detail |
| --- | --- | --- | --- |
| P2 | All | Yes | Yes (payer) |
| P1 (referrer) | None of P1C's | Count + total | Yes (payee) |
| P1C | Own only | Own only | One-time consent |

P1 never sees P1C's per-trade detail.[^p1-trade-history-to-referrer]

**Trust topology:** P1 → P2 full trust (financial, identity, brief custody during settlement); P2 → P1 identity trust (fiat-first requires knowing the counterparty); P1 → P1C introduction trust only; P1C → P1 minimal (referral consent); everyone → Bitcoin Buddy code trusts P2 to run honest software.

Per-trade detail ~90 days by default, then wiped; aggregates kept longer for reconciliation. P1 may **opt in** to keep their own history beyond 90 days (cost basis, DCA tracking) — [`Functional.md`](Functional.md) §7.1. Signal E2E; LN off-chain; fiat via configured rail (traceable). P2 is a high-value privacy target (identity, fiat handle, BTC, frequency) and must harden their own environment.

Chat analytics (`chat_messages`) is stored pseudonymously: HMAC phone hashes for participants and name mentions (aliases like `Mike` map to the same phone hash), plus body redaction for phones, UPI/VPA, fiat refs, and invoices. Export via `scripts/export_chat_analytics.py` as a standalone SQLite DB — never ship the HMAC key or full `bitcoin-buddy.db` to the analytics service.

---

## 6. Scope & Constraints

One locale per P2 instance: currency, fiat rail, payment handle at setup. **Adding a new country or fiat rail means revisiting the entire fiat-leg design** — not a config toggle.

~10–20 P1s, ~2–3 referrals each → ~30–80 humans per instance. Dunbar-scale by design.[^arbitrary-scale]

P2 runs an unregistered MSB-equivalent in most jurisdictions. No regulatory cover; low-volume personal use only. P2 owns compliance risk.

**If P2 or the bot is offline, the circle is offline** — no in-product backup operator ([^backup-operator]); P2 arranges social/physical backup themselves.

Out of scope: web/mobile UI[^web-ui]; dispute machinery[^dispute-mechanism]; backup-operator handoff[^backup-operator]; KYC/tax tooling[^kyc-tax]; multi-currency/rail; multi-level referrals; automated inventory refill[^inventory-acquisition]; automated fiat detection[^manual-fiat]; automated Lightning pay[^manual-ln]; the graduation cliff and fiat-redeem exit in [`CONTEXT.md`](CONTEXT.md); P1 cancel after fiat sent[^cancel-after-fiat].

---

## 7. Settlement

Fiat-first: P2 confirms fiat before BTC moves.[^btc-first-settlement] P1 bears trust risk in that window.

Self-custody friends paste a mainnet address (`1…`, `3…`, `bc1…`, or a `bitcoin:` link). The bot checks the address, not an invoice amount. Lightning invoices are not accepted yet.[^lightning-only]

| How P2 pays | When |
| --- | --- |
| Any wallet, then `paid <id>` | Electrum plugin off (the default) |
| Local Electrum batch | Plugin on. Queued trades and external sales go out together. Tuesday reminder if the queue is still open |
| No send | Friend is custodial. Fiat confirm completes the trade; P2 already holds the sats |

Per-trade size cap: [`Functional.md`](Functional.md) §2.4. Electrum setup: [`docs/electrum.md`](electrum.md).

---

## 8. Open Questions

1. ~~P2 Lightning stack?~~ → On-chain address. Optional Electrum batch ([`Architecture.md`](Architecture.md) §8.3). Lightning invoices rejected for now
2. ~~Signal bridge and ToS risk?~~ → [`docs/signal.md`](signal.md); risk accepted per-operator
3. ~~Oracle?~~ → CoinDCX BTCINR only. Stale after 65 minutes; refresh throttled to 5
4. ~~Runtime?~~ → Termux Python asyncio + signal-cli in Debian proot
5. ~~Trailing volume?~~ → Sum of completed buys in 30 days, plus unspent daily-SIP prepaid
6. ~~DB?~~ → SQLite WAL. Schema stamp 0.2.9
7. ~~Referrer payout?~~ → Accrued in the DB. P2 pays outside the bot. No payout menu
8. ~~Low-inventory alert?~~ → 500,000 sats, configurable
9. Automated refill connectors (post-MVP)?[^inventory-acquisition]

More: [`Functional.md`](Functional.md) §17.

---

## 9. Decision Log

[^muun]: Muun LN receives trigger submarine swaps to on-chain — wrong for privacy, fees, instant settlement.

[^multi-level]: Multi-level referrals → pyramid optics. Single-level only — a P1C who later refers others does not pay commission upstream to the P1 who referred them.

[^p2-pays-vs-p1c-pays]: Commission from P2 margin, not P1C surcharge — referred buyers must not pay more.

[^web-ui]: No P1 UI beyond Signal — zero-install value prop.

[^dispute-mechanism]: No dispute machinery — friends sort it out.

[^arbitrary-scale]: Cap ~30–80 by design; outgrow → licensed OTC.

[^kyc-tax]: No KYC/tax tooling in MVP.

[^backup-operator]: No in-product backup handoff — social/physical backup only.

[^p1-trade-history-to-referrer]: P1 sees monthly aggregates only, not P1C trade detail.

[^btc-denominated-input]: Input in local currency only; sats on quote.

[^btc-first-settlement]: Fiat-first — P1 trusts P2, not the reverse.

[^public-group-trading]: No in-group trade execution; groups for discovery only.

[^llm-chat]: No NLP in MVP — determinism, privacy, no LLM API, trivial i18n.

[^manual-ln]: No Lightning node in the bot. P2 pays the on-chain address by hand, or turns on Electrum and broadcasts a batch.

[^manual-fiat]: No automated fiat detection — rails lack APIs; manual confirm matches how orange-pillers work; quote locked through wait.

[^lightning-only]: Delivery is an on-chain address the buyer pastes per trade. The bot does not watch an xpub. Lightning invoice paste is parked, not the live path.

[^cancel-after-fiat]: No P1 cancel after fiat sent — forward-only; rare edge, social resolution.

[^inventory-acquisition]: Track inventory in-bot; P2 acquires off-device. No automated refill connectors in MVP.

[^power-user]: Post-MVP only. Deterministic shortcuts for repeat buyers; menu remains default for normies.

---

## 10. Future

Channel partners (post-MVP): Signal group owners — community leaders, podcasters, orange-pilling influencers — as high-volume referrers. Groups are discovery/trust-bootstrapping only; trades stay 1:1. Compensated via the existing referral mechanism, optionally with a tuned per-referrer split.[^public-group-trading]

---

## 11. Glossary

- **P1 / P2 / P1C** — Buyer, operator, referred buyer (second circle). See §2.
- **BOLT11** — Lightning invoice (`lnbc…`). The buy flow rejects these for now.
- **LSP** — Lightning Service Provider; supplies inbound liquidity to a wallet.
- **DCA** — Dollar-cost averaging; small recurring buys (SIP in this product).
- **Trailing 30-day volume** — Sum of a buyer's fiat purchases in the last 30 days; drives premium discounts.
- **xpub** — Extended public key. Not used. Each buy carries its own address, or P2 custodies and no address is collected.
- **UPI** — Example fiat rail (India). Each P2 configures their locale's rail at setup.
