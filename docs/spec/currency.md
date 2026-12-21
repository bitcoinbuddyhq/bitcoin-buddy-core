# Desk currency

## Pick the desk currency

A desk sells for rupees or for US dollars. Until P2 picks, the desk currency is rupees. Every figure and literal in another spec is for a rupee desk. This spec states what differs on a dollar desk.

P2 picks the desk currency on Desk `6` Currency ([menu](menu.md)). BB changes it only while no inventory lot and no P1 is recorded, including a deactivated P1, because a recorded fiat amount would change meaning under it ([ADR-0083](../adr/0083-one-currency-per-desk.md)). A change sets the default minimum buy to the lowest default minimum buy of the new currency, because a minimum set in the other currency can be outside the new range. A change drops the kept spot, because that spot is in the other currency ([sale](sale.md#spot)). Picking the currency the desk already has changes nothing.

## Dollar figures

A dollar desk's buy amounts are the rupee amounts divided by 50, so a first buy stays small. Its price range is the range a dollar spot falls in.

| Figure | Rupee desk | Dollar desk |
| --- | --- | --- |
| Lowest default minimum buy | 1,000 | 20 |
| Maximum buy | 50,000 | 1,000 |
| Buy `1` to `4` | 2,500, 5,000, 10,000, 25,000 | 50, 100, 200, 500 |
| Volume adjustment +3% | Under 5,000 | Under 100 |
| Volume adjustment +1% | 5,000 up to under 10,000 | 100 up to under 200 |
| Volume adjustment 0 | 10,000 up to under 25,000 | 200 up to under 500 |
| Volume adjustment −0.25% | 25,000 through 50,000 | 500 through 1,000 |
| Volume adjustment −0.5% | Above 50,000 | Above 1,000 |
| Price per bitcoin that Record a lot and spot take | 100,000 to 100,000,000 | 1,000 to 10,000,000 |

A dollar desk shows a fiat amount as `$` and that amount grouped in thousands, as in `$75,000`, with no space after `$`. A prompt's example is the rupee example divided by 50 for a fiat amount, and by 100 for a price per bitcoin:

| Prompt | Rupee example | Dollar example |
| --- | --- | --- |
| Default minimum buy | `like 2,500` | `like 50` |
| Other amount, default trade amount, fiat received | `like 10,000` | `like 200` |
| Fiat account cap | `like 40,000` | `like 800` |
| Payment slot | `like 5,000` | `like 100` |
| Acquisition price | `like 92,00,000` | `like 92,000` |
| Base price | `like 95,00,000` | `like 95,000` |

The fiat account prompt of a dollar desk gives `such as a Zelle email or ACH bank details` as its example.

## Dollar spot

On a dollar desk, the price oracle asks Coinbase for spot in US dollars, and asks Kraken when Coinbase gives none. Coinbase gives the `price` of its BTC-USD ticker, which is its latest trade. Kraken gives the latest trade price of its XBTUSD ticker. Each follows the rules for CoinDCX and Zebpay in [sale](sale.md#spot), with the dollar price range. Coinbase gives none when its trade is at least 5 minutes old or has no time. Kraken's ticker has no time. Coinbase's answer does not name its market, so BB trusts the market its request names. A rupee desk does not ask Coinbase or Kraken, and a dollar desk does not ask CoinDCX or Zebpay.

## Phone's calendar

A date BB shows is on the phone's local calendar, in the phone's time zone at that time. This holds on both desks. The clock port reads the phone's offset from UTC. Outside the case in the a-dollar-desk seam that sets it, the phone's clock is 5 hours 30 minutes ahead of UTC, and the times in every other spec are its times.

## Seams

### Message: Currency

P2 sends `6` on Desk, then a digit on Currency.

This runs with Code item `dollar-desk` ([roadmap](../roadmap.md)).

Given P2 on Desk, `6` shows Currency:

```
Currency: rupees
1. Rupees
2. US dollars
0. Go back
```

`0` shows Desk. `9` repeats it. Given no inventory lot and no P1, `2` replies `Currency set to US dollars.`, then Desk, and Currency then shows `Currency: US dollars` on its first line. `1` there replies `Currency set to rupees.`, then Desk. Standing alone, on a rupee desk, `1` replies `Currency set to rupees.`, then Desk. BB restarts on Currency, and `2` replies `Currency set to US dollars.`, then Desk.

Given no inventory lot and no P1, with the default minimum buy `2500`, `2` sets the default minimum buy to `20`. Given spot 8,000,000 per bitcoin kept after Desk `1` Status, `2` drops it, and Desk `1` then shows Status with spot that the price oracle fake counts as a second fetch.

Standing alone, given a fresh desk, `2` makes no backup or reminder due: the backup-due command 1 hour later queues nothing.

Standing alone, P2 sets the default minimum buy to `2500` on a fresh desk, and the backup-due command 1 hour later queues the reminder. `2` on Currency 1 hour after that clears the default minimum buy, which is a change ([backup](backup.md)): the backup-due command 1 hour after `2` queues `No backup sent. Set the backup key and the backup holder in Desk → Backups.` to P2.

Given one recorded inventory lot, `2` repeats Currency with `The currency is fixed once a lot or a friend is recorded.` on the line above it, and the desk currency stays rupees. Standing alone, given one P1, deactivated, and no inventory lot, `2` does the same.

### Message: a dollar desk

P2 or a P1 sends a message on a desk whose currency is US dollars.

This runs with Code item `dollar-desk` ([roadmap](../roadmap.md)).

Given a dollar desk with no inventory lot, Desk `2` prompts:

```
Enter the default minimum buy, like 50.
0. Go back
```

`19` repeats it with `That is below the lowest default minimum buy of $20.` on the line above. `1001` repeats it with `That is above the maximum buy of $1,000.` on the line above. `50` replaces the default minimum buy with `50`, and replies `Default minimum buy set.`, then Desk.

Inventory `1` prompts `1/7 Enter the sats to sell.` `2000000` prompts `2/7 Enter the acquisition price per bitcoin, like 92,000.` `999` repeats it with `A price is from $1,000 to $10,000,000 per bitcoin.` on the line above, and `10000001` does the same. `75000` prompts `3/7 Enter the base price per bitcoin, like 95,000.` `80000` shows `4/7 How is this lot paid?`, and `1` prompts `4/7 Enter the fiat account that receives payment, such as a Zelle email or ACH bank details.` `p2-bank@fixture` shows the offered menu, `2` Not offered shows the comment menu, and `2` Skip shows:

```
7/7 Confirm this lot.
Net sats: 2,000,000
Acquisition price: $75,000 per bitcoin
Purchase cost: $1,500
Base price: $80,000 per bitcoin
Fiat account: p2-bank@fixture
Not offered
No comment
1. Confirm
0. Go back
```

`1` records the dollar lot, which is open.

Given the dollar lot open, spot 80,000 per bitcoin, and a P1 with base premium 4% and no completed purchase, P1 main `2` replies:

```
Spot: $80,000 per bitcoin
Your price: $85,600 per bitcoin
Your premium: 7%
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat
```

P1 main `1` shows:

```
1. $50
2. $100
3. $200
4. $500
5. Other amount
0. Go back
```

Buy `1` shows `$50 — 58,411 sats at $85,600 per bitcoin` and `Your premium: 7%`. Buy `2` shows `$100 — 119,047 sats at $84,000 per bitcoin` and `Your premium: 5%`. Buy `3` shows `$200 — 240,384 sats at $83,200 per bitcoin` and `Your premium: 4%`. Buy `4` shows `$500 — 602,409 sats at $83,000 per bitcoin` and `Your premium: 3.75%`. Other amount prompts `Enter the amount, like 200.` `1000` shows `$1,000 — 1,204,819 sats at $83,000 per bitcoin`. `1001` says `That is above the maximum available of $1,000.`, with `2. Change amount` and `0. Go back` on the lines below it.

Given the phone's clock 5 hours behind UTC, and a P1's completed purchase of fiat 100 and 119,047 sats at price 84,000 per bitcoin whose fiat P2 confirmed at 04:59:59 UTC on 1 January 2027, P1 main `3` shows the row `$100 — 119,047 sats at $84,000 per bitcoin, 31 Dec 2026`. Standing alone, P2 confirmed it one second later, and the row ends in `1 Jan 2027`.

### Message: spot from Coinbase and Kraken

A P1 with base premium 4% opens Check bitcoin price ([menu](menu.md)), with no spot kept. The HTTP price oracle runs real, against a fake CoinDCX, a fake Zebpay, a fake Coinbase, and a fake Kraken on loopback. Each fake answers only the request its exchange takes, with status 404 for any other, and counts the requests it reads.

This runs with Code item `dollar-desk` ([roadmap](../roadmap.md)).

On a dollar desk, in each case, the fake Kraken's latest trade is at 100,000 per bitcoin, and the fake Coinbase's ticker time is when the P1 sends the message, unless the case says otherwise. Given the fake Coinbase's price at 80,000 per bitcoin, the screen shows `Spot: $80,000 per bitcoin`, and the fake Kraken, the fake CoinDCX, and the fake Zebpay count no request. Standing alone, that price is 80,000.5 per bitcoin, and the screen shows `Spot: $80,001 per bitcoin` and `Your price: $85,601 per bitcoin`. Standing alone, it is 1,000 per bitcoin, and the screen shows `Spot: $1,000 per bitcoin`. Standing alone, it is 10,000,000 per bitcoin, and the screen shows `Spot: $10,000,000 per bitcoin`. Standing alone, the ticker time is 1 millisecond less than 5 minutes before the P1's message, and the screen shows `Spot: $80,000 per bitcoin`.

In each of these cases, standing alone, the fake Coinbase gives none, and the screen shows `Spot: $100,000 per bitcoin`: it answers status 503; it answers status 200 with an HTML page; its price is 999 per bitcoin; its price is 10,000,001 per bitcoin; its ticker time is 5 minutes before the P1's message; its ticker has no time; its ticker has no price.

Standing alone, the fake Coinbase answers status 503 and the fake Kraken's latest trade is at 100,000.5 per bitcoin, and the screen shows `Spot: $100,001 per bitcoin`. Standing alone, both answer status 503, and the screen says `There is no price now.` Standing alone, the fake Coinbase answers status 503 and the fake Kraken's ticker is for XETHZUSD, at 3,000, and the screen says `There is no price now.`

On a rupee desk, given the fake CoinDCX's latest trade at 8,000,000 per bitcoin, made when the P1 sends the message, the screen shows `Spot: Rs. 80,00,000 per bitcoin`, and the fake Coinbase and the fake Kraken count no request.
