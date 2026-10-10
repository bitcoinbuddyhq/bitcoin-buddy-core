# Bitcoin Buddy — Functional Specification (IVR Flows)

> Companion docs: [`Idea.md`](Idea.md) (product direction) · [`Architecture.md`](Architecture.md) (technical)

### Purpose

- Exact Signal chat flows for P1 (buyers) and P2 (operator)
- Menus, message templates, happy paths, unhappy paths
- Deterministic implementation — no NLP in MVP

Format: tables and lists over prose. Message copy in fenced blocks. [`Idea.md`](Idea.md) owns *why*; this doc owns *how*. Where this doc and `src/bitcoin_buddy/ivr/templates.py` disagree, the templates are what the bot sends.

### Shipped shape (app 0.5.3)

Read this before the older sections below. Several detailed blocks (Lightning pay diagrams, P1 SIP self-setup, commission payout commands) describe paths the menu no longer exposes.

| Surface | What the bot does |
| --- | --- |
| P1 menu | **1** Buy, **4** History, **6** Price, **7** FAQ, **8** exit. **2** Sell, **3** SIP, **5** Refer reply “coming soon” |
| Buy destination | Mainnet address (`1…` / `3…` / `bc1…` or `bitcoin:`). `lnbc…` is rejected |
| Custody friend | Set at whitelist. Skips the address step. Fiat confirm completes the trade in operator custody |
| Electrum off (default) | Operator pays the address outside the bot, then `paid <id>` |
| Electrum on | Fiat confirm queues `awaiting_onchain_batch`. Menu **8** or Wallet runs the batch. Inventory add shows a deposit address |
| P2 menu | Pending, Inventory, Manage friends, Reports, Status, **Misc**. Wallet is **7** only when Electrum is on. On-chain payouts is **8** only when the queue is non-empty |
| Friends | Add, default amount, deactivate, list, announce, **SIP** (operator-managed) |
| Reports | P&L and volume only. Commission is accrued, not paid in-bot |
| Oracle | CoinDCX BTCINR. Stale after 65 minutes blocks new quotes |
| Backups | Misc → Backups, not a top-level main-menu item |

## Shipped features

One paragraph each: what it does, and why it exists. Menu copy and edge cases stay in the sections below and in `ivr/templates.py`.

**Operator SIP.** The buyer menu still says Setup SIP is later. The operator creates and edits each friend’s schedule under Manage friends → SIP: daily, weekly, monthly, or quarterly. Weekly and slower schedules send a quote the friend confirms. Daily is only for friends the operator already custodies. The friend pays one bill for the rest of the calendar month. After the operator confirms that payment, the bot buys at 09:00 local into custody and tells the friend. The operator runs recurring buys so friends do not have to build a schedule themselves.

**Daily prepaid and the premium band.** Unspent daily-SIP prepaid counts as committed buy volume, on top of completed trades in the last 30 days. A daily installment is not added again, because that money is already inside the prepaid amount. The friend should not sit in a worse premium band while their month is already paid for.

**Stale price on a daily SIP.** If CoinDCX is stale at 09:00, that day’s buy waits and retries instead of being skipped. Skipping would drop a day the friend already paid for. The operator gets a waiting note, not a skip.

**On-chain destination.** A self-custody buy asks for a mainnet address: `1…`, `3…`, `bc1…`, or a `bitcoin:` link. The bot checks the address. Lightning invoices are rejected. Friends were pasting wallet links and addresses, and invoice amount checks were the wrong gate for that.

**Bitcoin quote after a completed trade.** The completion message, including a daily SIP buy, ends with one line from `content/bitcoin_quotes.txt`. The line is stable for that trade id and advances on the next trade. The buy should leave the friend with a reason to hold, not only a receipt.

**Operator custody.** At whitelist the operator chooses who holds the bitcoin. Custodial friends skip the address step. Confirming fiat completes the trade and the sats stay with the operator. That is the path for friends who do not have a wallet yet. Graduation and fiat redeem, described in [`CONTEXT.md`](CONTEXT.md), are not built.

**Electrum plugin.** Off by default. Misc → Electrum turns it on without a restart. While it is off, every payout is manual: pay elsewhere, then `paid`. While it is on, the main menu gains Wallet, inventory add shows a deposit address, and on-chain payouts can be batched. The phone should not talk to a wallet daemon until the operator asks.

**Deposit address on a new lot.** With Electrum on, add-lot shows an unused address after the BTC amount and waits until the operator continues. If `getunusedaddress` fails, the wizard stays there and offers Retry. It does not skip ahead to the acquisition price. The power command `inventory add` still creates the lot immediately and appends the address or the error. The lot record and the coins that fund it should not drift apart.

**On-chain payout batch.** After fiat confirm, an on-chain address with Electrum on moves to `awaiting_onchain_batch`. Menu 8, or Wallet → On-chain payouts, broadcasts one Electrum transaction for queued trades, external sales, and Lightning rebalance outputs. The buyer is told the payout is queued and will arrive in at most 24 hours. A Tuesday 09:00 Asia/Kolkata reminder fires if anything is still queued. One batch is cheaper and easier to check than a send per friend.

**Lightning rebalance.** When a lot locks and Electrum is on, sats that went out over Lightning and have not been topped back up are queued to `ln_funding_address`. They ride the same batch as friend payouts. Lightning sales should not silently drain the on-chain wallet.

**Manual payout.** With Electrum off, or if the operator chooses “already paid” on an external sale, the bot shows the address and waits for `paid`. A failed payout asks the friend for a new address. The operator can also mark a queued trade paid when they already sent it outside the bot.

**A new buy while a payout is queued.** `awaiting_ln_pay` and `awaiting_onchain_batch` do not block the next buy. Fiat is already in. Waiting on the chain should not freeze the friend.

**Wallet.** With Electrum on: balance (including Lightning if the daemon reports it), a receive address, the payout queue, and a withdraw. Withdraw asks for an address, an amount, and a sat/vB fee, then `payto` and `broadcast`. The operator can move coins without leaving Signal.

**Broadcast sale.** On add-lot the operator can lock the whole lot and offer it to whitelisted friends, paced so Signal is not burst. The offer price is the lot’s base plus that friend’s premium, not the live spot. The lock lasts **24 hours**. Unclaimed sats return to the open pool. Each friend has a default trade amount, set at whitelist or under Manage friends → Default amount, so the offer opens on a size they actually buy. If the operator attaches an exchange screenshot, that image goes out with the offer so friends can see the rate the lot was priced from.

**Open-market inventory.** A normal quote uses spot plus premium. A lot sells on the open market only when that rate is at least the lot’s floor. Otherwise the sats stay put and the order can wait on inventory. The operator should not fill a friend below the price they set.

**Breakeven lock and profit stack.** A lot stays sellable only while recovered fiat is still short of acquisition cost, and while selling the rest at the floor would not cross that cost. It locks before acquisition is crossed, so the rupee profit stack stays zero. Leftover sats are the operator’s profit stack. Inventory, Status, and P&L show the same stack.

**Recovery cap on a quote.** A buy cannot be larger than the fiat still needed to reach acquisition on the book. The lot is not locked early just because one more sale might cross the line. The friend is asked to pick a smaller amount.

**Payout-wait fiat on the inventory row.** Fiat from trades in `awaiting_ln_pay` or `awaiting_onchain_batch` counts toward “to lock” on that lot. Booked recovered fiat updates only when the trade is marked paid. The screen should not look short of breakeven after the money has already arrived.

**Lot sales and allocations.** Inventory → Lot sales lists what each lot sold. Completed consumption is stored in `inventory_allocations`, not only as a remaining-sats counter. The operator can see which trade or external sale took which sats.

**Archive.** Locked lots leave the FIFO list and sit under Inventory → Archive, with recovered fiat and the sats profit. The sellable list stays the lots that can still fill a buy.

**External sales.** The operator records a sale that did not go through a friend in the bot, against a specific lot: sats, fiat, optional note, and a payment fee. With Electrum on, the buyer’s address can join the on-chain queue. “Already paid” records it immediately. The last 30 days can be voided, which puts the sats back. Off-bot sales have to hit the same FIFO and P&L as in-bot trades.

**Payment fees in sats.** After a payout, and on an external sale, the operator can enter a fee in sats. The fee reduces the lot’s sats and the P&L net margin. It does not reduce the fiat counted toward breakeven. The friend paid the quoted rupees. The chain fee is the operator’s cost in sats.

**Comments.** Add-lot and pending trades take an optional comment. It shows on the trade or lot. The operator needs a note (“which UPI”, “which exchange batch”) without a second notebook.

**Premium.** Each friend has a base rate set at whitelist. Trailing 30-day completed buys, plus unspent daily prepaid, move them through discount bands. The rate cannot fall below 1%. The price screen and the FAQ show the current tier and what the next band would take. Volume has to change the price the friend pays, or the bands are decoration.

**FAQ.** Main menu 7 explains the premium table and what stays on the operator’s phone. Friends were asking the same two questions in chat.

**Purchase history.** Menu 4 lists Bitcoin Buddy trades and manual rows the friend imports as CSV. Imported rows are personal records. They do not change the 30-day discount. The friend can clear everything (discounts reset) or clear only rows older than 30 days (discounts stay). Extended retention past 90 days is opt-in. Friends who bought before the bot, or on an exchange, still want one list.

**Payment reference.** After “I’ve sent payment” the friend can paste a UPI or bank reference, or send `skip`. The operator sees it on the pending trade. A reference helps match the credit. Forcing one was blocking people who pay in cash or do not have the id handy.

**Announce.** Manage friends → Announce sends one message to every active friend, with an optional file (`skip` if there is none). The operator confirms the recipient count first. Circle-wide notes should not be copied into fifteen chats by hand.

**Database backups.** Misc → Backups takes a SQLite snapshot while the bot is running and can attach an older snapshot to Note to Self. The database is the whole business. A Signal file is the copy that leaves the phone.

**Analytics export.** Misc → Share analytics DB attaches a separate SQLite file of redacted chat rows: HMAC phone hashes, not raw numbers, with phones, UPI, invoices, and names stripped. It is not a backup of `bitcoin-buddy.db`, and it does not include the HMAC key. Someone can study how the circle talks without receiving the ledger or the identity map.

