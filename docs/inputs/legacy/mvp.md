# Bitcoin Buddy MVP

Scope reference for P1/P2 menus and operator reports. Full behavior: [`Functional.md`](Functional.md).

---

## P1 main menu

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

| # | Action | MVP |
|---|--------|-----|
| 1 | Buy Bitcoin | ✅ |
| 2 | Sell Bitcoin | Later |
| 3 | Setup SIP | Later |
| 4 | My purchase history | ✅ |
| 5 | Refer a friend | Later |
| 6 | Check BTC Price | ✅ |
| 7 | FAQ | ✅ |
| 8 | Back to chat (exit bot session) | ✅ |

---

## P2 main menu

```
Bitcoin Buddy

1. Pending trades ({count})
2. Inventory ({count})
3. Manage friends ({count})
4. Reports
5. Status
6. Misc
```

Electrum plugin on adds `7. Wallet`. A non-empty on-chain queue also adds `8. On-chain payouts ({count})`.

| # | Action |
|---|--------|
| 1 | Pending trades |
| 2 | Inventory |
| 3 | Manage friends |
| 4 | Reports |
| 5 | Status |
| 6 | Misc (analytics export, backups, signal-cli update, info, Electrum on/off) |
| 7 | Wallet — only when Electrum is on |
| 8 | On-chain payout batch — only when Electrum is on and the queue is non-empty |

---

### 2. Inventory

```
1. Add lot
2. Record external sale
3. Remove lot
4. Refresh
5. Remove external sale
6. Lot sales
7. Archive
0. Back
```

---

### 3. Manage friends

```
1. Add
2. Default amount
3. Deactivate
4. List all
5. Announce
6. SIP
0. Back
```

Add-friend asks phone, nickname, premium, referrer, who holds the bitcoin (self-custody vs operator custody), and a default trade amount. Daily SIP is only for friends the operator custodies.

---

### 4. Reports

```
1. P&L
2. Volume stats
0. Back
```

#### 4.1 P&L

Period picker: Today · This week · This month · Enter month (YYYY-MM).

```
P&L — {period}

Trades completed: {count}
Referral commission:      {commission}
Net margin:               {net}

Profit stack locked ({period}):
  INR:  {period_profit_inr}
  Sats: {period_profit_sats}

Profit stack (total):
  INR:  {total_profit_inr}
  Sats: {total_profit_sats}
```

- **Net margin** — cash profit on completed trades in the period (after FIFO cost and referral commission).
- **Profit stack** — sats locked when lots stop selling before crossing acquisition (`INR` line is always ₹0). Matches Inventory / Status.

#### 4.2 Volume stats

Trailing 30 days — total fiat volume and breakdown by buyer.

---

## Referral / profit sharing (MVP policy)

| Earnings | Who | When |
|----------|-----|------|
| Referral commission | Referring P1 | Each completed trade from their referred P1C — **% of premium** from P2 margin |
| Sats profit stack | P2 | Lot locks before crossing acquisition — unsold sats in the lot |

**MVP rule:** Referrers earn on **flow** (premium per referred trade). P2 keeps the **sats profit stack** at lot lock (INR stack is always zero — lots lock before acquisition is crossed). Single-level referrals only; commission is not added to the buyer price.

**Settlement:** self-custody buyers paste a mainnet address. Lightning invoices are rejected. Electrum off: P2 pays that address and `paid`. Electrum on: the trade queues for a batch. Custodial friends skip the address and complete when fiat is confirmed.

### Commission payout (off-bot for MVP)

The bot **accrues** referral commission when a referred buyer’s trade completes. It does **not** pay referrers automatically and there is **no payout menu** in MVP Reports.

| In-bot (MVP) | Off-bot (P2 manual) |
|--------------|---------------------|
| Accrue commission per completed referred trade | Pay referrers in Lightning (or agreed rail) |
| Show **total** referral commission in P&L for the period | Reconcile who is owed what (Signal, spreadsheet, or DB if needed) |
| Whitelist with referrer attribution at add-friend time | Collect payout invoice / address from referrer |
| — | Mark settled outside the bot (no `payout` / “mark paid” command in MVP) |

**Operator workflow:** Use P&L **Referral commission** as the period total owed out of P2 margin. Pay each referring P1 directly (wallet app + Signal). Post-MVP: commission ledger, payout list, LN address on contact, and mark-paid in-bot.

Power commands (optional): `whitelist`, `deactivate`, `premium`, `confirm`, `paid`, `failed`, `cancel`, `inventory` (add / sell / remove / void-sale / sales / archive), `report pnl`, `report volume`, `status`, `sip list`. There is no `payout` or `commission` command.
