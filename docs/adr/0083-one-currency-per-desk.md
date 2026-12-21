# One currency per desk

BB was built for a desk that sells for rupees, and a desk in the US sells for US dollars. A desk has one desk currency. P2 picks it with the first message to BB on a fresh desk, before any other screen opens, and it never changes after that. Lot events, sales, offers, and default trade amounts stay fiat amounts with no currency of their own.

## Considered options

- A currency on each inventory lot. Each P1, offer, and kept spot would need one too, and the minimum buy, the maximum buy, and the volume adjustment would need a rule for a P1 who buys from lots in both currencies. No P2 runs one desk in two currencies.
- A currency P2 can change at any time. Every recorded fiat amount would change meaning under it.
- A currency P2 can change on Desk until the first lot or P1. A change would have to reset a default minimum buy and a kept spot set in the other currency, and P2 could set up the desk in one currency and sell in the other.