**signal-cli update and Info.** Misc → Update signal-cli stops the bot, installs the supported release, and starts again. It is refused in the dev hub. Misc → Info shows the app version, schema stamp, and signal-cli version. The operator should not need a laptop to see what is running or to move off a broken signal-cli.

**Reports.** P&L and volume each pick today, this week, this month, or a `YYYY-MM`. P&L includes completed trades, external sales, referral commission, net margin, and the profit stack locked in that period. Volume lists friends and external sales in that window. Commission is accrued from the premium, in sats, and is not paid inside the bot. The operator reconciles a month, not a lifetime dump.

**Oracle.** Spot is CoinDCX BTC/INR only. Older than 65 minutes, new quotes stop. A wrong or frozen rate should not become a trade.

**Unknown senders.** A number that was never whitelisted gets silence. A deactivated friend gets one line to contact the operator. The bot should not chat with strangers.

**Chat stays chat.** A whitelisted friend can message the operator normally. The bot stays quiet until they send `trade`, and `8` on the main menu sends them back to chat. The operator’s own number is the operator menu. Signal is still their friendship. The bot should only speak when someone asked for it.

**Buy.** From the menu the friend picks ₹2,500, ₹5,000, ₹10,000, ₹25,000, or a custom amount up to ₹50,000. The bot shows sats, the lot or spot base, the all-in rate, and their premium. Confirm reserves inventory and opens a one-day fiat window. They pay the handle on screen, mark it sent, and can attach a reference or skip it. The operator confirms the money. Then the address is paid, or a custodial trade completes with no send. This is the whole product: a friend buys bitcoin in the chat they already have.

**Quote stays locked.** The sats and rate from confirm hold through fiat and payout. The operator eats any spot move in that window. The premium is the room for that. A friend should not be re-priced because the operator was away.

**One-day fiat window.** If the friend does not mark fiat sent within a day of confirm, the trade cancels, the reserved sats go back, and both sides are told. Inventory cannot sit reserved forever on a quote nobody paid.

**FIFO and where to pay.** Confirm reserves sats from the oldest sellable lots. If the first reserved lot has its own fiat account, that handle is what the friend sees. Otherwise they see the operator’s default handle. Each lot can carry the UPI or account the coins were bought with, so the rupees land where that lot expects them. Cancel, timeout, or an operator cancel releases the reservation.

**Waiting on inventory.** If the quote is larger than what the open book can sell at the friend’s rate, the trade waits with the quote locked and the operator is asked to add a lot or cancel. The friend is not told “try a smaller amount” when the real problem is an empty book.

**Remove a lot.** Inventory → Remove drops a lot that has no open reservation and is not inside a broadcast. A mistake at add-lot should not require a database edit.

**Pending desk.** Pending trades is the operator’s queue: who owes fiat, who is waiting on a payout, and the actions confirm, mark paid, payment failed, and cancel. The same actions exist as typed commands. Alerts that arrive in chat use the same digits. The operator should be able to settle from the notification, not only from a menu they have to go find.

**Status.** Main menu 5 shows uptime, oracle age, sellable sats, profit stack, reserved sats, pending count, and active SIPs. It is the “is the phone still healthy” screen.

**Referral.** A new friend can be attributed to someone already in the circle. That person is told once, on their next buy, that they earn a commission from the operator’s margin and the buyer does not pay extra. The default split is half the premium. A contact can store a different split. There is no payout screen. The amount shows on P&L and the operator pays it outside the bot. The buyer menu item Refer a friend still says later. The relationship is created by the operator, not by a signup link.

**BTC price.** Main menu 6 shows spot, the friend’s all-in rate, and their volume tier, without starting a trade. They should be able to look before they buy.

**Not on the buyer menu.** Sell Bitcoin and Refer a friend answer “coming soon.” Setup SIP does too. The operator sets SIPs. Those three are labeled so the menu does not pretend they work.

**Missed SIP installment.** On a weekly, monthly, or quarterly SIP the friend can confirm, skip, or pause. Silence for 24 hours skips that installment and tells both sides. A missed prompt should not block the next date, and it should not buy without a yes.

**Restart.** Sessions, trades, and timers live in SQLite. On startup the bot runs whatever fiat, SIP, broadcast, oracle, and Tuesday jobs are already due, then keeps polling. A phone reboot should not lose a quote or a payout queue.

## Index

