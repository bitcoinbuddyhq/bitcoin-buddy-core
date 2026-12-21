# One currency per desk

BB was built for a desk that sells for rupees, and a desk in the US sells for US dollars. A desk has one desk currency. P2 picks it on Desk before recording the first inventory lot or adding the first P1, and it is fixed after that. Lot events, sales, offers, and default trade amounts stay fiat amounts with no currency of their own.

## Considered options

- A currency on each inventory lot. Each P1, offer, and kept spot would need one too, and the minimum buy, the maximum buy, and the volume adjustment would need a rule for a P1 who buys from lots in both currencies. No P2 runs one desk in two currencies.
- A currency P2 can change at any time. Every recorded fiat amount would change meaning under it.
