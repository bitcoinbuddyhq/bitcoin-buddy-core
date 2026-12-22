# Desk currency

## Set up a fresh desk

A fresh desk asks P2 for three choices: the desk currency, the default minimum buy, and the base premium range. P2's first message, whatever it says, shows the welcome with the first choice. An accepted answer shows the next choice, and the last one shows the P2 main menu.

P2 has to make the first choice, because no other screen opens before it. The other two are the set-the-default-minimum-buy command ([default minimum buy](minimum-buy.md)) and the set-the-base-premium-range command ([P1](p1.md#set-the-base-premium-range)). Each takes and rejects what its Desk prompt does ([menu](menu.md)), and makes a backup due as that prompt does ([backup](backup.md)). `menu` on either shows the P2 main menu, and what P2 did not set stays what it is before P2 sets it. BB does not ask again. P2 sets both later in Desk.

2/3 has no `0. Go back`, because the desk currency cannot change. `0` there is a fiat amount, below the lowest default minimum buy. `0` on 3/3 shows 2/3.

## Pick the desk currency

A desk sells for rupees or for US dollars. P2 picks the desk currency once, as the first of a fresh desk's three choices, and it never changes after that, because a recorded fiat amount would change meaning under it ([ADR-0083](../adr/0083-one-currency-per-desk.md)). Until P2 picks, each message from P2 shows the pick, and only the first also shows the welcome. A digit picks only once BB has shown the pick. No other screen opens, so no lot, P1, or default minimum buy is recorded before it. Picking is not a change that makes a backup due ([backup](backup.md)).

Every case in another spec starts on a desk where P2 picked rupees, and its figures and literals are for a rupee desk. This spec states what differs on a dollar desk.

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

The fiat account prompt of a dollar desk gives `such as a Zelle email or ACH bank details` as its example. The Signal number prompt of Friends Add gives `like +1 202 555 0123`, a number reserved for fiction, in place of `like +91 00000 00000`.

## Dollar spot

On a dollar desk, the price oracle asks Coinbase for spot in US dollars, and asks Kraken when Coinbase gives none. Coinbase gives the `price` of its BTC-USD ticker, which is its latest trade. Kraken gives the latest trade price of its XBTUSD ticker. Each follows the rules for CoinDCX and Zebpay in [sale](sale.md#spot), with the dollar price range. Coinbase gives none when its trade is at least 5 minutes old or has no time. Kraken's ticker has no time. Coinbase's answer does not name its market, so BB trusts the market its request names. A rupee desk does not ask Coinbase or Kraken, and a dollar desk does not ask CoinDCX or Zebpay.

## Phone's calendar

A date BB shows is on the phone's local calendar: the time it dates, in the time zone the phone has when BB shows it. After P2 changes the phone's time zone, a date near midnight can move a day. This holds on both desks. The clock port reads the phone's offset from UTC. Outside the case in the a-dollar-desk seam that sets it, the phone's clock is 5 hours 30 minutes ahead of UTC, and the times in every other spec are its times.

## Seams

### Message: set up a fresh desk

P2 sends a message on a fresh desk, then answers each choice.

This runs with Code item `dollar-desk` ([roadmap](../roadmap.md)).

Given a fresh desk, `hello` shows the welcome and the first choice:

```
Welcome to Bitcoin Buddy.

Cypherpunks write code. You get to run it.

This desk lives on your phone and answers only to you. No company in the middle, no server in the cloud. Just your keys, your friends, and your word.

Three choices set it up.

1/3 Pick the desk currency. It cannot be changed later.

1. US dollars
2. Indian rupees
```

Standing alone, `menu`, `1`, and `2` each show the same as the first message, and pick nothing. After it, `hello`, `9`, `0`, and `menu` each show only the first choice:

```
1/3 Pick the desk currency. It cannot be changed later.

1. US dollars
2. Indian rupees
```

`2` replies:

```
Desk currency set to Indian rupees.
2/3 Enter the default minimum buy, like 2,500. You can change it later in Desk.
```

`2500` replaces the default minimum buy with `2500`, and replies:

```
Default minimum buy set.
3/3 Enter the lowest and the highest base premium you give a friend, like 1 to 5. You can change them later in Desk.

0. Go back
```

`0` there shows `2/3 Enter the default minimum buy, like 2,500. You can change it later in Desk.` with no line above it. `2 to 8` on 3/3 sets the base premium range to 2% through 8%, and replies:

```
Your desk is ready. Add a friend in Friends, and record a lot in Inventory.

1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk
```

`1` then replies `There is no open sale.` above that menu.

Standing alone, `1` on the pick replies `Desk currency set to US dollars.`, then `2/3 Enter the default minimum buy, like 50. You can change it later in Desk.` on the line below it.

On 2/3 of a rupee desk, `999` and `0` each repeat the prompt with `That is below the lowest default minimum buy of Rs. 1,000.` on the line above. `50001` repeats it with `That is above the maximum buy of Rs. 50,000.` on the line above, and `abc` with `That was not accepted.` Each of those leaves `1000`. On 3/3, `0.5 to 5` repeats the prompt with `Base premiums go from 1% to 20%.` on the line above, and `5 to 1` and `abc` each with `That was not accepted.` Each of those leaves 1% through 5%.

`menu` on 2/3 shows the P2 main menu. The default minimum buy stays `1000`, and the base premium range stays 1% through 5%. Standing alone, `menu` on 3/3 shows the P2 main menu after `2500` on 2/3. The default minimum buy stays `2500`, and the base premium range stays 1% through 5%. After either, `hello` shows the P2 main menu.

BB restarts on the pick, and `1` replies as above. Standing alone, BB restarts on 2/3, and `2500` replies as above. Standing alone, BB restarts on 3/3, and `2 to 8` replies as above.

Given US dollars picked, the set-the-desk-currency command for rupees records nothing, and the desk currency stays US dollars.

Given no backup key and no backup holder, `1` on the pick makes no backup or reminder due: the backup-due command 1 hour later queues nothing. Standing alone, `2500` on 2/3 at 1 March 10:00 makes a reminder due: the backup-due command queues nothing at 10:59, and one reminder at 11:00. `2 to 8` on 3/3 at 12:00 makes the next one due: the backup-due command queues nothing at 12:59, and one reminder at 13:00.

### Message: a dollar desk

P2 or a P1 sends a message on a desk whose currency is US dollars.

This runs with Code item `dollar-desk` ([roadmap](../roadmap.md)).

Given a dollar desk with no inventory lot, Desk `2` prompts:

```
Enter the default minimum buy, like 50.

0. Go back
```

`19` repeats it with `That is below the lowest default minimum buy of $20.` on the line above. `1001` repeats it with `That is above the maximum buy of $1,000.` on the line above. `50` replaces the default minimum buy with `50`, and replies `Default minimum buy set.`, then Desk.

Friends `1` prompts `1/8 Enter the Signal number, with the country code, like +1 202 555 0123.`, with `0. Go back` below it.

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
Your price: $83,200 per bitcoin, at your base premium
Base premium: 4%
Premium now: 7%, on a 30-day volume of $0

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

Buy `1` shows `Amount: $50`, `You receive: 58,411 sats`, `Spot: $80,000 per bitcoin`, `Your price: $85,600 per bitcoin`, and `Your premium: 7%`. Each other amount shows that spot too. Buy `2` shows `Amount: $100`, `You receive: 119,047 sats`, `Your price: $84,000 per bitcoin`, and `Your premium: 5%`. Buy `3` shows `Amount: $200`, `You receive: 240,384 sats`, `Your price: $83,200 per bitcoin`, and `Your premium: 4%`. Buy `4` shows `Amount: $500`, `You receive: 602,409 sats`, `Your price: $83,000 per bitcoin`, and `Your premium: 3.75%`. Other amount prompts `Enter the amount, like 200.` `1000` shows `Amount: $1,000`, `You receive: 1,204,819 sats`, and `Your price: $83,000 per bitcoin`. `1001` says `That is above the maximum buy of $1,000.`, with `2. Change amount` and `0. Go back` on the lines below it.

For that P1, FAQ `1` shows the volume adjustments as `Under $100: +3%, so 7%`, `$100 to under $200: +1%, so 5%`, `$200 to under $500: no change, so 4%`, `$500 to $1,000: −0.25%, so 3.75%`, and `Above $1,000: −0.5%, so 3.5%`, and `Your 30-day volume: $0`.

Given that P1 in custody mode, and P2's confirmation of the fiat of that P1's sale of 500, the message to that P1 shows `Amount: $500`, `30-day volume: $500`, and `$501 more in the next 30 days drops your premium to 3.5%.`

Given the phone's clock 5 hours behind UTC, and a P1's completed purchase of fiat 100 and 119,047 sats at price 84,000 per bitcoin whose fiat P2 confirmed at 04:59:59 UTC on 1 January 2027, P1 main `3` shows the row `$100 — 119,047 sats at $84,000 per bitcoin, 31 Dec 2026`. Standing alone, P2 confirmed it one second later, and the row ends in `1 Jan 2027`.

### Message: spot from Coinbase and Kraken

A P1 with base premium 4% opens Check bitcoin price ([menu](menu.md)), with no spot kept. The HTTP price oracle runs real, against a fake CoinDCX, a fake Zebpay, a fake Coinbase, and a fake Kraken on loopback. Each fake answers only the request its exchange takes, with status 404 for any other, and counts the requests it reads.

This runs with Code item `dollar-desk` ([roadmap](../roadmap.md)).

On a dollar desk, in each case, the fake Kraken's latest trade is at 100,000 per bitcoin, and the fake Coinbase's ticker time is when the P1 sends the message, unless the case says otherwise. Given the fake Coinbase's price at 80,000 per bitcoin, the screen shows `Spot: $80,000 per bitcoin`, and the fake Kraken, the fake CoinDCX, and the fake Zebpay count no request. Standing alone, that price is 80,000.5 per bitcoin, and the screen shows `Spot: $80,001 per bitcoin` and `Your price: $83,201 per bitcoin, at your base premium`. Standing alone, it is 1,000 per bitcoin, and the screen shows `Spot: $1,000 per bitcoin`. Standing alone, it is 10,000,000 per bitcoin, and the screen shows `Spot: $10,000,000 per bitcoin`. Standing alone, the ticker time is 1 millisecond less than 5 minutes before the P1's message, and the screen shows `Spot: $80,000 per bitcoin`.

In each of these cases, standing alone, the fake Coinbase gives none, and the screen shows `Spot: $100,000 per bitcoin`: it answers status 503; it answers status 200 with an HTML page; its price is 999 per bitcoin; its price is 10,000,001 per bitcoin; its ticker time is 5 minutes before the P1's message; its ticker has no time; its ticker has no price.

Standing alone, the fake Coinbase answers status 503 and the fake Kraken's latest trade is at 100,000.5 per bitcoin, and the screen shows `Spot: $100,001 per bitcoin`. Standing alone, both answer status 503, and the screen says `There is no price now.` Standing alone, the fake Coinbase answers status 503 and the fake Kraken's ticker is for XETHZUSD, at 3,000, and the screen says `There is no price now.`

On a rupee desk, given the fake CoinDCX's latest trade at 8,000,000 per bitcoin, made when the P1 sends the message, the screen shows `Spot: Rs. 80,00,000 per bitcoin`, and the fake Coinbase and the fake Kraken count no request.