0. [Shipped features](#shipped-features)
1. [Conventions](#1-conventions)
2. [Pricing and inventory rules](#2-pricing-and-inventory-rules)
3. [P1 main menu](#3-p1-main-menu)
4. [P1 — Buy Bitcoin](#4-p1--buy-bitcoin)
5. [P1 — Sell Bitcoin (stub)](#5-p1--sell-bitcoin-stub)
6. [P1 — Setup SIP](#6-p1--setup-sip)
7. [P1 — Purchase history](#7-p1--purchase-history)
8. [P1 — Refer a friend](#8-p1--refer-a-friend)
9. [P1 — BTC Price](#9-p1--btc-price)
10. [P2 — Operator interface (menu-first)](#10-p2--operator-interface-menu-first)
11. [Sequence diagrams](#11-sequence-diagrams)
12. [Unhappy paths — global reference](#12-unhappy-paths--global-reference)
13. [Notifications (P2 alerts)](#13-notifications-p2-alerts)
14. [Bot restart and persistence](#14-bot-restart-and-persistence)
15. [Unknown / deactivated senders](#15-unknown--deactivated-senders)
16. [Appendix — conversation states](#16-appendix--conversation-states)
17. [Open items (implementation phase)](#17-open-items-implementation-phase)

---

## 1. Conventions

### 1.1 Interaction model

| Role | Style | Notes |
| --- | --- | --- |
| P1 / P1C | Social chat by default; menu IVR when active | Text `trade` to start; `0` at main menu ends bot session |
| P2 | Menu-first IVR | Every operator action has a numbered menu path (§10). Typed power commands (§10.1) are optional shortcuts for power users — not the primary workflow. |

#### P1 chat vs bot session

| Mode | Condition | Bot behavior |
| --- | --- | --- |
| **Inactive** (default) | Whitelisted P1/P1C; no active bot session | Silent — normal Signal chat with P2 |
| **Active** | P1 sent `trade` and has not exited | Menu-driven IVR; non-menu text → silent (P2 can reply) |

| Wake | `trade` (case-insensitive) → show §3 main menu, enter **Active** |
| Sleep | `8` at §3 main menu → **Inactive** + exit message |

#### Global keys (P1 unless noted)

| Input | Meaning |
| --- | --- |
| `trade` | Start or restart bot session → main menu (**Inactive** → **Active**) |
| `0` | In sub-flow: back one level. At §3 main menu: use `8` to exit bot session → **Inactive** |
| Non-menu text while **Active** | Bot silent — P2 may reply in normal chat |
| Invalid menu digit while **Active** | Re-prompt current state |

| Special input | Rule |
| --- | --- |
| Bitcoin address | P1 pastes a mainnet address or `bitcoin:` link as one message when prompted. `lnbc…` is rejected |

### 1.2 Role detection

| Step | Condition | Route |
| --- | --- | --- |
| 1 | Message from Signal sender | — |
| 2 | Sender = P2 operator identity | P2 handler (menu-first; §10.1 commands optional) |
| 3 | Sender on whitelist | P1 handler |
| 4 | Else | One-line rejection (§15) |

### 1.3 Message template syntax

| Token | Meaning |
| --- | --- |
| `{name}` | Substituted at runtime |
| `[option]` | Menu choice label (docs only) |
| Plain text | Default; unless noted otherwise |

### 1.4 Trade ID

| Property | Value |
| --- | --- |
| Format | Short numeric (e.g. `1234`) |
| Assigned | P1 quote confirm |
| P2 usage | `confirm 1234` · `cancel 1234` |

### 1.5 Relationship to [`Idea.md`](Idea.md)

| Doc | Owns |
| --- | --- |
| [`Idea.md`](Idea.md) | Personas, scope, rules every trade must follow |
| This doc | Menus, copy, states, limits, error paths |
| Both | Effective BTC rate, FIFO inventory, trade limits, referral commission |
| Authority | Numbers, copy, flows here when docs differ |

| Topic | [`Idea.md`](Idea.md) | This doc |
| --- | --- | --- |
| Premium | Base + volume discounts (§4) | Bands, formulas, tier-hint copy (§2.2) |
| P1 UX | Buy, history, referrals, SIP | Menus §3–§9 |
| P2 UX | Trades, inventory, contacts | Menu-first IVR §10; power commands §10.1 optional |
| Accounting | Commissions, inventory cost, P&L | Reports §10.6 |

---

## 2. Pricing and inventory rules

> Product overview: [`Idea.md`](Idea.md) §4 · Formulas below are authoritative.

### 2.1 Quote base rate

```
spot_fiat          = mid-market BTC/fiat from oracle
lot_floor          = max(floor_fiat_per_btc) over available lots (0 if none)
quote_base         = spot_fiat                              // normal P1 buys, SIP, BTC Price
broadcast_base     = lot base_fiat_per_btc at add time       // broadcast only; spot skipped
open_market_ok     = buyer_effective_btc_fiat(spot, premium) >= lot.floor_fiat_per_btc
```

| Rule | Detail |
| --- | --- |
| P1 trust | Normal quotes always use **spot + premium** |
| Lot prices | **Acquisition** (COGS) · **Base** (broadcast anchor, ≥ acquisition) · **Floor** (open-market minimum; defaults to base, editable) |
| Open-market gate | FIFO open sales only from lots where `spot + premium ≥ floor`; otherwise sats locked — P1 order queues, P2 alerted |
| Broadcast | Optional at inventory add; entire lot locked **24 hours** FCFS at **base + premium**; unreserved sats released to open pool after expiry |
| P1 display | *"Rate: {fiat_symbol}{buyer_effective_btc_fiat}/BTC"* — `quote_base × (1 + premium_rate)` (§9) |

### 2.2 Premium rate (per buyer)

| Input | Source |
| --- | --- |
| Base premium | Set by P2 at whitelist (e.g. `1%`, `3%`, `5%`) |
| Volume adjustment | Trailing 30-day fiat buy volume |

#### Discount slots (volume bands)

| Trailing 30-day volume | Adjustment from base premium |
| --- | --- |
| {fiat_symbol}0 – {fiat_symbol}4,999 | +3% |
| {fiat_symbol}5,000 – {fiat_symbol}9,999 | +1% |
| {fiat_symbol}10,000 – {fiat_symbol}24,999 | +0% |
| {fiat_symbol}25,000 – {fiat_symbol}49,999 | −0.5% |
| {fiat_symbol}50,000 – {fiat_symbol}99,999 | −1% |
| ≥ {fiat_symbol}100,000 | −1.5% |

```
premium_rate = max(1%, base_premium + volume_adjustment)
```

#### Examples (base → `<5k` / `5k–10k` / `10k–25k` / `25k–50k` / `50k–100k` / `100k+`)

| Base | Result |
| --- | --- |
| 5% | 8% / 6% / 5% / 4.5% / 4% / 3.5% |
| 3% | 6% / 4% / 3% / 2.5% / 2% / 1.5% |
| 1% | 4% / 2% / 1% / 1% / 1% / 1% |

| Behavior | |
| --- | --- |
| Quote tier volume | `trailing_30d_completed + unspent daily-SIP prepaid + trade_fiat` (confirm, non-daily SIP, broadcast). A daily SIP installment is already inside prepaid, so that buy is not added again. |
| Price menu / post-trade hints | Completed trailing volume plus unspent daily-SIP prepaid (no extra current order) |
| Recalc | After each completed buy |
| Ratchet | Inactive buyers move bands as old volume exits 30-day window |
| Scope | **Per buyer** — not per circle; referrers do not share volume bands |

#### `{tier_label}` and `{next_tier_hint}`

| Trailing 30-day volume | `{tier_label}` |
| --- | --- |
| {fiat_symbol}0 – {fiat_symbol}4,999 | Under {fiat_symbol}5k |
| {fiat_symbol}5,000 – {fiat_symbol}9,999 | {fiat_symbol}5k–{fiat_symbol}10k |
| {fiat_symbol}10,000 – {fiat_symbol}24,999 | {fiat_symbol}10k–{fiat_symbol}25k |
| {fiat_symbol}25,000 – {fiat_symbol}49,999 | {fiat_symbol}25k–{fiat_symbol}50k |
| {fiat_symbol}50,000 – {fiat_symbol}99,999 | {fiat_symbol}50k–{fiat_symbol}100k |
| ≥ {fiat_symbol}100,000 | {fiat_symbol}100k+ |

**`{next_tier_hint}`** (after a completed buy, or omit line if empty):

1. If buyer is already in the ≥ {fiat_symbol}100,000 band → omit `{next_tier_hint}`.
2. Else `next_threshold` = lower bound of the next band above current volume.
3. `amount_needed = next_threshold - volume_30d`
4. `next_premium_pct = max(1%, base_premium + adjustment_at_next_band)` (§2.2 bands)
5. *"{fiat_symbol}{amount_needed} more in the next 30 days drops your premium to {next_premium_pct}%."*

Used in §4.6 (trade complete) and §9 (`{tier_label}` on BTC Price).

### 2.3 Quote calculation

#### At quote time (before P1 confirms)

```
trade_fiat     = selected amount
premium_rate  = buyer's current rate (§2.2)
quote_base    = spot_fiat (or broadcast lot price for broadcast offers — §2.1)
quote_sats    = floor((trade_fiat / quote_base) * 100_000_000 / (1 + premium_rate))
premium_fiat   = trade_fiat - (quote_sats / 100_000_000 * quote_base)  // informational
```

#### Frozen at P1 quote confirm → settlement

| Field |
| --- |
| `effective_btc_fiat` (stores quote base: spot or broadcast lot price) |
| `premium_rate` |
| `quote_sats` |
| `trade_fiat` |

### 2.4 Trade size limits

| Limit | Value |
| --- | --- |
| Minimum | {fiat_symbol}2,500 |
| Maximum | {fiat_symbol}50,000 |
| SIP amount | P2-created SIP: {fiat_symbol}200 – {fiat_symbol}50,000. Buy Bitcoin stays at {fiat_symbol}2,500. |

### 2.5 Inventory reservation (FIFO)

| Event | Bot action |
| --- | --- |
| Lot model | `(sats, acquisition_fiat_per_btc, fiat_account?, created_at)` — floor at add time; optional per-lot fiat account for buyer payments |
| P1 quote confirm | Reserve `quote_sats` FIFO; mark portions `reserved`; if first reserved lot has `fiat_account`, P1 pays there instead of global default |
| Trade complete | Reserved → consumed; record FIFO cost for P&L |
| External sale recorded | Consume `quote_sats` FIFO (no reservation); credit lot recovery; ledger row in `external_sales` |
| Cancel / Fiat payment timeout / P2 cancel | Release reservation |
| `available_sats < quote_sats` at quote | Reject → §4.2 unhappy |

### 2.6 Referral commission

| Rule | Value |
| --- | --- |
| Source | [`Idea.md`](Idea.md) §4 |
| Default split | 50% of premium fiat from P2 margin → referring P1 |
| Override | P2 sets global default and/or per-referrer rate (§10.1) |
| Depth | Single-level only — P1C's own referrals do **not** pay commission upstream to the P1 who referred them |

### 2.7 Oracle staleness

| Threshold | Default 5 min (configurable) |
| --- | --- |

#### When stale

| Effect |
| --- |
| No new quotes |
| BTC Price → stale warning |
| SIP installments skipped |

---

## 3. P1 main menu

| | |
| --- | --- |
| State | `P1_MAIN` |
| Enter | P1 sends `trade` (§1.1) while **Inactive**, or `0` from a sub-flow while **Active** |
| Exit | P1 sends `8` at this menu → **Inactive** (§3.3) |

#### Message

```
Welcome, {name}.

1. Buy Bitcoin
2. Sell Bitcoin (later)
3. Setup SIP (later)
4. My purchase history
5. Refer a friend (later)
6. Check BTC Price
7. FAQ
8. Back to chat
```

#### Input routing

| Input | Action |
| --- | --- |
| `1` | §4 Buy Bitcoin |
| `2` | §5 Sell Bitcoin (stub — coming soon) |
| `3` | §6 Setup SIP (stub — coming soon) |
| `4` | §7 Purchase history |
| `5` | §8 Refer a friend (stub — coming soon) |
| `6` | §9 BTC Price |
| `7` | §3.2 FAQ |
| `8` | §3.3 Exit bot session |
| other digit | Re-prompt main menu |
| other text | Silent (bot inactive for this message; P2 may reply) |

#### Guards

| Condition | Response |
| --- | --- |
| Gating trade (invoice, fiat window, awaiting P2, failed LN) or SIP confirm pending | *"You have an open action (trade #{id}). Please complete it or wait for it to expire."* — ignore menu |
| Payout queued (`awaiting_ln_pay` or `awaiting_onchain_batch`) | Not blocked — new buy allowed |

### 3.1 Help copy (whitelist welcome only)

Not a menu option. Included in §10.5.1 whitelist welcome and explains *trade*.

```
Bitcoin Buddy — buy bitcoin through Signal.

• Text trade to open the buy menu; chat normally otherwise.
• Buy: one-time purchase via fiat + Lightning.
• SIP: recurring buys on a schedule you set.
• Pay within 1 day of confirming a quote.
• Paste a Lightning invoice when asked (your wallet → Receive).
• First receive to a new wallet may cost ~1% (your wallet's LSP fee — not Bitcoin Buddy). {p2_name} should explain this when you set up.

Issues? Message {p2_name} directly.
```

### 3.2 FAQ (`P1_FAQ`)

| | |
| --- | --- |
| State | `P1_FAQ` |
| Enter | P1 sends `7` at §3 main menu |
| Exit | `0` → §3 main menu |

#### Message

```
FAQ

1. Premium calculation
2. Privacy
0. Back
```

#### Input routing

| Input | Action |
| --- | --- |
| `0` | §3 main menu |
| `1` | Premium calculation info + re-show this menu |
| `2` | Privacy info + re-show this menu |
| other digit | Re-prompt FAQ menu |

#### Premium calculation copy

Dynamic — uses `{base_pct}` from contact whitelist, volume band table from §2.2 (with 1% floor), `{tier_label}` and `{current_rate}` from completed trailing 30-day volume plus unspent daily-SIP prepaid.

#### Privacy copy

Static template explaining Termux-on-Android deployment, Signal E2E, local DB, Lightning settlement, and fiat traceability.

### 3.3 Exit bot session (option `8` at main menu)

#### Message

```
Back to normal chat.

Text trade when you want to buy bitcoin.
```

| After | Action |
| --- | --- |
| Display | **Inactive** — further P1 messages silent until `trade` |

---

## 4. P1 — Buy Bitcoin

### 4.1 State: `P1_BUY_AMOUNT`

#### Message

```
Buy Bitcoin — choose amount (local currency):

1. {fiat_symbol}2,500
2. {fiat_symbol}5,000
3. {fiat_symbol}10,000
4. {fiat_symbol}25,000
5. Custom amount
0. Main menu
```

#### Input routing

| Input | Action |
| --- | --- |
| `1`–`4` | Preset amount (within §2.4) → §4.2 |
| `5` | Prompt custom → validate → §4.2 or re-prompt |
| `0` | Main menu |

#### Custom amount errors

| Condition | Message |
| --- | --- |
| Not a number | *"Enter a number only, e.g. 5000"* |
| < {fiat_symbol}2,500 | *"Minimum trade is {fiat_symbol}2,500."* |
| > {fiat_symbol}50,000 | *"Maximum trade is {fiat_symbol}50,000."* |

### 4.2 State: `P1_BUY_QUOTE`

#### Preconditions

| Check | Required |
| --- | --- |
| Oracle fresh | Yes |
| Inventory sufficient | Yes |
| No other gating trade for P1 (invoice / fiat / awaiting P2 / failed LN) | Yes |

#### Cannot quote

| Condition | Message | Next |
| --- | --- | --- |
| Oracle stale | *"Price feed unavailable. Try again in a few minutes."* | Main menu |
| Insufficient / zero inventory | *"{p2_name} is temporarily unable to fill this size. Try a smaller amount or check back later."* | `P1_BUY_AMOUNT` |

#### Message

```
Quote (valid until you confirm):

Amount:     {fiat_symbol}{trade_fiat}
You receive: {quote_sats} sats
Rate:       {fiat_symbol}{buyer_effective_btc_fiat}/BTC
Premium:    {premium_pct}% (your tier)

1. Confirm
2. Choose different amount
0. Main menu
```

#### Input routing

| Input | Action |
| --- | --- |
| `1` | Reserve inventory → create trade `{id}` → §4.3 |
| `2` | `P1_BUY_AMOUNT` (no release) |
| `0` | Main menu |

### 4.3 State: `P1_BUY_INVOICE`

#### Message

```
Trade #{id} — send a Bitcoin destination for exactly {quote_sats} sats.

Paste an on-chain BTC address for {quote_sats} sats (or a bitcoin: link). You will get in max 24h.

0. Cancel trade
```

Custodial friends never see this state. Confirming the quote goes straight to the fiat step.

#### Input routing

| Input | Action |
| --- | --- |
| Valid mainnet address (`1…`, `3…`, `bc1…`, or `bitcoin:`) | Store it and open §4.4 |
| Lightning invoice or anything else | *"Not a valid mainnet BTC address. … Lightning invoices are not accepted yet."* (+1 retry) |
| `0` | Cancel trade, release inventory → Main menu |

| Limit | On exceed |
| --- | --- |
| Max invoice retries 5 | *"Trade #{id} cancelled after too many invalid invoices."* → Main menu |

### 4.4 State: `P1_BUY_FIAT`

#### Message

```
Trade #{id} — invoice OK.

Send {fiat_symbol}{trade_fiat} to:
{p2_fiat_id}

(`{p2_fiat_id}` is the lot's fiat account when set at inventory add; otherwise the operator's global default.)

⏱ Pay within 1 day.
After paying, reply:
1. I've sent payment
0. Cancel trade (only before paying)
```

#### Input routing

| Input | Action |
| --- | --- |
| `1` | §4.5 `P1_BUY_WAIT_P2` |
| `0` | Cancel, release inventory → Main menu |

| Timer | 1 day from state entry |
| --- | --- |

| On expiry | Side effect | Next |
| --- | --- | --- |
| Fiat payment window | Release inventory | *"Trade #{id} cancelled — Fiat payment window expired."* → Main menu |

| Rule | Ref |
| --- | --- |
| No cancel after P1 sends `1` (Fiat sent) | [`Idea.md`](Idea.md) §3 |

### 4.5 State: `P1_BUY_WAIT_P2`

#### Message (P1)

```
⏳ Trade #{id} — waiting for {p2_name} to confirm fiat payment ({fiat_symbol}{trade_fiat}).

This may take a few minutes to a few hours.
You'll get a message when bitcoin is sent.
```

#### Input routing (P1)

| Input | Response |
| --- | --- |
| `0` | *"Trade in progress. Cannot cancel after fiat is sent. Message {p2_name} if there's a problem."* |
| other | Ignored |

#### P2 action

| Command | Next |
| --- | --- |
| `confirm {id}` | §4.6 |

#### P2 cancel

| Message | Side effect | Next |
| --- | --- | --- |
| *"Trade #{id} cancelled by operator. If you already sent fiat, contact {p2_name} directly."* | Release inventory | Main menu |

### 4.6 State: `P1_BUY_AWAITING_LN`

| | |
| --- | --- |
| Visibility | P1 sees waiting message then main menu (new buy allowed); P2 receives invoice to pay |
| Trigger | P2 `confirm {id}`. Custody: trade completes. Electrum on + on-chain address: `awaiting_onchain_batch`. Otherwise `awaiting_ln_pay` and P2 sees the address to pay manually. |

#### Message (P1)

```
⏳ Trade #{id} — {p2_name} is sending {quote_sats} sats to your wallet.
```

#### Message (P2)

```
Trade #{id} — pay manually

Buyer: {name}
Amount: {quote_sats} sats

{bolt11}

Pay in your Lightning wallet, then reply: paid {id}
```

| P2 command | Next |
| --- | --- |
| `paid {id}` | §4.6.1 COMPLETE |
| `failed {id}` | §4.6.2 — ask P1 for new invoice |
| `cancel {id}` | Cancel (social resolution if fiat already sent) |

#### 4.6.1 Payment complete → COMPLETE

```
✅ Trade #{id} done.

{quote_sats} sats sent to your wallet.

Trailing 30-day volume: {fiat_symbol}{volume_30d}
{next_tier_hint}
```

| Field | Source |
| --- | --- |
| `{next_tier_hint}` | §2.2 — omit line if buyer is at top volume band |

| Next | Main menu |

#### 4.6.2 Manual payment problem

P2 reports the wallet could not pay (routing, expired invoice, etc.):

```
Trade #{id} — paste a NEW invoice for {quote_sats} sats (same amount).
Your quote is still locked.
```

| | |
| --- | --- |
| Next state | `P1_BUY_INVOICE` (same trade, no new reservation) |
| Max retries | 3 (P2-initiated via `failed {id}`) |

| On exceed | |
| --- | --- |
| Message | *"Trade #{id} — payment failed repeatedly. {p2_name} has been notified. Message them to resolve."* |
| Trade status | `FAILED_LN` — P2 manual resolution |

### 4.7 Buy Bitcoin — happy path

```
Main → Buy → Amount → Quote → Confirm → Invoice → Fiat sent → P2 confirm → P2 pays LN manually → paid → Done
```

---

## 5. P1 — Sell Bitcoin (stub)

| | |
| --- | --- |
| Trigger | Main menu `2` |

#### Message

```
Sell Bitcoin is coming soon.

You'll be able to send bitcoin and receive fiat via the configured fiat rail.
For now, contact {p2_name} directly.
```

| Next | Main menu |

---

## 6. P1 — Setup SIP

P1 main-menu option 3 stays **Setup SIP (later)** / coming soon. P2 creates and updates each friend’s SIP under Manage friends → SIP. Frequencies: daily, weekly, monthly, quarterly.

A **daily** SIP is only for friends P2 already custodies. P1 pays one bill for the rest of the calendar month (`daily amount × remaining days`). After P2 confirms that payment, the bot buys at 09:00 local into P2 custody and messages P1. Weekly, monthly, and quarterly stay one confirm per installment.

### 6.1 State: `P1_SIP_MENU`

#### Active SIP

```
Your SIP: {fiat_symbol}{amount} / {frequency}
Next: {next_date}
Status: Active

1. Change amount
2. Change frequency
3. Pause SIP
4. Cancel SIP
0. Main menu
```

#### No SIP

```
Setup SIP — automatic recurring buys.

1. Create new SIP
0. Main menu
```

### 6.2 State: `P1_SIP_CREATE_AMOUNT`

```
Enter SIP amount in local currency ({fiat_symbol}2,500 – {fiat_symbol}50,000):
0. Back
```

| Validation | Same as §2.4 / §4.1 custom |

### 6.3 State: `P1_SIP_CREATE_FREQUENCY`

```
How often?

1. Weekly
2. Every 2 weeks
3. Monthly
0. Back
```

### 6.4 State: `P1_SIP_CREATE_START`

```
When should the first buy run?

1. Today (if time allows)
2. Next week
3. Enter date (YYYY-MM-DD)
0. Back
```

### 6.5 State: `P1_SIP_CONFIRM`

```
Confirm SIP:

Amount:    {fiat_symbol}{amount} / {frequency}
First run: {start_date}
Each run sends you a quote to confirm (Fiat payment still manual).

1. Activate
0. Main menu
```

| Input | Action |
| --- | --- |
| `1` | Save schedule → confirmation → Main menu |
| `0` | Main menu |

#### On activate

```
✅ SIP active. First quote arrives on {start_date}.
```

### 6.6 SIP installment (`P1_SIP_INSTALLMENT`)

| | |
| --- | --- |
| Scheduler | Due date, 09:00 local (configurable) |

#### Message (P1)

```
📅 SIP installment — {fiat_symbol}{amount}

Quote: {quote_sats} sats ({premium_pct}% premium)
Rate: {fiat_symbol}{effective_btc_fiat}/BTC

1. Confirm this buy
2. Skip this installment
0. Pause SIP
```

#### Input routing

| Input | Action |
| --- | --- |
| `1` | Reserve inventory, trade `{id}` tagged `sip` → §4.3 `P1_BUY_INVOICE` |
| `2` | Skip; P2 notify *"SIP skipped by {name}"*; schedule next |
| `0` | Pause SIP → confirm → Main menu |

#### Installment blocked

| Condition | To P1 | To P2 |
| --- | --- | --- |
| Oracle stale | *"SIP paused — price unavailable."* | Notification |
| Insufficient inventory | *"SIP skipped — insufficient stock."* | *"Refill inventory for {name}'s SIP."* |
| P1 no response 24h | — | Skip; schedule next; notify both |
| Open trade exists | — | Defer 24h |

| Pause / cancel | §6.1 SIP_MENU |

---

## 7. P1 — Purchase history

### 7.1 State: `P1_HISTORY`

#### Message

```
Your purchases (last 90 days):

1. #{id} {date} {fiat_symbol}{fiat_amount} {sats}sats — {status}
2. #{id} ...
...
N. Next page
0. Main menu
```

| UI rule | Value |
| --- | --- |
| Page size | 5 |
| `{status}` | `done` · `cancelled` · `pending` |

#### Empty

```
No purchases yet.
```

| Next | Main menu |

#### Retention note (first visit only)

```
History is kept for 90 days by default.

1. Keep my history beyond 90 days (for cost basis / records)
0. No thanks — default wipe after 90 days
```

| Input | Action |
| --- | --- |
| `1` | Set `extended_history = true` for this P1 → confirmation → show history list |
| `0` | Acknowledge → show history list (or main menu if empty) |

| On opt-in confirm | |
| --- | --- |
| Message | *"✅ Your purchase history will be kept beyond 90 days."* |

| Extended history enabled | Add after clear options: *"Stop extended retention (90 days only)"* → clears flag → confirmation |

#### Clear history (menu keys after trade rows / next page)

| Option | Action |
| --- | --- |
| Clear all history | Two-step confirm → delete all non-open trades for this P1 → volume discounts reset |
| Clear history older than 30 days | Two-step confirm → delete non-open trades not completed in the last 30 days → recent volume discounts kept |
| `0` | Main menu |

| Guard | Block clear if P1 has an open trade; finish or cancel it first |

| On clear all confirm | *"✅ Purchase history cleared. Volume discounts have been reset."* |
| On clear 30d confirm | *"✅ Older purchase history cleared. Last 30 days kept for discounts."* |

### 7.2 Add purchases from CSV (`P1_HISTORY_IMPORT`)

Personal / external buys for cost basis and DCA tracking. Stored separately from Bitcoin Buddy trades — **do not** affect 30-day volume discounts, P2 P&L, inventory, or reports.

| | |
| --- | --- |
| Entry | History menu → *Add purchases (CSV)* |
| States | `P1_HISTORY_IMPORT` → `P1_HISTORY_IMPORT_CONFIRM` → history list |

#### Prompt

```
Paste purchases as CSV (one per line). Header optional.

date,fiat_amount,sats[,note]
2026-07-01,5000,6250
2026-07-15,10000,12000,exchange

These are personal records only — they do not change your volume discounts.

0. Back
```

| Rule | Value |
| --- | --- |
| Columns | `date` (`YYYY-MM-DD`), `fiat_amount` (> 0), `sats` (positive integer), optional `note` (≤ 80 chars) |
| Mode | Append only |
| Cap | 50 rows per paste; any bad line rejects the whole paste |
| Confirm | *"Import {n} purchase(s)?"* → `1` insert → history list; `0` back to paste prompt |
| List display | Merged with trades (newest first); manual rows as `#M{id} … — manual` |
| Clear | Clear-all / clear-30d also remove matching manual rows |

---

## 8. P1 — Refer a friend

| | |
| --- | --- |
| Trigger | Main menu `5` |

#### Message

```
Refer a friend

1. P2 earns you a small commission on their buys (from {p2_name}'s margin — they don't pay extra).
2. Introduce your friend to {p2_name} on Signal.
3. {p2_name} confirms the referral with both of you, then adds them to Bitcoin Buddy.

Suggested message to copy:

---
Hi {p2_name}, my friend {friend_name} wants to buy bitcoin through Bitcoin Buddy. I referred them. Their Signal: {friend_signal}
---

Questions? Message {p2_name}.
```

| Next | Main menu |

#### P1C first trade — one-time consent ([`Idea.md`](Idea.md) §5)

```
Heads up — {referrer} referred you. They earn a small commission on your trades (from {p2_name}'s margin, not from you). This message won't repeat.
```

---

## 9. P1 — BTC Price

| | |
| --- | --- |
| Trigger | Main menu `6` |

#### Oracle fresh

```
BTC Price

Spot:        {fiat_symbol}{spot_fiat}/BTC
Your rate:   {fiat_symbol}{your_effective_fiat}/BTC ({premium_pct}% premium)
Your tier:   {tier_label}

Updated {ago} ago.
```

| Formula | `your_effective_fiat = spot_fiat * (1 + premium_rate)` |
| `{tier_label}` | §2.2 |

#### Oracle stale

```
⚠ Price may be outdated (last update {ago} ago).

Spot: {fiat_symbol}{spot_fiat}/BTC (unconfirmed)
New buys paused until feed recovers.
```

| Next | Main menu (any key or next message) |

---

## 10. P2 — Operator interface (menu-first)

P2 uses the same menu IVR model as P1: numbered choices at every step. **Every operator action in this section has a menu path.** §10.1 power commands remain supported from any state but are optional shortcuts — Status (§10.2.1) lists them in a footer only; alerts (§13) use menu digits, not command syntax.

| Rule | Detail |
| --- | --- |
| Primary workflow | Menus and alert mini-menus (reply with a digit) |
| Power commands | §10.1 — case-insensitive; for operators who prefer typing |
| Invalid input | Re-prompt current menu, or show main menu if unrecognized |
| `0` | Back one level, or main menu from top-level sub-menus |

### 10.1 Power commands (optional)

| Rule | Case-insensitive; args space-separated. Equivalent menu paths in §10.2–§10.6. |
| --- | --- |

| Command | Action | Menu equivalent |
| --- | --- | --- |
| `menu` · `m` | P2 main menu | Any unrecognized message |
| `pending` · `p` | Pending trades list | Main menu `1` |
| `confirm <id>` | Fiat received. Custody completes; Electrum-on queues on-chain; otherwise show the address to pay manually | Pending → trade → confirm |
| `paid <id>` | Mark the payout done | Pending → trade → mark paid |
| `failed <id>` | Payout failed; ask the buyer for a new address | Pending → trade → payment failed |
| `cancel <id>` | Cancel trade (if allowed) | Pending → trade → cancel |
| `status` · `s` | Status dashboard | Main menu `5` |
| `inventory` | Inventory dashboard | Main menu `2` |
| `inventory add <btc> <acquisition> <base> [fiat_account] [comment]` | Add lot immediately | Inventory → `1` |
| `inventory sell <sats> <fiat> [note]` | Record external sale | Inventory → `2` |
| `inventory remove <lot_id>` | Remove lot (no open reservations) | Inventory → `3` |
| `inventory void-sale <id>` | Remove a recent external sale | Inventory → `5` |
| `inventory sales [lot_id]` | Lot sales | Inventory → `6` |
| `inventory archive` | Locked lots | Inventory → `7` |
| `whitelist <phone> <premium%> [referrer]` | Add contact | Friends → `1` |
| `deactivate <phone>` | Remove contact | Friends → `3` |
| `premium <phone> <pct>` | Set base premium | Typed only (not a friends-menu row) |
| `report pnl [period]` | P&L | Reports → `1` |
| `report volume [period]` | Volume stats | Reports → `2` |
| `sip` · `sip list` | Active SIP schedules | Friends → `6` |
| invalid | *"Unknown command. Send any message for the main menu."* | — |

Not commands: `commission`, `export`, `payout`. Referral commission is stored when a referred trade completes. The operator pays it outside the bot.

### 10.2 P2 main menu (`P2_MAIN`)

| Trigger | Any message when no P2 sub-flow · `menu` · `m` |
| --- | --- |

```
Bitcoin Buddy

1. Pending trades ({pending_count})
2. Inventory ({inventory_count})
3. Manage friends ({friends_count})
4. Reports
5. Status
6. Misc
```

When Electrum is on, the same screen adds `7. Wallet`. When the on-chain queue is non-empty it also adds `8. On-chain payouts ({count})`.

#### Input routing

| Input | Action |
| --- | --- |
| `1` | §10.3 Pending trades |
| `2` | §10.4 Inventory |
| `3` | §10.5 Manage friends |
| `4` | §10.6 Reports |
| `5` | §10.2.1 Status |
| `6` | Misc: analytics export, backups (§10.7), update signal-cli, info, Electrum on/off |
| `7` | Wallet (Electrum on only): balance, receive, on-chain payouts, withdraw |
| `8` | On-chain payout queue (Electrum on and queue non-empty) |
| other digit | Re-prompt main menu |

### 10.2.1 Status (`P2_STATUS`)

| Trigger | Main menu `5` · `status` command |
| --- | --- |

#### Message

```
P2 — Status

Uptime:        {uptime}
Oracle:        {fiat_symbol}{spot_fiat}/BTC ({oracle_age} ago){stale_suffix}
Inventory:     {sellable_sats} sats sellable · {profit_sats} sats profit · {profit_fiat} INR profit · {reserved_sats} reserved
Pending:       {pending_count} trade(s)
Active SIPs:   {sip_count}

Reply with a menu number from Pending, Inventory, Friends, Reports, or Misc — or 5 for Status.

Power commands (optional): confirm <id> · paid <id> · failed <id> · cancel <id>
```

| Token | Value |
| --- | --- |
| `{stale_suffix}` | Empty if fresh; else *" ⚠ stale — no new quotes"* |

| Next | `P2_MAIN` on any input |

### 10.3 Pending trades (`P2_PENDING`)

| Trigger | Main menu `1` · `pending` · `p` |
| --- | --- |

| State | `P2_PENDING` (list) · `P2_PENDING_DETAIL` (trade selected) |
| --- | --- |

Empty: *"No pending trades."* → `P2_MAIN` on any input.

#### List

```
Pending trades

1. #{id} {name} {fiat_symbol}{fiat_amount} · {sats}s — {state} ({age})
2. #{id} ...
0. Back
```

| `{state}` (display) | Meaning |
| --- | --- |
| `awaiting_fiat` | P1 has not marked fiat sent |
| `awaiting_confirm` | P1 marked fiat sent; P2 must confirm |
| `awaiting_ln_pay` | P2 confirmed fiat; pay the address manually |
| `awaiting_onchain_batch` | Queued for the Electrum batch |
| `failed_ln` | Payout failed; retry or resolve |

| Input | Action |
| --- | --- |
| `1`–`N` | Open §10.3.1 detail for that trade |
| `0` | `P2_MAIN` |

#### 10.3.1 Trade detail (`P2_PENDING_DETAIL`)

When a trade has **no comment yet** (first open from pending list or alert “view in pending”, or direct alert action), P2 is prompted for an optional comment before the detail screen or action runs. Send `0` to skip. If a comment was already set, or skip/text was recorded for this trade in the operator session, the prompt is not repeated.

Show **only options valid for the current state**. Omit invalid rows — do not show a digit that errors.

```
Trade #{id}
Buyer: {name}
Fiat: {fiat_symbol}{trade_fiat} · Sats: {quote_sats}
Comment: {comment}   [only when set]
State: {state}
Created: {timestamp}

[options below depend on state — see table]

0. Back
```

| State | Shown options |
| --- | --- |
| `awaiting_fiat` | *(no actions — wait for P1)* · `0. Back` only |
| `awaiting_confirm` | `1. Confirm fiat payment received` · `4. Cancel trade` · `0. Back` |
| `awaiting_ln_pay` | `2. Mark Lightning paid` · `3. Payment failed` · `4. Cancel trade` · `0. Back` |
| `failed_ln` | `3. Payment failed — request new invoice` · `4. Cancel trade` · `0. Back` |

| Input | Action |
| --- | --- |
| `1` | Confirm fiat (= `confirm {id}`) → send BOLT11 to P2, notify P1 |
| `2` | Mark Lightning paid (= `paid {id}`) — only when `awaiting_ln_pay` |
| `3` | Payment failed (= `failed {id}`) — when `awaiting_ln_pay` or `failed_ln` |
| `4` | Cancel trade (= `cancel {id}`) if allowed |
| `0` | Pending list |

#### Confirm / action errors

| Condition | Message |
| --- | --- |
| Trade not found | *"Unknown trade #{id}."* |
| Wrong state | *"Trade #{id} is not in that state (state: {state})."* |
| Already complete | *"Trade #{id} already completed."* |

### 10.4 Inventory (`P2_INVENTORY`)

| Trigger | Main menu `2` · `inventory` command |
| --- | --- |

```
Inventory

Sellable:   {sellable_sats} sats ({sellable_btc} BTC)
Profit stack:
  INR:  {profit_fiat}
  Sats: {profit_sats} ({profit_btc} BTC @ spot)
Reserved:   {reserved_sats} sats
Floor:      {fiat_symbol}{floor}/BTC
Spot:       {fiat_symbol}{spot}/BTC
P1 base:    {fiat_symbol}{p1_base}/BTC

Lots (FIFO):
{lots}

1. Add lot
2. Record external sale
3. Remove lot
4. Refresh
5. Remove external sale
6. Lot sales
7. Archive
0. Back
```

FIFO list shows **unlocked** lots only (`sats_remaining > 0` and not `breakeven_locked`). Profit-stack totals stay in the header. Locked lots are under **7. Archive**.

Each FIFO row:

```
{idx}. {sats}s · cost {total_cost} · acq {fiat_symbol}{acq}/BTC · base {fiat_symbol}{base}/BTC · floor {fiat_symbol}{floor}/BTC — {pct}% left · recovered {recovered_fiat} ({recovered_pct}%) · to lock {fiat}
```

`to lock` is remaining fiat to acquisition before the lot closes / breakeven-locks. It subtracts booked `fiat_recovered` **and** fiat from payout-wait trades (`awaiting_ln_pay` / `awaiting_onchain_batch`) reserved on this lot — fiat already received, not yet marked paid. Booked `recovered` stays unchanged until `paid`.

| Input | Action |
| --- | --- |
| `1` | §10.4.1 Add lot (guided) |
| `2` | §10.4.2 Record external sale (guided) |
| `3` | §10.4.4 Remove lot (guided) |
| `4` | Re-show this screen |
| `5` | Remove external sale (void, last 30 days) |
| `6` | §10.4.5 Lot sales |
| `7` | §10.4.6 Archive |
| `0` | `P2_MAIN` |

#### 10.4.1 Add lot (`P2_INVENTORY_ADD`)

| State flow | `P2_INVENTORY` → amount → [deposit if Electrum on] → acquisition → base → fiat account → broadcast? → [screenshot if yes] → optional comment → confirm |
| --- | --- |

Steps: BTC amount → (Electrum on: unused deposit address) → acquisition price → base price (≥ acquisition) → fiat account → broadcast yes/no → (if yes: screenshot) → optional comment → confirm.

When **Electrum is on**, after BTC amount the wizard shows an unused Electrum address and “Continue when ready” (no on-chain wait). Confirm may repeat `Deposit to: {address}`. If `getunusedaddress` fails, stay on deposit with **1. Retry** / **0. Back** — do not skip to acquisition.

When **Electrum is off**, skip the deposit step (amount → acquisition).

| Comment | Optional free text; send `0` to skip |

Broadcast **yes** locks the entire lot for **24 hours** and sends paced offers at **base + premium**. Broadcast **no** adds to open inventory only.

#### Breakeven recovery and profit stack

Each lot stays **sellable** while cumulative **fiat recovered** (trade fiat attributed by sats share) is below **acquisition cost** and selling all remaining sats at **floor** would not exceed the shortfall to acquisition.

The lot **locks before crossing** acquisition — never after — so there is **no INR profit stack**:

| At lock | Meaning |
| --- | --- |
| **Recovery** | Capped at acquisition cost when a trade would cross; otherwise actual recovered fiat |
| **Sats profit** | Sats still in the lot — unsold inventory locked as profit stack |
| **INR profit** | Always **₹0** — excess fiat from a crossing sale is not attributed to the lot |

If remaining sats at floor price would recover more than the shortfall to acquisition, the lot locks **after the last safe sale** with those sats as the profit stack (reporting only, not sellable).

| Power shortcut | `inventory add <btc> <acquisition> <base> [fiat_account] [comment]` — creates the lot immediately; when Electrum is on, the success reply includes the deposit address or the RPC error |

#### 10.4.2 Record external sale (`P2_INVENTORY_EXTERNAL_SALE`)

Off-bot BTC sales to non-whitelisted buyers (e.g. future P1). Consumes FIFO inventory, applies lot recovery, stores a row in `external_sales` for P&L.

| State flow | `P2_INVENTORY` → sats → fiat received → optional note → confirm |
| --- | --- |

| Field | Rule |
| --- | --- |
| Sats sold | Positive integer |
| Fiat received | Total fiat P2 received |
| Note | Optional free text; send `0` to skip |
| P&L | Included in net margin; separate **External sales** count in §10.6.1 |

| On success | *"✅ Recorded external sale — {sats} sats for {fiat_symbol}{fiat} (FIFO cost {fiat_symbol}{fifo_cost}). Available: {avail_sats} sats."* |
| Insufficient inventory | Re-prompt with sellable sats shortfall |

| Power shortcut | `inventory sell <sats> <fiat> [note]` |

#### 10.4.3 Edit lot floor (`P2_INVENTORY_EDIT_FLOOR`)

P2 picks a lot and sets a new floor (raise or lower). If floor < acquisition, P2 accepts a loss on open-market sales at that level.

#### 10.4.4 Remove lot (`P2_INVENTORY_REMOVE`)

| State flow | `P2_INVENTORY` → pick lot → confirm removal |
| --- | --- |

Lists lots that have **no open trade reservations** (FIFO lots with reserved sats for pending trades cannot be removed). Lots linked to a broadcast sale also cannot be removed.

```
Remove inventory lot.

Pick a lot (only lots with no open trade reservations):

{rows}

Enter lot number, or 0 to go back.
```

| Input | Action |
| --- | --- |
| `1`–`N` | Remove the numbered lot → confirm → `P2_INVENTORY` |
| lot id (when not a menu index) | Remove that lot id directly |
| `0` | `P2_INVENTORY` |

| On success | *"✅ Removed lot #{lot_id} — {sats} sats @ {fiat_symbol}{fiat_per_btc}/BTC. Available: {avail_sats} sats."* |
| Blocked | Lot not found · no sats left · reserved for open trade · linked to broadcast sale |

| Power shortcut | `inventory remove <lot_id>` — same result, skips menu |

#### 10.4.5 Lot sales (`P2_INVENTORY_LOT_SALES`)

Lists completed **Buys** and **external sales** that consumed sats from one lot. Open reservations are not shown. Buys completed before schema 0.2.8 have no lot link and will not appear.

| State flow | `P2_INVENTORY` → pick lot → sales list |
| --- | --- |

Picker includes depleted lots that still have a sale history.

```
Lot #{lot_id} — {sats}s left · acq {fiat_symbol}{acq}/BTC

1. Buy #{trade_id} {name} · {fiat} · {sats}s · {date}
2. Ext #{sale_id} {note} · {fiat} · {sats}s · {date} · void

0. Back
```

| Field | Rule |
| --- | --- |
| Buy sats | This lot's FIFO slice, not the full quote |
| Buy fiat | Pro-rata `trade_fiat × slice_sats / quote_sats` |
| External | Ledger row as recorded; voided rows stay listed with a void marker |
| Order | Newest first; list capped at 40 with a "showing N of M" footer |

| Input | Action |
| --- | --- |
| `1`–`N` | Open that lot's sales list |
| lot id (when not a menu index) | Open that lot id directly |
| `0` | `P2_INVENTORY` |

| Empty | *"No sales on this lot yet."* |

| Power shortcut | `inventory sales <lot_id>` — skip picker; `inventory sales` opens the picker |

#### 10.4.6 Archive (`P2_INVENTORY_ARCHIVE`)

Read-only list of **breakeven-locked** lots (profit stack). Not sellable; drill-down stays on §10.4.5 Lot sales.

| State flow | `P2_INVENTORY` → archive → `0` back |

```
Archive (locked lots)

{rows}

0. Back
```

| Field | Rule |
| --- | --- |
| Row | Lot id · remaining sats · recovered fiat · lock date · INR profit · sats profit |
| Order | Newest `breakeven_locked_at` first |
| Empty | *"(no locked lots)"* |

| Input | Action |
| --- | --- |
| `0` | `P2_INVENTORY` |
| other | Re-show this screen |

| Power shortcut | `inventory archive` |

### 10.5 Manage friends (`P2_CONTACTS`)

| Trigger | Main menu `3` |
| --- | --- |

```
Manage friends

1. Add
2. Default amount
3. Deactivate
4. List all
5. Announce
6. SIP
0. Back
```

| Input | Action |
| --- | --- |
| `1` | §10.5.1 Whitelist (guided) |
| `2` | Set that friend's default buy amount |
| `3` | §10.5.3 Deactivate |
| `4` | List contacts with premium, custody, referrer, default amount |
| `5` | Announce to all active friends (optional attachment) |
| `6` | Create or edit that friend's SIP. Daily SIP only if P2 custodies them |
| `0` | `P2_MAIN` |

#### 10.5.1 Whitelist (`P2_CONTACTS_WHITELIST`)

| Referral attribution | Before whitelist, P2 confirms with both P1 (referrer) and P1C that attribution is correct (Signal chat, call, or in-person) |
| Before whitelist (P2, off-bot) | For a self-custody friend, they need a wallet that can show a mainnet receive address. Custodial friends do not |

Guided steps, in order: **phone** → **nickname** → **base premium %** → **referrer** (pick a friend or `skip`) → **who holds the bitcoin** (friend vs operator) → **default trade amount** (`skip` keeps ₹10,000) → **confirm**.

`1` on the confirm step whitelists the friend, sends the welcome below, and returns to Manage friends. `0` steps backward through the prompts. Exact prompt text is `P2_WHITELIST_*` in `ivr/templates.py`.

| On success — P1 welcome | |

```
Welcome to Bitcoin Buddy via {p2_name}.

Your premium starts at {base}% (drops as you buy more over 30 days).

Text **trade** to open the buy menu. Otherwise chat normally — this is still Signal with {p2_name}.

How it works:
• After *trade*, reply with menu numbers to buy bitcoin — pay fiat, receive sats to your wallet.
• Referred friends: you earn a small commission from {p2_name}'s margin (they don't pay extra).

Any issue? Message {p2_name} directly — you're friends, sort it out.
```

| P1C whitelist | Same welcome; `referred_by` set when whitelisting with referrer phone |

| Power shortcut | `whitelist <phone> <premium%> [referrer_phone]` |

#### 10.5.2 Set base premium (`P2_CONTACTS_PREMIUM`)

**Step 1 — phone** → **Step 2 — new premium %** → **confirm** (same confirm pattern as §10.5.1 Step 4).

| Power shortcut | `premium <phone> <pct>` |

#### 10.5.3 Deactivate (`P2_CONTACTS_DEACTIVATE`)

```
Deactivate contact.

1. {name} {phone}
2. {name} {phone}
...
Or enter phone (E.164):

0. Back
```

| Input | Action |
| --- | --- |
| row digit | Confirm deactivation → remove whitelist, delete session |
| phone E.164 | Same |
| `0` | `P2_CONTACTS` |

| Deactivated P1/P1C | *"This service is unavailable. Contact {p2_name}."* |

| Power shortcut | `deactivate <phone>` |

### 10.6 Reports (`P2_REPORTS`)

| Trigger | Main menu `4` |
| --- | --- |

Monthly / administrative views — not daily settlement (use §10.3 for that).

```
Reports

1. P&L
2. Volume stats
0. Back
```

| Input | Action |
| --- | --- |
| `1` | §10.6.1 P&L |
| `2` | §10.6.2 Volume stats |
| `0` | `P2_MAIN` |

#### 10.6.1 P&L (`P2_REPORTS_PNL`)

```
P&L — choose period

1. Today
2. This week
3. This month
4. Enter month (YYYY-MM)
0. Back
```

| Input | Action |
| --- | --- |
| `1`–`3` | Show P&L for period → `P2_REPORTS` on any key |
| `4` | Prompt `YYYY-MM` → show P&L |
| `0` | `P2_REPORTS` |

#### P&L display

```
P&L — {period}

Trades completed: {count}
External sales:   {external_count}
Referral commission:      {commission}
Net margin:               {net}

Profit stack locked ({period}):
  INR:  {period_profit_inr}
  Sats: {period_profit_sats}

Profit stack (total):
  INR:  {total_profit_inr}
  Sats: {total_profit_sats}
```

Sats are primary for trade margin; fiat in parentheses is informational (converted at each trade's frozen quote base rate). **Profit stacks** show INR and sats locked when lots hit breakeven — period lines attribute locks by `breakeven_locked_at`; totals match inventory/status.

| Power shortcut | `report pnl [period]` |

#### 10.6.2 Volume stats (`P2_REPORTS_VOLUME`)

```
Volume — choose period

1. Today
2. This week
3. This month
4. Enter month (YYYY-MM)
0. Back
```

| Input | Action |
| --- | --- |
| `1`–`3` | Show volume for period → `P2_REPORTS` |
| `4` | Prompt `YYYY-MM` → show volume |
| `0` | `P2_REPORTS` |

#### Volume display

```
Volume — {period}

Total: {fiat_symbol}{total} ({trade_count} trades, {external_count} external sales)

By buyer:
{name}: {fiat_symbol}{vol} ({tier}% tier)
...

External sales:
{label}: {fiat_symbol}{vol} ({sale_count} sale(s))
...
```

Tier % is computed from that period's buy volume (informational — live pricing still uses trailing 30-day volume).

| Power shortcut | `report volume [period]` |

#### 10.6.3 Commission ledger

```
Commission — {month}

{referrer_name}:
  Accrued: {fiat_symbol}{accrued} | Paid: {fiat_symbol}{paid} | Pending: {fiat_symbol}{pending}
  Trades from circle: {count}

Total pending payout: {fiat_symbol}{total}
```

#### 10.6.4 Export CSV (`P2_REPORTS_EXPORT`)

**Step 1 — start date** (`YYYY-MM-DD`) → **Step 2 — end date** → export.

```
Export ready — {row_count} trades.
(CSV sent as file attachment if supported, else pasted summary.)

Columns: date, trade_id, buyer, fiat, sats, premium_fiat, fifo_cost, commission, net, status
```

| Note | signal-cli attachment support varies; fallback = truncated paste + *"full CSV on request from device"* |

| Power shortcut | `export <start> <end>` |

#### 10.6.5 Commission payout

```
Commission payout — {month}

Pending: {fiat_symbol}{total} across {n} referrers

1. Show payout list (pay manually in wallet)
2. View detail
0. Back
```

| Pay all | Bot lists each referrer + amount + LN address; P2 pays manually, then marks paid per referrer (post-MVP: menu or `commission paid` command) |

```
💰 {month} referral: {fiat_symbol}{amount} from {count} trades in your circle. Sent to your wallet.
```

| Missing payout address | *"{name} has no Lightning address on file. Ask them to set one."* |

| Power shortcut | `payout [YYYY-MM]` |

#### 10.6.6 Active SIPs

```
Active SIPs:

1. {name} — {fiat_symbol}{amt}/{freq} — next {date}
...

Total: {count} active
```

| Power shortcut | `sip list` |

### 10.7 Backups (`P2_BACKUPS`)

| Trigger | Main menu `6` Misc → `2` Backups |
| --- | --- |

Timestamped SQLite snapshots for off-device copy. Uses SQLite online backup (safe while the bot is running).

```
Backups

1. Take backup now
2. List all backups
0. Back
```

| Input | Action |
| --- | --- |
| `1` | Create snapshot under `{data_dir}/backups/bitcoin-buddy-YYYYMMDD-HHMMSS.db` → confirm → stay on `P2_BACKUPS` |
| `2` | §10.7.1 List all backups |
| `0` | `P2_MAIN` |

#### 10.7.1 List all backups (`P2_BACKUPS_LIST`)

```
Backups — choose one to export

1. 2026-07-20 12:30:45
2. 2026-07-18 09:01:02
...
0. Go back
```

| Input | Action |
| --- | --- |
| `1`–`N` | Export backup #N as Signal attachment to Note to Self; re-show list |
| `0` | `P2_BACKUPS` |

Empty list: *"No backups yet. Take one from the Backups menu (1)."* → `0` returns to `P2_BACKUPS`.

| Export delivery | Signal file attachment (primary). If the file is missing on disk, reply includes the absolute path instead. |
| Off-device | P2 should still copy backups + signal-cli data to encrypted storage periodically ([`Architecture.md`](Architecture.md) §15.4). |

---

## 11. Sequence diagrams

### 11.1 Buy — happy path

```mermaid
sequenceDiagram
  participant P1
  participant Bot
  participant P2
  participant Wallet as P2 wallet app

  P1->>Bot: 1 Buy
  Bot->>P1: Amount menu
  P1->>Bot: 2 ({fiat_symbol}5000)
  Bot->>Bot: Check oracle, inventory, build quote
  Bot->>P1: Quote + confirm
  P1->>Bot: 1 Confirm
  Bot->>Bot: Reserve FIFO inventory
  Bot->>P1: Paste invoice for N sats
  P1->>Bot: lnbc...
  Bot->>Bot: Validate amount
  Bot->>P1: Fiat payment details + 1-day timer
  P1->>Bot: 1 Fiat sent
  Bot->>P2: Alert #id — reply 1 to confirm
  P2->>Bot: 1
  Bot->>P2: BOLT11 + pay manually · reply 1 when paid
  P2->>Wallet: pay invoice
  P2->>Bot: 1
  Bot->>P1: Done + volume update
  Bot->>Bot: Consume inventory, accrue commission
```

### 11.2 Buy — manual LN retry

```mermaid
sequenceDiagram
  participant P1
  participant Bot
  participant P2
  participant Wallet as P2 wallet app

  P2->>Bot: 1
  Bot->>P2: BOLT11 + pay manually · reply 1 when paid
  P2->>Wallet: pay attempt fails
  P2->>Bot: 2
  Bot->>P1: Paste NEW invoice same sats
  P1->>Bot: new lnbc...
  P2->>Wallet: pay new invoice
  P2->>Bot: 1
  Bot->>P1: Done
```

### 11.3 SIP installment

```mermaid
sequenceDiagram
  participant Scheduler
  participant Bot
  participant P1
  participant P2

  Scheduler->>Bot: SIP due for P1
  Bot->>Bot: Build quote, check inventory
  Bot->>P1: SIP quote + confirm/skip
  P1->>Bot: 1 Confirm
  Bot->>Bot: Reserve inventory, create trade
  Bot->>P1: Paste invoice
  Note over P1,P2: Continues as normal buy flow
```

### 11.4 Referral onboarding

```mermaid
sequenceDiagram
  participant P1 as P1_referrer
  participant Friend as P1C_friend
  participant P2
  participant Bot

  P1->>Friend: Intro on Signal
  P1->>P2: Friend wants to join (referrer = P1)
  P2->>P1: Confirm referral attribution?
  P2->>Friend: Confirm referral attribution?
  P2->>Bot: whitelist friend 3 +referrer
  Bot->>Friend: Welcome message
  Friend->>Bot: First buy flow
  Bot->>Friend: One-time referral consent
```

---

## 12. Unhappy paths — global reference

### 12.1 P1 buy flow

| # | Trigger | Bot response | Recovery |
| --- | --- | --- | --- |
| E1 | Invalid menu input | Re-prompt current state | User retries |
| E2 | Amount out of range | Error message | Re-enter amount |
| E3 | Oracle stale | No quote; main menu | Wait / retry later |
| E4 | Insufficient inventory | Error at quote | Smaller amount or later |
| E5 | Wrong invoice amount | Re-prompt invoice | Max 5 retries then cancel |
| E6 | Invalid invoice | Re-prompt | Max 5 retries |
| E7 | Fiat payment 1-day timeout | Auto-cancel, release inventory | New buy |
| E8 | P2 cancel after fiat payment | Cancel notice | Social resolution with P2 |
| E9 | LN pay fail (P2 menu `2` or `failed`) | Ask P1 for new invoice | Max 3 retries |
| E10 | Gating trade exists (invoice, fiat window, awaiting P2, or failed LN) | Block new buy/SIP confirm | Complete that step or wait. Payout-wait (`awaiting_ln_pay` / `awaiting_onchain_batch`) does not block. |
| E11 | Cancel after fiat is sent | Blocked | Message P2 directly |

### 12.2 P2 operations

| # | Trigger | Bot response |
| --- | --- | --- |
| O1 | confirm / menu action on unknown id | Unknown trade |
| O2 | action wrong state | State error |
| O3 | inventory add invalid input | Re-prompt guided step |
| O4 | floor above spot | Warning, still saved |
| O5 | payout no LN address | Skip referrer, notify P2 |

### 12.3 SIP

| # | Trigger | Action |
| --- | --- | --- |
| S1 | P1 skip installment | Schedule next, notify P2 |
| S2 | P1 no response 24h | Skip, notify both |
| S3 | Inventory insufficient | Skip, notify both |
| S4 | Oracle stale | Defer, notify P2 |

---

## 13. Notifications (P2 alerts)

P2 alerts are **mini-menus**: the operator replies with a digit. Each option maps to the same action as §10.3.1 or the main menu. Power commands (§10.1) also work but are not shown as the primary instruction.

| Event | Message to P2 | Input |
| --- | --- | --- |
| Fiat payment marked sent | See §13.1 | `1` confirm · `2` open Pending · `3` cancel · `0` main menu |
| After fiat confirm — pay address | Electrum on and on-chain: queued for batch (§13 note). Otherwise manual pay, then mark paid | `1` mark paid · `2` payment failed · `0` main menu |
| Fiat payment timeout | `#{id} auto-cancelled (Fiat payment timeout)` | Informational |
| LN fail (system) | See §13.3 | `1` mark paid · `2` payment failed · `0` main menu |
| Low inventory | See §13.4 | `1` add inventory · `0` dismiss |
| SIP skipped | `SIP skipped: {name} — {reason}` | Informational |
| New whitelist welcome sent | `{name} whitelisted at {premium}%` | Informational |
| SLA nudge (optional) | `#{id} {name} — awaiting confirm ({age})` + §13.1 options | Same as §13.1 |

### 13.1 Fiat marked sent

```
#{id} {name} — fiat payment {fiat_symbol}{fiat_amount} marked sent.

1. Confirm received
2. View in Pending
3. Cancel trade
0. Main menu
```

| Input | Action |
| --- | --- |
| `1` | = `confirm {id}` |
| `2` | Pending list with trade `{id}` highlighted or pre-selected |
| `3` | = `cancel {id}` if allowed |
| `0` | `P2_MAIN` |

### 13.2 Pay Lightning (after confirm)

```
#{id} — pay {quote_sats} sats to {name}'s wallet.

{bolt11}

1. Mark paid
2. Payment failed
0. Main menu
```

| Input | Action |
| --- | --- |
| `1` | = `paid {id}` |
| `2` | = `failed {id}` |
| `0` | `P2_MAIN` |

### 13.3 LN fail

```
#{id} LN pay failed for {name}.

1. Mark paid (if you succeeded anyway)
2. Payment failed — ask buyer for new invoice
0. Main menu
```

| Input | Action |
| --- | --- |
| `1` | = `paid {id}` |
| `2` | = `failed {id}` |
| `0` | `P2_MAIN` |

### 13.4 Low inventory

```
⚠ Inventory below {threshold} sats ({avail} left).

1. Add inventory
0. Dismiss
```

| Input | Action |
| --- | --- |
| `1` | Inventory → §10.4.1 Add lot |
| `0` | No action |

---

## 14. Bot restart and persistence

| Store | SQLite |
| --- | --- |

| Persisted | Trades · reservations · SIP schedules · conversation states |
| --- | --- |

#### On restart

| Step | Action |
| --- | --- |
| 1 | Resume fiat payment expiry timers from stored deadlines |
| 2 | Re-send pending P1 prompts if mid-flow (optional, once) |
| 3 | P2 `pending` reflects accurate state |

| Guarantee | No trade data lost on crash |

---

## 15. Unknown / deactivated senders

| Sender | Message | Further interaction |
| --- | --- | --- |
| Not whitelisted | *(no reply — message ignored)* | None |
| Deactivated | *"This service is unavailable. Contact {p2_name}."* | None |

---

## 16. Appendix — conversation states

| State ID | Role | Valid inputs | Next states |
| --- | --- | --- | --- |
| `P1_MAIN` | P1 | 1–8 | Buy, Sell, SIP, History, Refer, Price, FAQ; 8 → Inactive |
| `P1_FAQ` | P1 | 0–2 | Premium info, Privacy info; 0 → P1_MAIN |
| `P1_BUY_AMOUNT` | P1 | 0–5 | P1_BUY_QUOTE, P1_MAIN |
| `P1_BUY_QUOTE` | P1 | 0–2 | P1_BUY_INVOICE, P1_BUY_AMOUNT, P1_MAIN |
| `P1_BUY_INVOICE` | P1 | mainnet address, 0 | P1_BUY_FIAT, P1_MAIN. Skipped when `p2_custody` |
| `P1_BUY_FIAT` | P1 | 1, 0 | P1_BUY_WAIT_P2, P1_MAIN |
| `P1_BUY_WAIT_P2` | P1 | (blocked) | P1_BUY_AWAITING_LN, P1_MAIN |
| `P1_BUY_AWAITING_LN` | P1 | (blocked) | P1_MAIN |
| `P1_SIP_MENU` | P1 | 0–4 | SIP substates, P1_MAIN |
| `P1_SIP_INSTALLMENT` | P1 | 0–2 | P1_BUY_INVOICE, P1_MAIN |
| `P1_HISTORY` | P1 | 0–N, CSV import, clear options, stop-extended if enabled | P1_MAIN, `P1_HISTORY_IMPORT`, `P1_HISTORY_CLEAR_CONFIRM` |
| `P1_HISTORY_CLEAR_CONFIRM` | P1 | `1`, `0` (two steps) | `P1_HISTORY`, `P1_MAIN` |
| `P1_HISTORY_IMPORT` | P1 | CSV text, `0` | `P1_HISTORY_IMPORT_CONFIRM`, `P1_HISTORY` |
| `P1_HISTORY_IMPORT_CONFIRM` | P1 | `1`, `0` | `P1_HISTORY`, `P1_HISTORY_IMPORT` |
| `P2_MAIN` | P2 | 1–6, plus 7–8 when Electrum shows them | Pending, Inventory, Friends, Reports, Status, Misc, Wallet, on-chain queue |
| `P2_PENDING` | P2 | 0–N (trade rows) | `P2_PENDING_DETAIL`, `P2_MAIN` |
| `P2_PENDING_DETAIL` | P2 | comment text / `0`, then 0–4 (state-dependent) | `P2_PENDING`, actions per §10.3.1 |
| `P2_INVENTORY` | P2 | 0–4 | `P2_INVENTORY_ADD`, `P2_INVENTORY_EXTERNAL_SALE`, `P2_INVENTORY_REMOVE`, `P2_MAIN` |
| `P2_INVENTORY_ADD` | P2 | amount, deposit (Electrum on), acquisition, base, fiat account, 0–1 confirm | `P2_INVENTORY` |
| `P2_INVENTORY_EXTERNAL_SALE` | P2 | sats, fiat, note, 0–1 confirm | `P2_INVENTORY` |
| `P2_INVENTORY_REMOVE` | P2 | lot index or id, 0 | `P2_INVENTORY` |
| `P2_CONTACTS` | P2 | 0–6 | Add, default amount, deactivate, list, announce, SIP |
| `P2_CONTACTS_WHITELIST` | P2 | phone, premium, referrer, 0–1 | `P2_CONTACTS` |
| `P2_CONTACTS_PREMIUM` | P2 | phone, premium, 0–1 | `P2_CONTACTS` |
| `P2_CONTACTS_DEACTIVATE` | P2 | row or phone, 0 | `P2_CONTACTS` |
| `P2_REPORTS` | P2 | 0–2 | report substates, `P2_MAIN` |
| `P2_REPORTS_PNL` | P2 | 0–4, YYYY-MM | `P2_REPORTS` |
| `P2_REPORTS_VOLUME` | P2 | 0–4, YYYY-MM | `P2_REPORTS` |
| `P2_REPORTS_EXPORT` | P2 | dates, 0 | `P2_REPORTS` |
| `P2_MISC` | P2 | 0–5 | Analytics export, backups, signal-cli update, info, Electrum toggle |
| `P2_WALLET` | P2 | 0–4 | Balance, receive, on-chain queue, withdraw. Electrum on only |
| `P2_ONCHAIN_PAYOUTS` | P2 | 0–2 | Broadcast Electrum batch, or mark one trade paid |
| `P2_CONTACTS_SIP` | P2 | friend row, then amount / frequency / start | Friends menu |
| `P2_ANNOUNCE` | P2 | message text, optional file | Friends menu |
| `P2_BACKUPS` | P2 | 0–2 | `P2_BACKUPS_LIST`, Misc |
| `P2_BACKUPS_LIST` | P2 | 0–N (backup rows) | `P2_BACKUPS` |
| `P2_STATUS` | P2 | any input | `P2_MAIN` |
| Alert context | P2 | 0–3 per §13 | Same as §10.3.1 / `P2_MAIN` |

### Trade status enum

| Status | Meaning |
| --- | --- |
| `quoted` | Quote shown, not confirmed |
| `confirmed` | Inventory reserved |
| `awaiting_invoice` | Waiting for a mainnet address (self-custody only) |
| `awaiting_fiat` | Invoice OK, Fiat payment window open |
| `awaiting_p2` | P1 marked Fiat sent |
| `awaiting_inventory` | Quote confirmed; not enough sellable sats yet |
| `awaiting_ln_pay` | P2 confirmed fiat; paying the address manually (name is historical) |
| `awaiting_onchain_batch` | P2 confirmed fiat; output is queued for Electrum |
| `complete` | Done |
| `cancelled` | Cancelled (P1, P2, or timeout) |
| `failed_ln` | LN failed after retries; manual resolution |

---

## 17. Open items (implementation phase)

> Shared with [`Idea.md`](Idea.md) §8 where noted.

| Item | Idea ref |
| --- | --- |
| Oracle source + staleness tuning | §8 #3 |
| CSV delivery via Signal attachment vs paste | — |
| Referrer LNURL-pay setup at onboarding | §8 #7 |
| Hindi / localized string tables | — |
| Low-inventory threshold default (e.g. < 500k sats) | §8 #8 |

---

*Document version: 1.5 — high-level sync with app 0.5.3 (October 2026). Message copy: `ivr/templates.py`.*
