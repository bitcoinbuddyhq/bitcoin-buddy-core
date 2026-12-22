# Future

Later behavior. Not in the Specify or Code lists in [roadmap](roadmap.md). No tests and no implementation until a spec here is scheduled.

## 1. Not tied to on-chain

BB settles on-chain now ([ADR-0004](adr/0004-settle-on-chain.md)). It is not tied to on-chain. Later it caters to Lightning, Liquid, Ark, Cashu mints, and others. Specifying those now would replace the on-chain payout specs before any of them is scheduled. The current specs stay on-chain until one of those is scheduled.

## 2. More lot kinds

A lot is a split lot or a slot lot now ([fiat account](spec/fiat-account.md)). Later lot kinds may route payment other ways. Each sale and external sale already names its fiat account ([ADR-0078](adr/0078-a-sale-names-the-fiat-account-it-pays.md)), so a new kind adds rules for picking that account.

## 3. Reports, Wallet, and Phone

P2 main `5` Reports, Desk `3` Wallet, and rows `1` to `3` of Desk `4` Phone are marked later in [menu](spec/menu.md). These are their screens. Phone `4` is specified in [menu](spec/menu.md).

Reports:

```
1. P&L — today, this week, this month, or a named month
2. Volume — the same periods
3. Referral commission ledger (later)
4. Export CSV (later)
0. Go back
```

Wallet:

```
1. Balance
2. Receive
3. On-chain payouts — opens Payouts
4. Withdraw — address, amount, fee
0. Go back
```

Phone:

```
1. Analytics export
2. Update signal-cli
3. Info
4. Electrum on or off
0. Go back
```

## 4. Groups

A group is a named set of P1s. One P1 may belong to more than one group. A group is not a Signal group chat ([GLOSSARY](../GLOSSARY.md)). Avoid calling it a Signal group or a contact list.

P2 creates, updates, deletes, and reads a group. P2 adds a P1 to a group and removes that P1 from it. A P1, including a P1C, may be in more than one group. Whether a deactivated P1 stays in a group is not settled.

P2 chooses groups to decide which P1s receive an offer, and which P1s receive an announcement.

## 5. Referral payout

Payouts `3` Referral payout is a row marked later in [menu](spec/menu.md). Referral commission sats at lock, including the worked lot's 49,500, stay in [referral](spec/referral.md).

P2 runs one referral payout for every calendar quarter that has ended and has not been paid, on the phone's local calendar. The quarters are 1 January–31 March, 1 April–30 June, 1 July–30 September, and 1 October–31 December. One total per referring P1. The lock state and sats at lock are in [lot](spec/lot.md) and [referral](spec/referral.md).

The worked lot locks on 15 February. Those 49,500 sats belong to 1 January–31 March. A run on 15 March pays nothing for that quarter. A run on 2 April pays it.

The referring P1 in the worked lot is in self-custody. The payout pays 49,500 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, the destination of that P1's latest completed self-custody purchase, the one for 560,000 sats. That purchase already has a destination, so the run asks P2 for no address. On 1 October 15:00 the worked lot is recorded and is not open. A second lot is the open lot, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-newer@fixture`. Spot is 8,000,000 per bitcoin. The referring P1's self-custody purchase on that lot, fiat 2,500 and sale allocation 29,205 sats, is confirmed then to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. On 1 November 15:00 the worked lot is open. The second lot's purchase cost left is 17,500. The sale of 46,480 opens on the worked lot. That October purchase is outside the 30 days, so the trailing buy volume stays 46,480 and the sale allocation stays 560,000 sats. It is confirmed at 2 November 15:00 to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The payment stays on that later destination. Latest is the confirmation that comes after the other, not a later clock reading. A P1 has at most one open sale, so one confirmation follows the other even when the clock reads the same instant. The referral commission sats stay on the quarterly run. P2 acknowledges that broadcast with an on-chain fee of 500 sats. The fee does not reduce the 49,500. A referring P1 in self-custody with no completed self-custody purchase stays unpaid until a later run, after such a purchase has a destination.

When the referring P1 is in custody mode, the run adds the quarter's sats to the custodial sats P2 owes. There is no address and no broadcast. The sats stay in the inventory wallet. BB does not verify custody backing.

Its screen, under Payouts `3`:

```
every ended quarter that has not been paid
1. Run
0. Go back
Self-custody: each destination, then acknowledge the fee
Custody: the sats are added. No address.
```

Payouts `(n)` does not count an unpaid ended quarter.

## Seams

No seam for specs 1 through 4. They are not under test. Spec 5 keeps its seam below for when it is scheduled. It is not under test, and no Code item runs it.

### Command: run the referral payout

P2 runs the referral payout on the date each case names.

Given the worked lot locked on 15 February while the referring P1 is active, and that P1's completed self-custody purchase paid to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a run on 15 March pays nothing. A run on 2 April pays 49,500 sats to that destination. On 1 October 15:00 the worked lot is recorded and is not open. A second lot is the open lot, with purchase cost 20,000, acquisition price 7,500,000 per bitcoin, base price 8,000,000 per bitcoin, and fiat account `p2-newer@fixture`. Spot is 8,000,000 per bitcoin. The referring P1's self-custody purchase on that lot, fiat 2,500 and sale allocation 29,205 sats, is confirmed then to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. On 1 November 15:00 the worked lot is open. The second lot's purchase cost left is 17,500. The sale of 46,480 opens on the worked lot. That October purchase is outside the 30 days. The trailing buy volume is 46,480. The sale allocation is 560,000 sats. It is confirmed at 2 November 15:00 to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The 2 April payment stays on that later destination. Latest is the confirmation that comes after the other, so the 2 November confirmation follows the 1 October confirmation even when the clock reads the same instant. Acknowledging that broadcast with an on-chain fee of 500 sats records the fee, and the referral commission sats stay 49,500. A second run pays that quarter nothing more. Deactivating that P1 after the lock leaves the 2 April payment in place.

When that referring P1 is in custody mode, the 2 April run adds 49,500 to the custodial sats P2 owes, with no destination and no broadcast.

When that referring P1 is deactivated before the lot locks, the 2 April run pays nothing and adds nothing.

When that referring P1 is in self-custody and has no completed self-custody purchase, the 2 April run pays nothing. After a completed self-custody purchase to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, a later run pays the 49,500 sats to that destination.

Given that worked lot locked on 15 February with an acquisition fee of 140,000 sats withheld from the lot, while the referring P1 is active, gross profit sats are 43,666 and referral commission sats are 43,666. The 2 April run pays 43,666 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. P2 profit sats are 0.

Given a lot locked on 15 February with gross profit sats 40,000, two P1C sales, and both referring P1s active and in custody mode, one sale has premium sats 60,000 and referral share 50%, and the other has premium sats 40,000 and referral share 50%. The 2 April run adds 24,000 to the custodial sats P2 owes the referring P1 of the 60,000-sat sale and 16,000 to the custodial sats P2 owes the referring P1 of the 40,000-sat sale. There is no broadcast. P2 profit sats are 0. The same two sales with gross profit sats 40,001 add 24,000 and 16,000, and P2 profit sats are 1. When the referring P1 of the 60,000-sat sale is deactivated before the lock, and gross profit sats are 40,000, that sale's referral commission sats are 0 and the other sale's referral commission sats are 20,000. The 2 April run adds 20,000 to the custodial sats P2 owes the referring P1 of the 40,000-sat sale and adds nothing for the other. P2 profit sats are 20,000.
