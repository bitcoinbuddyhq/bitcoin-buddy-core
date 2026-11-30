# A sale names the fiat account it pays

P2 splits one lot's payments across several fiat accounts, and some accounts must receive an exact amount ([fiat account](../spec/fiat-account.md)). The lot recorded event lists the lot's fiat accounts, each with its account cap or payment slot when it has one, and each sale opened and each external sale names one of them by its place in that list. BB picks the account when the sale opens, so the pay screen shows one account the P1 can pay, and replay counts each account's fiat from the lot events alone. A lot event's row is never rewritten ([ADR-0073](0073-keep-each-lot-event-as-one-json-row.md)), so a row stored before this choice, which holds one fiat account and names none, reads as that one account.

## Considered options

- A ratio that only steers which account a sale gets. Every amount that fits the lot fits, and nothing is stranded on one account. P2 chose a hard cap, because the cap is how much that account may take.
- Caps that need not add up to the purchase cost. The lot would recover its purchase cost before every account reached its cap, or never reach it, and the lot locks only at exact cost recovery ([ADR-0002](0002-lock-lots-at-exact-cost-recovery.md)).
- The fiat account picked at Confirm fiat, by P2. The P1 has to know where to pay before paying.
