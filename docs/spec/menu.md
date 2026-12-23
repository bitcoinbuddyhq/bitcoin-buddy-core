# Menu

Signal menus are the only UI ([ADR-0038](../adr/0038-numbered-signal-menus.md)). A screen is a menu, a prompt, or an onboarding step. `trade` and `buy` are wake words. The match is case-insensitive. BB ignores whitespace before and after the text of a message. From a P1, they open the P1 menu. From P2, they are like any other message. They are not a sale.

While no screen is open, a P1 message other than `trade` or `buy` gets no reply. From a P1, either wake word opens the P1 menu, or the onboarding step to answer while that P1 has not finished onboarding, as in the P1 section below. During an open sale, either word shows that sale. A deactivated P1 and a Signal number that is neither P2 nor a P1 get no reply, as in [P1](p1.md).

A menu lists numbered rows. When a message shows anything above its rows, a blank line comes before the first row. The rows are the digits the message takes, so `0. Go back` on its own is one, and so are the pay screen's two. The reply is a digit on that menu. `0` is Back. Every menu below a main menu ends with `0. Go back`, which returns to the screen before that menu. The open sale's pay screen is that sale's screen, not a menu below a main menu. On the P1 main menu, Back returns to chat, and the reply is:

```
Thanks for securing generational wealth.
trade or buy opens the menu
```

On an offer, Back does not accept, and nothing is reserved. The reply is `trade or buy opens the menu`. A digit that is not on the menu repeats it. On a P1 menu, text that is not a digit and not a wake word gets no reply, and the menu stays. On a P2 menu, that text repeats the menu.

A prompt asks for one field: a fiat amount, a count of sats, a mainnet address, a Signal number, a display name, a nickname, a base premium, a base premium range, a referral share, a message, a file, a note, a screenshot, a reserve address, an on-chain fee, or a backup key. The next message is that field. `0` goes back one screen. A value the prompt rejects repeats the prompt. From Code item `add-p1`, when the prompt gives no reason of its own, the reply is `That was not accepted.` on the line above the repeated prompt. A prompt that says why it rejects a value shows that reason instead.

Every message BB sends, to a P1 or to P2, shows a fiat amount as `Rs.` and that amount in Indian grouping, as in `Rs. 75,00,000`. A dollar desk shows it as `$75,000` ([desk currency](currency.md)). Sats are grouped in thousands. A prompt's example of what to type shows the number as P2 types it, as in `like 92,00,000`.

The lot comment, the external-sale note, and the announcement file are each this menu before that prompt, because `0` is Back on every screen and so cannot skip, and a comment or a note can be the word `skip`:

```
1. Enter
2. Skip
0. Go back
```

A line that names the field stands above those rows. For the lot comment it is `Comment`. `1` opens the prompt. `0` on the prompt returns to this menu and does not set the field. `2` leaves the field empty and the next step follows. `0` on this menu returns to the previous screen. Back on the next step returns to this menu. A comment or a note whose whole text is `0` is Back.

The introduction menu asks whether anyone referred the P1 whose nickname P2 has just entered, so its rows are `1. Yes`, `2. No`, and `0. Go back`. `1` opens the friend list, and `0` there returns to this menu. `2` yields a P1, and the referral share prompt does not appear.

After an introduction is named, the next screen is the referral share prompt. `0` returns to the friend list. `0%` is the share. A lone `0` is Back and does not set a share.

A row marked later stays on its menu and answers `To be implemented.`. It does not open. The `(later)` on a row in these trees is that mark. It is not part of the reply. The reply is the screen in the seams. The screens under Reports and Wallet, and under Phone's rows marked later, are in [future](../future.md#3-reports-wallet-and-phone), and the referral payout's is in [future](../future.md#5-referral-payout). SIP's schedule stays unsettled in [roadmap](../roadmap.md), so SIP has no such screen.

Until its Code item lands, a row answers like a row marked later. A lot's screen is the exception. `6` Acquisition fee is on it only from Code item `acquisition-fee`, and `7` Pay now only from Code item `payout-batch`, because the condition each row has in the tree is that item's rule. Before its item lands, a row is off the screen even on a lot that meets its condition, and its digit repeats the screen, as any digit not on a menu does.

P2 uses Note to Self, because the bot runs as P2's own Signal account ([messaging](messaging.md)). `menu`, or any message while no screen is open, shows the P2 main menu. `menu` from any screen returns there. That match is case-insensitive too, and a prompt does not take `menu` as its value.

Buy shows six rows: `1` is 2,500, `2` is 5,000, `3` is 10,000, `4` is 25,000, `5` is Other amount, and `0` is Go back. These amounts are not that P1's default trade amount.

## P1

`trade` or `buy`

```
1. Buy
   1. Rs. 2,500
   2. Rs. 5,000
   3. Rs. 10,000
   4. Rs. 25,000
   5. Other amount
   0. Go back
   fiat, sats, spot, price, premium
      1. Confirm
         Self-custody: one mainnet address. That address is the destination. A Lightning invoice is refused.
         Custody: no address and no destination.
         Pay — the sale's fiat account and the amount
            1. I've paid — tells P2. The sale stays open.
            2. Cancel — before I've paid. The sale ends.
      2. Change amount
      0. Go back
   No sale — there is no price; BB can't fill the amount, with the maximum available when there is one; the amount is above the maximum buy; the amount is no free payment slot, with the free ones that fit; the amount is below the default minimum buy; sats are not available for sale now
2. Check bitcoin price — spot, this P1's price at the base premium, the base premium, the premium now, the fiat of the 30 days. No sale opens.
3. Purchases — completed purchases, ten per page. Empty: no purchases yet.
   1. Next page
   2. Add from CSV (later)
   3. Export to CSV (later)
   0. Go back
4. FAQ
   1. Premium
   2. Privacy
   3. SIP
   0. Go back
5. More
   1. Refer a friend (later)
   0. Go back
0. Back to chat
```

While a P1 has an open sale, that sale is the screen, and Buy is not offered. An offer to that P1, including one already on the outbound queue, is dropped. It is not shown and it is not kept. It reserves nothing. The open sale's reserved fiat stays.

P1 main `1` prices the default minimum buy before it shows Buy, because no amount that P1 names has a higher price. When the oracle has no spot, it says there is no price. When at least one lot is open and that price is below the base price on every open lot, it says sats are not available for sale now. Each then shows the P1 main menu. Spot can move after Buy shows, so each amount the P1 names is priced again.

Buy `1` through Buy `4` each reach the next screen for that fiat amount. Buy `5` prompts for another fiat amount. A value that is not a fiat amount repeats that prompt.

A fiat amount that the open-a-sale command in [sale](sale.md) would open shows the fiat, the sats, spot, the price, and the premium. The word quote is the avoided name for a sale and for an offer ([GLOSSARY](../../GLOSSARY.md)). This screen is neither. On this screen, `1` is Confirm and `2` is Change amount. Change amount prompts for another fiat amount, and `0` shows Buy. Confirm in self-custody prompts for one mainnet address ([GLOSSARY](../../GLOSSARY.md)). The accepted address is the purchase's destination. The open-a-sale command opens the sale from the fiat amount ([sale](sale.md)) and carries that destination, which the sale opened keeps ([lot](lot.md)). The payout batch pays the sale allocation to that destination ([payouts](payouts.md)). A Lightning invoice, or any other text that is not a mainnet address, is refused and the address prompt repeats. Custody mode asks for no address and records no destination. The pay screen shows the sale's fiat account and the amount. `1` I've paid sends the I've-paid command, which tells P2. The sale stays open. The 24 hours are the time for the P1 to mark I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. A clock 24 hours after the sale opened, with no I've paid, expires it ([lot](lot.md)). Before I've paid, the pay screen shows `2` Cancel. That sends the cancel-a-sale command. The release is the same as P2's cancellation ([lot](lot.md)). It leaves that P1 no screen. After I've paid, Cancel is not on the screen, and the P1's cancel does not end the sale. P2's Cancel shows a confirm, whose Confirm sends the cancel-a-sale command, before or after I've paid. BB then tells that P1 not to pay, and leaves them no screen. P2's Confirm fiat sends the confirm-fiat command, before or after I've paid. BB then tells that P1 that the fiat arrived and where the sats go, and leaves them no screen.

A sale opens only at the price the P1 last saw. Its price is fixed when it opens, after Confirm and the address, and spot can move before that, by hours when BB was stopped. If the sale opened at the new price, the P1 would not see that price, because the pay screen shows the fiat account and the amount. If BB held the shown price, P2 would take the whole move, because a screen never times out. When the price has changed since the screen showed it, Confirm, or an accepted address, shows that screen again with the new price and sats, and no sale opens. Confirm on it does not ask again for an address BB accepted. When the amount would no longer open a sale, BB says why, as below.

A fiat amount that the open-a-sale command would not open does not show Confirm and does not ask for an address. No sale opens. That screen shows `2` Change amount and `0` Go back. A screen that says sats are not available for sale now shows only `0` Go back, which shows Buy with every amount. When the oracle has no spot, the screen says there is no price. When no lot is open, the screen says BB can't fill the amount right now, however many lots are offered. When the amount is an oversized request, it says the same, and shows the maximum available and the sats that amount buys at its price. The screen shows those figures when the named amount is above the maximum available and one open lot contributes none because no amount on it has a price at least its base price. When the maximum available is the maximum buy, the sats left are not the limit, so the screen says the amount is above the maximum buy instead. When at least one lot is open, the price is below the base price on every open lot, and the amount is not an oversized request, the screen says sats are not available for sale now. When the named amount's price is at least the base price of at least one open lot and the greatest fitting amount is below the default minimum buy, the screen says BB can't fill the amount right now, including when the named amount is also below the default minimum buy. It says the same when that price is at least that base price and no amount fits on any open lot, as when every free payment slot's price is below its lot's base price. When the named amount is below the default minimum buy and the greatest fitting amount is at least that minimum, the screen says the amount is below the default minimum buy.

Each time BB answers a P1 that it can't fill an amount, P2 gets a notice in Note to Self, because P2 can record an open lot. It names that P1's nickname and the amount that P1 named, and says whether no lot is open or no open lot has room for it. It leaves P2's screen as it is. A digit that only repeats the P1's screen sends none. BB holds no price for that P1. A P1 who is still on an offer can accept it.

When a sale expires ([lot](lot.md)), that P1's screen becomes the P1 main menu, and BB sends that P1 a message that shows it. BB sends P2 one in Note to Self, which leaves P2's screen as it is.

Check bitcoin price shows spot, then spot at this P1's base premium as this P1's price, then the base premium. It then shows the premium now, which counts the fiat of that P1's completed purchases in the 30 days and no further buy ([sale](sale.md)), and that fiat. The P1 main menu is below them. No sale opens. When the oracle has no spot, the screen says there is no price. A spot or a price that is not a whole fiat amount shows as the nearest whole fiat, with a half rounded up.

Purchases lists that P1's completed purchases, newest first, ten per page: fiat, sats, the price, and the date P2 confirmed the fiat, on the phone's calendar ([desk currency](currency.md#phones-calendar)). The price is the sale's price, kept from when it opened. With no completed purchase, BB says there are no purchases yet and shows the P1 main menu. Next page shows the next ten. On the last page it says there are no more, and the page stays. Back on any page shows the P1 main menu. Add from CSV and Export to CSV answer `To be implemented.`.

FAQ `1` shows that P1's base premium, each volume tier with its volume adjustment and the premium it gives that P1, and that a premium is at least 1% ([sale](sale.md)). It then shows the fiat of that P1's completed purchases in the 30 days, and the premium now, as Check bitcoin price does. FAQ `2` shows where the desk runs, and who can see that P1's messages, purchases, sats, and fiat. FAQ `3` shows that a SIP is a recurring buy, and that P2 configures it when the P1 asks. This screen does not configure one. No sale opens. The schedule stays unsettled in [roadmap](../roadmap.md). Each answer shows FAQ below it. `0` returns to the P1 main menu.

More: Refer a friend answers `To be implemented.`.

An offer is not on this menu. The offer message is its own screen, with the screenshot ([offer](offer.md)). It opens without `trade` or `buy`. While that P1 has an open sale, that message is dropped. It does not open, and it is not kept when the sale ends.

```
1. Accept — on a slot lot, one row per payment slot: its fiat, sats, and price
   Self-custody: one mainnet address. That address is the destination. A Lightning invoice is refused.
   Custody: no address and no destination.
   Pay — the sale's fiat account and the amount
      1. I've paid — tells P2. The sale stays open.
      2. Cancel — before I've paid. The sale ends.
   No sale — the fiat or the sats do not fit; the payment slot is taken; the offer has expired; the lot is closed at a loss
0. Back
```

When the accept-an-offer command would open a sale, `1` in self-custody prompts for one mainnet address before the accept-an-offer command is sent. The accepted address is the purchase's destination. The accept-an-offer command opens the sale and carries that destination. The payout batch pays the sale allocation to that destination ([payouts](payouts.md)). A Lightning invoice is refused and the address prompt repeats. Custody mode asks for no address and records no destination, and `1` sends the accept-an-offer command. The pay screen shows the sale's fiat account and the amount. `1` I've paid sends the I've-paid command, which tells P2. The sale stays open. The 24 hours are the time for the P1 to mark I've paid. After that mark, the sale stays open until P2 confirms it or cancels it. A clock 24 hours after the sale opened, with no I've paid, expires it ([lot](lot.md)). Before I've paid, that pay screen shows `2` Cancel. That sends the cancel-a-sale command. After I've paid, Cancel is not on the screen. The open sale shows that pay screen. `0` on the offer is Back. It does not accept, and nothing is reserved. `0` on the address prompt returns to the offer and does not accept. BB holds one offer for each P1, the last one, as that P1's screen. When `0`, a wake word, or a newer offer gives that P1 another screen, BB drops the offer they had. Accepting it then does not open a sale. Any other text on the offer gets no reply, and the offer stays.

When the offer has expired, `1` says the offer has expired, does not ask for an address, and does not show the pay screen. No sale opens. The offer stays. Nothing is reserved. When the lot has closed at a loss and the offer has not expired, `1` says the lot is closed at a loss, does not ask for an address, and does not show the pay screen. No sale opens. The offer stays. Nothing is reserved. When the 24 hours end on that lot, the offer has expired. When the offer has not expired, the lot is not closed at a loss, and the fiat does not fit in the purchase cost left after recovered fiat and reserved fiat or the sats do not fit in the saleable sats, `1` says the fiat or the sats do not fit, does not ask for an address, and does not show the pay screen. No sale opens. The offer stays. Nothing is reserved.

When P2 confirms the fiat of a sale, BB tells its P1. A self-custody P1 is told that the fiat arrived, and that the sats go out in P2's next payout, with their destination. The purchase-complete message comes once they are sent ([payouts](payouts.md#the-p1-is-told)). A custody P1 gets the purchase-complete message at once, because nothing is left to send.

Below its figures, a purchase-complete message shows that P1's 30-day volume, the fiat of that P1's completed purchases in the 30 days before BB queues the message. The next line says how much more fiat now drops that P1's premium, and to what. It says now, because an earlier purchase can leave those 30 days before that P1 buys again. It is the least that brings the 30-day volume to a volume tier ([sale](sale.md#premium)) in which that P1's premium is lower than it is now. The line is left out when no volume tier gives that P1 a lower premium. Last comes a saying. The first purchase that P2 confirmed for that P1 has the first saying, the next one has the second, and after the sixth they start again. So a purchase keeps its saying whenever its message goes out.

The welcome sent when P2 adds a P1 greets that P1 by display name, says what BB does, and shows the base premium P2 set. From that P1's custody mode, it says whether the sats go to that P1's wallet or P2 holds them. Its last line asks for a wake word. Its copy is in the seam below.

From Code item `onboarding`, until the P1 finishes onboarding ([P1](p1.md)), a wake word shows the first step that P1 has not answered, from any screen or none, and that P1 does not reach the P1 main menu. Each step is its own message, and it shows the reply that answers it. That reply shows the next step. Each reply matches as the wake words do. On a step, any other text, `0` and an earlier step's reply included, gets no reply, and the step stays. The fifth step's reply finishes onboarding. No screen is open after its reply, and a wake word then opens the P1 main menu. The copy of each step is in the seam below.

## P2

On a fresh desk, BB asks P2 for three choices, and no other screen opens until P2 picks the desk currency ([set up a fresh desk](currency.md#set-up-a-fresh-desk)). After that:

`menu`

```
1. Open sales (n)
   {nickname} — {fiat}
      the sale's fiat account
      1. Confirm fiat
         2. Confirm
         0. Go back
      2. Cancel
         1. Confirm
         0. Go back
      0. Go back
   0. Go back
2. Payouts (n)
   1. Payout batches — one row for each batch returned or sent and not yet acknowledged
      each destination and its sats
      1. Acknowledge
         On-chain fee, for a returned batch
         2. Confirm
      2. Mark one paid (later)
      3. Payment failed (later) — ask for a new address
      0. Go back
   2. Custody-reserve payouts — one row for each lot that owes one, including a lot with no reserve address
      No address yet: P2 gives the reserve address
         1. Confirm
      Address recorded, payout not yet returned or sent: the reserve address, and no payout is returned yet
         1. Change the reserve address
         0. Go back
      Returned or sent: custodial sats, send-later allocations, the acquisition fee in that payout, and the reserve address
         1. Acknowledge
            On-chain fee, for a returned payout
            2. Confirm
         0. Go back
   3. Referral payout (later)
   4. Broadcast with Electrum (later)
   0. Go back
3. Inventory (n)
   Each lot that is not locked, with its state, net sats, purchase cost, saleable sats, and purchase cost left
   1. Record a lot — seven steps, each screen starting with its step, as in 2/7
      1/7 Net sats
      2/7 Acquisition price
      3/7 Base price
      4/7 Fiat accounts — one fiat account, split, split with caps, or payment slots
      5/7 Offered, or not. Offered asks for the screenshot.
      6/7 Comment
         1. Enter
         2. Skip
         0. Go back
      7/7 Confirm
      Plugin on: deposit address. Retry stays on that step.
   2. Open a lot — the lot number, when more than one lot is listed
      That lot, with its base price, acquisition price, fiat accounts, and comment
      1. External sale
         Sats
         Fiat
         Note
            1. Enter
            2. Skip
            0. Go back
         Send now: recipient. Send later: no address.
         Fiat account or payment slot, when the lot has more than one
         Confirm
      2. Lot sales — sales and external sales on it
      3. Edit the base price (later)
      4. Remove an external sale (later) — last 30 days
      5. Remove lot (later)
      6. Acquisition fee — while closing, settlement pending, or closed at a loss
         Sats
         Confirm
      7. Pay now — while a completed self-custody purchase or a send-now external sale is not yet in a payout batch, and that batch is not yet due
      0. Go back
      Each row keeps its digit. A lot that qualifies for both `6` and `7` shows both.
   3. Archive — locked lots
   0. Go back
4. Friends (n)
   Total friends: n
   1. Add
      Signal number
      Display name
      Nickname
      Base premium
      Introduction
         1. Yes
         2. No
         0. Go back
      Referral share, only after an introduction is named
      Default trade amount
      Custody mode
      Confirm
   2. Open a friend — each P1, then that P1's screen
      1. Default trade amount
      2. Deactivate
      3. SIP (later)
      4. Base premium
      5. Referral share (later) — a P1C only
      0. Go back
   3. Announce
      Message
      File
         1. Enter
         2. Skip
         0. Go back
      Confirm the count
   0. Go back
5. Reports (later)
6. Desk
   1. Status
      Spot, or no spot
      Saleable sats
      Open sales
      Reserved fiat
      Purchase cost left
   2. Default minimum buy
   3. Wallet (later)
   4. Phone
      1. Analytics export (later)
      2. Update signal-cli (later)
      3. Info (later)
      4. Electrum on or off — whether the Electrum plugin is on
         1. Turn on
         2. Turn off — warns of each sent payout that is not confirmed
         0. Go back
      0. Go back
   5. Backups — the backup key and the backup holder, or that either is not set
      1. Backup key — prompts for an age public key
      2. Backup holder — prompts for a Signal number
      3. Back up now
      4. How to make a backup key — with age-keygen, on another device
      0. Go back
   6. Base premium range
   0. Go back
```

`(n)` on Open sales is the count of open sales. `(n)` on Payouts is the count of payout batches returned or sent and not yet acknowledged, one for each batch, and of custody-reserve payouts not yet acknowledged. A custody-reserve payout with no reserve address is in that count. `(n)` on Inventory is the count of the lots Inventory lists, so a locked lot is not in it. `(n)` on Friends is the count of P1s who are not deactivated, and `Total friends: n` on Friends is the same number. All four rows stay when the count is 0.

Open sales lists each open sale by nickname and fiat. Opening one shows that sale's fiat account above Confirm fiat ([fiat account](fiat-account.md)). There is no comment row. Confirm fiat asks whether that fiat arrived, because no command undoes a confirmation. Confirm is `2` there, and not `1` as on most confirms, so neither a repeated `1` nor a `1` that P2 typed for Open sales before an alert arrived confirms fiat. Confirm there sends the confirm-fiat command. Cancel shows a confirm, so a repeated `2` never cancels a sale P2 only meant to open. Confirm there sends the cancel-a-sale command. After either command, BB shows Open sales, or the P2 main menu when no sale is open. BB does not tell P2 when a P1 cancels. When a P1 marks I've paid, P2 gets an alert in Note to Self that names that P1's nickname, the fiat, and the fiat account to check. When P2 has no screen or is on the P2 main menu, the alert opens that sale as P2's screen, as Open sales does, because P2 then only has to check that fiat account and answer there. On any other screen the alert is a notice and P2's screen stays, because P2's next digit answers that screen.

Payouts `1` lists each payout batch already returned or sent and not yet acknowledged. A returned batch is the one the payout-batch-due command returns ([payouts](payouts.md)). A sent batch is the one BB tells the daemon to send ([electrum plugin](electrum-plugin.md)). A lot with two such batches has two rows, and the rows are in the order the batches were returned or sent. A row shows its lot and the batch's sats. Opening it shows each destination and its sats, one line for each sale and external sale in the batch. For a restored lot, that screen also says that the lot was restored and to check the inventory wallet before paying, and its returned batch asks for the on-chain fee with the plugin on too ([payouts](payouts.md#restored-lot)). Acknowledge on a returned batch prompts for the on-chain fee, a whole number of sats above 0, in digits with or without commas, then shows a confirm, because P2 cannot change a recorded fee. Confirm is `2` there and on a custody-reserve payout's acknowledgement, and not `1` as on most confirms, because a repeated `1` from that payout's screen would otherwise acknowledge it with a fee of 1 sat. Confirm sends the acknowledge-a-payout command for that batch. After it, BB shows Payout batches, or Payouts when none is left. The on-chain fee argument is optional. With the plugin off, the command includes the fee P2 entered. For a sent batch, the command omits it, the fee is the one Electrum reports, and the screen does not ask. An omitted fee does not record zero. Acknowledging that batch leaves an offered lot offered, an open lot open, and a closing lot closing. An offered lot's offers are not expired, and the 24 hours do not move. Mark one paid and Payment failed answer `To be implemented.`.

Payouts `2` lists each settlement-pending lot, and each lot closed at a loss, that has custodial sats, a send-later allocation, or an entered acquisition fee, and has not acknowledged its custody-reserve payout. The lots are in the order they were recorded. A lot with no reserve address is on that list. Opening it prompts for the address. A value that is not a mainnet address repeats the prompt. An accepted address shows a confirm, because the payout can be returned or sent as soon as the address records, and P2 cannot change it after that ([ADR-0082](../adr/0082-replace-a-reserve-address-until-its-payout-is-made.md)). When Confirm returns the payout, that confirm says so. Confirm sends the give-the-reserve-address command in both modes ([payouts](payouts.md)). That command records the address when the lot is settlement pending or closed at a loss and has custodial sats, a send-later allocation, or an entered acquisition fee. An open lot, a closing lot, and a lot with none of those sources record no address and return no payout. With the plugin off, the command returns the manual payout when it is due. When it returns no payout, the screen says no payout is returned and the lot stays listed. With the plugin on, the command returns no manual payout. If the payout is already due, BB tells the daemon to send it at that moment. If it is not due yet, the address stays recorded and BB tells the daemon to send it when it becomes due. While the address is recorded and the payout is not yet returned or sent, the row shows the reserve address and says no payout is returned yet. Change the reserve address is on that row, and prompts for another. Acknowledge is not on that row. When the payout has been returned or sent, the row shows the custodial sats, the send-later allocations, the acquisition fee in that payout, and the reserve address. A restored lot's row says the same as that lot's payout batch on `1`. Acknowledge sends the acknowledge-a-payout command, and the fee is entered the same way as a payout batch. After it, BB shows Custody-reserve payouts, or Payouts when none is left. When acknowledging a payout batch returns the custody-reserve payout, that reply says so. With the plugin off, P2 enters the on-chain fee. For a sent payout, the fee is the one Electrum reports, and the screen does not ask.

Payouts `3` answers `To be implemented.`. It does not open, and it does not send the run-the-referral-payout command. The referral payout is in [future](../future.md#5-referral-payout).

Payouts `4` answers `To be implemented.`.

Inventory lists each lot that is not locked above the rows, in the order the lots were recorded, with a blank line after each lot. A lot shows three lines: its number and state, its net sats and purchase cost, and its saleable sats and purchase cost left. The state is `offered`, `open`, `closing`, `settlement pending`, `locked`, or `closed at a loss`. Open a lot shows one lot's screen. When one lot is listed, it shows that lot. When more than one is listed, it prompts for the lot number, and a number that is not a listed lot repeats the prompt. When none is listed, it says there is no lot to open. A lot's screen shows that lot's three lines, then its base price, its acquisition price, its fiat accounts, and its comment when it has one, then a blank line and the rows. A lot's screen offers the acquisition fee while the lot is closing, settlement pending, or closed at a loss ([enter the acquisition fee](lot.md)). Acquisition fee prompts for the sats, a whole number above 0, in digits with or without commas, then shows a confirm, because P2 cannot change a recorded fee. Confirm records the fee and does not send the custody-reserve payout. The screen of a lot that has a completed self-custody purchase not yet in a payout batch, or a send-now external sale not yet in a payout batch, offers Pay now before that payout batch is due. Pay now asks for that lot's payout batch. With the plugin off, BB returns the manual batch, and the lot is then on Payouts `1`. Pay now has no confirm, because it moves no sats: P2 still sends the bitcoin. With the plugin on, BB tells the daemon to send that batch, no manual payout is returned, and the lot is on Payouts `1` for acknowledgement. An open lot and a locked lot do not offer the acquisition fee. A lot with an entered acquisition fee does not offer it, and neither does a lot whose custody-reserve payout is returned or sent. Record a lot has seven steps, and each of its screens starts with its step, as in `2/7`. Each of its prompts has `0. Go back` below it. The steps are the net sats, the acquisition price, the base price, the fiat accounts, offered or not, with the screenshot when offered, the comment menu, and the confirm ([record an inventory lot](inventory.md)). The screenshot prompt takes the first image file in P2's message, and a message with no image repeats it. The net sats are a whole number above 0, in digits with or without commas, and BB reads the number without the commas. That prompt rejects a sign, a period, and any other character. Each price is such a number of fiat per bitcoin, from 100,000 to 100,000,000. A price outside that range repeats its prompt with that range on the line above it, because such a price is a typo. The acquisition-price prompt also rejects a price at which the purchase cost would be 0. The confirm shows the purchase cost. Each fiat account and the comment are any text other than `0`, and not empty. A message of only spaces, or a file with no text, is empty. `0` on a screen of Record a lot keeps the values entered before the screen it returns to. Confirm of an offered lot sends offers as specified in [offer](offer.md). Confirm of a lot that is not offered sends none. With the plugin on, the deposit address is shown, and a failed address stays on that step for a retry. With the plugin off, no deposit address is shown. External sale, on a lot's screen, prompts for the sats, the fiat, the note menu, and send now or send later. Send now prompts for a recipient. Send later asks for no address ([record an external sale](external-sale.md)). On a lot with more than one fiat account, it then asks which one. The wizard does not ask for a payment fee. Lot sales lists each sale on that lot that is open or a completed purchase, and each external sale on it, in the order they opened or were recorded. A cancelled sale and an expired sale are not listed, because they take no sats from the lot. Archive lists each locked lot with the same three lines, in the order the lots were recorded. It opens no lot, because a locked lot takes no sale, external sale, or acquisition fee. With no locked lot, Archive says so above Inventory. Remove lot and Remove an external sale answer `To be implemented.`.

A lot's screen `3` is Edit the base price. The word floor is the avoided name for the default minimum buy. This row does not set that amount. It answers `To be implemented.`.

Friends Add prompts, in this order, for the Signal number, the display name, the nickname, the base premium, the introduction menu, the referral share prompt only after an introduction is named, the default trade amount, and the custody mode, then confirm ([add a P1](p1.md)). The Signal number prompt ignores the spaces, hyphens, and parentheses P2 types, because a phone shows a number with them. A no-break space, which a number copied from a contact can have, is a space too. BB records and shows the number without them. A Signal number that is then `+91` with anything but exactly 10 digits after it repeats that prompt, says a `+91` number has 10 digits after `+91`, and does not record. A Signal number that is already a P1 repeats that prompt, says so, and does not record. A nickname another P1 has, ignoring case, repeats that prompt, says the name is taken, and does not record. Any other Signal number needs only the shape in [messaging](messaging.md). Yes on the introduction menu shows the friend list: each P1, P1Cs included, in alphabetical order of nickname, ignoring case, then in the order P2 added them. P2 types a row's number. A number that is not on that list repeats it. When there is no P1, Yes repeats the introduction menu and says there is no friend to choose. A referral share outside 0% through 100% repeats its prompt and does not record. The confirm shows each value entered, with the Signal number in full and the referring P1 by nickname, and says there is no introduction when P2 answered No. A default trade amount below the default minimum buy repeats that prompt, says the amount is below the default minimum buy, and does not record. A default trade amount above 50,000 repeats that prompt, shows 50,000, and does not record. Friends shows `Total friends: n` above its rows, and no P1. Open a friend lists each P1, in the order P2 added them, as the list-P1s command gives them ([list P1s](p1.md)), and a deactivated P1's row ends with `deactivated`. P2 types a row's number to open that friend's screen. A number that is not on that list repeats it. When there is no P1, it says there is no friend to open. A friend's screen shows that P1's nickname, display name, Signal number, base premium, default trade amount, and custody mode, then, for a deactivated P1, that it is deactivated, then a blank line and the rows. Its Default trade amount prompts for the new amount ([set a default trade amount](p1.md)). The same words repeat on that prompt, and the recorded amount stays as it was. Its Base premium prompts for the new base premium ([set the base premium](p1.md)). A base premium outside the base premium range repeats that prompt, and the recorded base premium stays as it was. That prompt and Add's base premium prompt name the range in force. Their example is 3 when that range holds it, and otherwise the lowest. They take a number with no `%` sign. A value with `%` repeats the prompt. On a deactivated P1, Default trade amount and Base premium say it is deactivated and show no prompt. Its Deactivate shows a confirm, and the confirm sends the deactivate-a-P1 command for that P1. On a deactivated P1, Deactivate says so and shows no confirm. While that P1 has an open sale, the confirm leaves them active and the sale open. SIP and Referral share answer `To be implemented.`. Referral share is on a P1C's screen only, and each row keeps its digit. Announce prompts for the message, the file menu, and confirm of the count ([announce](p1.md)). Its file prompt takes the first file in P2's message.

Reports and Wallet answer `To be implemented.`. So do Phone `1`, `2`, and `3`. Status shows spot or that there is no spot, saleable sats, the open-sale count, reserved fiat, and purchase cost left. It has no uptime line and no SIP line. Status does not store a named amount, including across a restart. Two P1s naming amounts does not give Status an amount of its own, and a named amount that opens no sale leaves the lot Status already shows. Purchase cost left is the sum of every open lot's purchase cost left, and 0 when no lot is open, because it is for the lots a P1 can still buy from. The open-sale count is the count of open sales across all lots, the same count as Open sales `(n)`, including a sale on an offered lot or a closing lot. Saleable sats and reserved fiat are the sums across the Status lot set: when at least one lot is open, that set is every open lot plus every offered or closing lot that has an open sale; when no lot is open and at least one open sale exists, that set is every lot that has an open sale; when no lot is open and no open sale exists, that set is every offered lot when at least one lot is offered, and otherwise every settlement-pending, locked, and loss-closed lot. An open lot with no open sale stays in that set, including when open sales are on more than one lot, because dropping it would hide a lot that can still take a sale. With no inventory lot, saleable sats, the open-sale count, reserved fiat, and purchase cost left are 0. The worked Status cases are in the reply-on-an-open-screen seam. Default minimum buy prompts for the fiat amount ([set the default minimum buy](minimum-buy.md)). A confirm below 1,000 repeats that prompt, says the amount is below the lowest default minimum buy, and does not replace the minimum. A confirm above 50,000 repeats that prompt, shows 50,000, and does not replace the minimum. An out-of-range confirm shows those words when an open sale, an offer that was not accepted and has not expired, or an offered or open lot would also block it. A confirm inside that range, while an open sale exists, an offer that was not accepted and has not expired exists, or a lot is offered or open, repeats that prompt and says each of those that is present. It does not replace the minimum. The words are: there is an open sale; an offer has not been accepted and has not expired; a lot is offered; a lot is open.

Desk `5` is Backups. It shows the backup key and the backup holder, or says that either is not set ([backup](backup.md)). Backups `1` prompts for an age public key. A value that is not one, or that BB cannot encrypt to, repeats the prompt. A value that holds `AGE-SECRET-KEY-` is a secret key. It repeats the prompt with the reply in the seams, and BB records no key. An age public key sends the set-the-backup-key command. The reply is `Backup key set. Keep its secret key off this phone, and check it by opening a backup with age on another device.`, then Backups. Backups `2` prompts for a Signal number, and ignores the characters Add's Signal number prompt ignores. P2's own number repeats the prompt with the reply in the seams. Another Signal number sends the set-the-backup-holder command. The reply is `Backup holder set. Turn off disappearing messages in that chat.`, then Backups. Backups `3` sends the back-up-now command, and the reply is `Backing up now.`, then Backups. When the backup key or the backup holder is not set, the reply is the reminder that names it ([backup](backup.md)), then Backups, and no backup falls due. Backups `4` shows how to make a backup key with `age-keygen` on another device.

Desk `6` is Base premium range. Its prompt shows the range in force, then asks for the lowest and the highest ([set the base premium range](p1.md#set-the-base-premium-range)). P2 types two numbers with `to` or a hyphen between them. `to` can be in any case, spaces do not matter, and neither number takes a `%` sign. When either number is outside 1 through 20, the prompt repeats and says so. A lowest above the highest, and any other text, repeats it.

Phone `4` is Electrum on or off. Its first line says whether the Electrum plugin is on ([electrum plugin](electrum-plugin.md#turn-it-on)). `1` turns it on. BB then asks the daemon for its `version`, and the reply says whether it answered. The plugin is on in both cases. `2` turns it off. The reply names each sent payout that is not confirmed, or says that Electrum did not answer. Neither has a confirm, because P2 can change the setting back.

## Restart

BB keeps one screen for each sender in its database ([backup](backup.md)), with what it showed and what the sender has entered, including a screenshot or a file ([ADR-0069](../adr/0069-a-screen-survives-a-restart.md)). It does not keep a value a prompt rejects. A restart does not change a screen, and BB answers the next message as it would have with no restart.

| Screen | After a restart |
|---|---|
| No screen | No screen. A P1's message other than a wake word gets no reply, and any message from P2 shows the P2 main menu. |
| A menu | That menu. Purchases stays on the same page. |
| A prompt, or a confirm | The same one, with every value entered before it. A deposit address stays the one it showed. |
| The price screen | The same amount, sats, and price. When the price has since changed, Confirm shows the new one first. |
| The address prompt | The same one, with the amount and the price the P1 confirmed, or with the offer. When the offer would no longer open a sale, an accepted address says why, as `1` on the offer does. |
| The offer screen | The same offer. When it has expired, `1` says so. |
| The pay screen | The open sale's pay screen. When that sale has expired, the P1 main menu. When it ended another way, no screen. |
| A P2 list, or one of its records | The same rows. |

A digit means the row its sender was shown. When that row's record no longer allows what the row does, BB records nothing and shows the list as it is now.

BB reads a stored screen it does not know, such as one a later BB wrote, as no screen, and tells no one.

BB writes the screen in one write with what the message did, and then sends the reply. From Code item `outbound-queue`, BB skips a sender's messages until signal-cli answers, with a timestamp, the send that shows that sender the screen BB holds for that sender. That send may still wait for its answer, wait behind another send to that sender, or be kept after a network failure ([messaging](messaging.md)). Each skipped message gets no reply and leaves that screen as it was, because its sender may have typed it on an earlier screen. BB cannot tell a tap typed before the screen arrived from one typed after, until signal-cli answers. So a tap in the seconds between delivery and that answer is skipped too, so that a repeated `1` never counts as I've paid. A P1 cannot pay before the pay screen arrives, since it shows the fiat account, so a real I've paid comes after that answer. A skipped tap gets no reply, and its sender can tap again. When BB drops that send after any other rejection, its sender has not seen that screen, so BB goes on skipping that sender's messages. A wake word from a P1 is one exception. It sends that screen again, or the first step that P1 has not answered while that P1 has not finished onboarding, and BB reads that P1's messages once signal-cli answers it with a timestamp. `menu` from P2 is the other. It shows the P2 main menu, and BB reads P2's messages once signal-cli answers that send with a timestamp. A send that does not change the sender's screen, such as an announcement, skips nothing. An offer opens its screen in one write before BB sends it, and so does P2's alert when it opens a sale. When BB drops an offer after any other rejection, that offer is not kept. BB holds no screen for that P1 and reads that P1's messages again. When BB stops before signal-cli answers a reply, BB sends that reply again when it starts. A reply that signal-cli rejects for a network failure is sent again ([messaging](messaging.md)). BB sends no other reply again.

## Seams

Each Code item lands the screens that call its functions ([ADR-0058](../adr/0058-a-slice-lands-the-screens-that-call-it.md)). A screen's cases run with the item this table names, or with a later item that creates a case's givens ([ADR-0057](../adr/0057-a-slice-follows-the-slices-that-create-its-givens.md), [roadmap](../roadmap.md)). The test for Code item `p1-menu` is the wake words, the numbered rows, Back, a P1 later row, and no reply. It does not assert a price, a sale, an offer, a payout, or a P2 screen.

| Screen | Code item |
|---|---|
| P1 main menu, More, Back, a P1 later row, and no reply while no screen is open | `p1-menu` |
| P2 main menu and `menu`, where a digit not on that menu repeats it | `p2-menu` |
| Inventory, its lot list, Record a lot, Open a lot, and a lot's screen; the lot comment's optional-field menu | `record-lot` |
| Record a lot's Offered row and its screenshot | `offered-lot` |
| Friends and Add, with the welcome | `add-p1` |
| Add's introduction menu and referral share prompt, and a taken nickname | `add-p1c` |
| The onboarding steps, and a wake word before onboarding is finished | `onboarding` |
| Desk, and Desk → Backups with its two prompts, Back up now, and How to make a backup key | `backup` |
| Open a friend, its list, and a friend's screen | `list-p1s` |
| A friend's screen → Deactivate | `deactivate-p1` |
| No reply: the P1 menu only for a recorded P1 who is not deactivated, the P2 menu still for P2, and no reply to any other number; a digit not on the P1 main menu repeats it | `no-reply` |
| Check bitcoin price | `check-price` |
| Buy, its amounts, and the price screen; no spot; below the default minimum buy; FAQ | `price-sale` |
| P1 main `1` with no spot; Buy: the price is below the base price | `below-base-price` |
| Buy → Confirm, the address prompt, and the Pay screen; the open-sale screen; no lot is open, and its notice to P2; sats are not available for sale now; the count on Open sales | `reserve-fiat` |
| I've paid; Open sales and its Note to Self alert; Desk → Status | `mark-paid` |
| Open a lot → External sale, with the note's optional-field menu | `external-sale` |
| Open a lot → Lot sales | `lot-sales` |
| Buy: the maximum available, and the maximum buy | `oversized-request` |
| A friend's screen → Default trade amount and Base premium; Desk → Base premium range | `default-trade-amount` |
| Friends → Announce, with the file's optional-field menu | `announce` |
| The offers Record a lot sends for an offered lot, and the offer screen | `send-offers` |
| Offer `1` Accept and its address prompt | `accept-offer` |
| Desk → Default minimum buy | `default-minimum-buy` |
| The three choices on a fresh desk, and every screen of a dollar desk | `dollar-desk` |
| Buy: there is no maximum available | `final-sale` |
| Open a lot → Acquisition fee | `acquisition-fee` |
| Pay screen → Cancel, and Open sales → Cancel | `cancel-sale` |
| Open sales → Confirm fiat, and Purchases | `confirm-fiat` |
| Payouts, Payout batches, and Open a lot → Pay now | `payout-batch` |
| Payout batches → Acknowledge | `acknowledge-payout` |
| Custody-reserve payouts, the reserve-address prompt, and Acknowledge on that row | `custody-reserve-payout` |
| Inventory → Archive | `lock-lot` |
| Record a lot's deposit address | `deposit-address` |
| Desk → Phone, and its Electrum on or off | `electrum-rpc` |
| Record a lot's fiat-accounts menu, split, and caps; a split lot's fiat accounts on its confirm and its screen; the sale's fiat account on the pay screen, the I've-paid alert, and Open sales; External sale's fiat account | `split-lot` |
| Record a lot's payment slots; a slot lot's payment slots on its confirm and its screen; Buy's reply that the amount is no free payment slot; the offer's payment-slot rows; External sale's payment slot | `slot-lot` |

A later row lands with the menu that holds it.

The worked self-custody P1 is the one in [sale](sale.md): base premium 4%, self-custody, no completed purchase in the 30 days before the sale of fiat 46,480. That P1 is not `+910000000001`.

### Message: wake word and menu

A P1 sends a wake word or other text while no screen is open, or P2 sends the menu key.

Each screen runs with the Code item the table above names. Digit `9` on the P1 main menu runs with Code item `no-reply`. Two cases start from a later item's records. With the worked P1's open sale, the dropped offer runs with Code item `send-offers`, and the cancelled sale runs with Code item `cancel-sale` ([roadmap](../roadmap.md)).

Given P1 `+910000000001`, display name `Ada`, and no open sale, `trade`, `buy`, and `TRADE` each show:

```
1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat
```

`trade` with a space before it, with a space after it, or with a line break after it shows that menu too.

Given the worked self-custody P1 and the open sale of fiat 46,480, `buy` shows that sale, and Buy is not on the screen. An offer to that P1 is dropped. It is not shown. The open sale stays the screen. That open sale's reserved fiat stays 46,480. When that sale is cancelled, there is no offer to show. While no screen is open, any other text gets no reply. Digit `9` on the P1 main menu repeats it. `0` on the main menu replies:

```
Thanks for securing generational wealth.
trade or buy opens the menu
```

The welcome from adding Ada, in custody mode, is exactly:

```
Hi Ada,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 3%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and I hold your sats until you ask for them. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.
```

Standing alone, the welcome from adding Bea, in self-custody, is exactly:

```
Hi Bea,

You can now buy bitcoin from me, right here in Signal.

Your base premium is 5%. Your premium drops as you buy more over 30 days.

Reply with the menu numbers, pay in fiat, and your sats go to your wallet. Anything else you type stays a normal chat with me.

Type 'trade' or 'buy' to begin your bitcoin journey.
```

Ada's `start` gets no reply. Ada's `TRADE` shows:

```
Ada, welcome to bitcoin.

1/5 Buy the same amount every month (a SIP). Don't time the market: buying low to sell high usually ends the other way round.
Reply: SIP
```

`ok` gets no reply. `0` gets no reply. `sip` with a space before it shows:

```
2/5 Bitcoin can fall 70% or more and stay below your buy price for years. Put in only money you won't need for four years. Nobody can promise returns, me included.
Reply: 4 years
```

`SIP` gets no reply, and the second step stays. `start` gets no reply. `buy` shows the second step again. `4 years` shows:

```
3/5 Bitcoin, not crypto. Other coins are gambling. Retiring early is a long-term hope, not a promise.
Reply: Bitcoin only
```

`Bitcoin only` shows:

```
4/5 Talk about bitcoin only on Signal. Look it up over a VPN or Tor.
Reply: Signal only
```

`Signal only` shows:

```
5/5 I hold your bitcoin until you ask for it.
Reply: You hold it
```

`I hold it` gets no reply. `You hold it` replies:

```
You're set. trade or buy opens the menu. Anything else stays a chat with me.
```

Ada has finished onboarding. `trade` shows the P1 main menu, and with spot 8,000,000 per bitcoin, `1` shows Buy.

Standing alone, Bea, in self-custody, at the fourth step, sends `Signal only`, and the reply is:

```
5/5 You hold your bitcoin. Lose the key, lose the bitcoin.
Reply: I hold it
```

`I hold it` finishes onboarding.

Standing alone, signal-cli rejects the second step that Ada's `sip` shows, and BB drops it. Ada's `trade` shows the second step.

An offer to that worked P1 shows `1` Accept and `0` Back, with screenshot `rate.png`, and does not wait for a wake word:

```
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
Base price: Rs. 80,00,000 per bitcoin

1. Accept
0. Back
```

Standing alone, signal-cli rejects that offer for a reason other than a network failure, and BB drops it. That P1's `trade` shows the P1 menu.

With Code item `accept-offer`, standing alone, with that P1 on that offer, `1` shows the address prompt, and signal-cli rejects that prompt for a reason other than a network failure. BB drops that send, and the offer stays. That P1's `trade` shows the address prompt again.

Standing alone, with that P1 on that offer, signal-cli rejects an announcement to that P1 for a reason other than a network failure. The offer stays. That P1's `0` replies `trade or buy opens the menu`.

Given P2 `+910000000000`, `menu` shows:

```
1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk
```

With Code item `record-lot`, given the worked lot recorded, that menu shows `3. Inventory (1)` in place of `3. Inventory (0)`, and with a second lot recorded, `3. Inventory (2)`. With Code item `lock-lot`, given the worked lot locked and a later lot recorded, it shows `3. Inventory (1)`. With Code item `add-p1`, given Ada added, it shows `4. Friends (1)` in place of `4. Friends (0)`. With Code item `deactivate-p1`, given the Ada, Bea, and Cid of the Open a friend seam below, it shows `4. Friends (3)`, and with Bea deactivated, `4. Friends (2)`.

`menu` from Inventory returns to that main menu. Digit `9` on the main menu repeats it. On that menu, text that is not a digit and not `menu` repeats it. `trade` from P2 shows that main menu, not the P1 menu.

### Message: reply on an open screen

A P1 or P2 sends a digit or a value while a screen is open.

The P1 menu with no open sale and no offer runs with Code item `p1-menu`. P1 main `5` shows More:

```
1. Refer a friend
0. Go back
```

More `0` shows the P1 main menu. Digits `2` and `9` on More each repeat More.

Each screen below runs with the Code item the table above names, except these cases, which start from a later item's records ([roadmap](../roadmap.md)):

- Status: a case with an offer sent and not accepted runs with Code item `send-offers`, a case with an accepted offer with Code item `accept-offer`, and a case with a confirmed receipt with Code item `confirm-fiat`. A case with more than one of these runs with the latest. The other Status cases run with Code item `mark-paid`.
- Buy: P2 Confirm fiat runs with Code item `confirm-fiat`. Cancel, before and after I've paid, and P2 Cancel run with Code item `cancel-sale`. A default minimum buy of 2,500 runs with Code item `default-minimum-buy`. The locked lot runs with Code item `lock-lot`. The acceptances with two offered lots run with Code item `accept-offer`.
- Add: a default minimum buy of `2500` runs with Code item `default-minimum-buy`.
- Custody-reserve payouts: the plugin-on cases run with Code item `electrum-send`, the lock with Code item `lock-lot`, and the lot closed at a loss with Code item `loss-close`.
- Acquisition fee: the lot closed at a loss runs with Code item `loss-close`, and its plugin-on case with Code item `electrum-send`.
- Offer: the pay screen and I've paid after the accept-an-offer command run with Code item `accept-offer`. The offer on a lot closed at a loss runs with Code item `loss-close`.
- The sale expiry runs with Code item `expire-sale`, and the offer expiry with Code item `expire-offer`.

One reply moves one screen. With spot 8,000,000 per bitcoin, P1 main `1` shows Buy:

```
1. Rs. 2,500
2. Rs. 5,000
3. Rs. 10,000
4. Rs. 25,000
5. Other amount
0. Go back
```

P1 main `1` with a space before it or after it shows Buy too.

For Ada, on the worked lot with no spot, P1 main `1` says there is no price, then shows the P1 main menu. Buy is not on the screen. No sale opens. The reply is:

```
There is no price now.

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat
```

Standing alone, Ada is on Buy at spot 8,000,000 per bitcoin, and the oracle then gives no spot. 65 minutes and 1 second after that spot was fetched, `1` is 2,500 and says there is no price. Confirm is not on the screen. No sale opens. The reply is:

```
There is no price now.

2. Change amount
0. Go back
```

`2` there prompts for another amount. `5` on Buy prompts for another amount:

```
Enter the amount, like 10,000.

0. Go back
```

`0` there shows Buy. `abc` and `00` each repeat that prompt, with `That was not accepted.` on the line above it. P1 main `2` shows Check bitcoin price. P1 main `4` shows FAQ, with `1` Premium, `2` Privacy, and `3` SIP:

```
1. Premium
2. Privacy
3. SIP
0. Go back
```

For the worked self-custody P1, with base premium 4% and no completed purchase in the 30 days, FAQ `1` replies:

```
How your premium works

Your base premium is 4%. Your buys over 30 days adjust it, with the buy you are making included:

Under Rs. 5,000: +3%, so 7%
Rs. 5,000 to under Rs. 10,000: +1%, so 5%
Rs. 10,000 to under Rs. 25,000: no change, so 4%
Rs. 25,000 to Rs. 50,000: −0.25%, so 3.75%
Above Rs. 50,000: −0.5%, so 3.5%

Your premium is never below 1%.

Your 30-day volume: Rs. 0
Your premium now: 7%

1. Premium
2. Privacy
3. SIP
0. Go back
```

Standing alone, base premium is 1%, and the last two of those five lines are `Rs. 25,000 to Rs. 50,000: −0.25%, so 1%` and `Above Rs. 50,000: −0.5%, so 1%`. With Code item `confirm-fiat`, given that P1's completed purchase of fiat 46,480 confirmed in the 30 days, FAQ `1` shows `Your 30-day volume: Rs. 46,480` and `Your premium now: 3.75%`.

FAQ `2` replies:

```
Privacy

This desk runs on my phone. It is an app on my device, not a cloud server.

• Signal encrypts our messages end to end.
• Your purchases stay in a database on my phone. If I back it up, the backup is encrypted.
• Bitcoin sent to your wallet moves on-chain, where anyone can see the transaction.
• Fiat goes to my account, and your bank or payment app can see it like any other transfer.

You already trust me in person. I see your Signal number and the details of each purchase.

1. Premium
2. Privacy
3. SIP
0. Go back
```

FAQ `3` shows that a SIP is a recurring buy, and that P2 configures it when the P1 asks. It replies `A SIP is a recurring buy. Ask me and I'll set one up.`, then FAQ. This screen does not configure one. No sale opens. FAQ `0` shows the P1 main menu.

P2 main `1` shows Open sales. P2 main `2` shows Payouts. P2 main `3` shows Inventory. P2 main `6` shows Desk. With no open sale, P2 main `1` replies `There is no open sale.`, then the P2 main menu. At spot 8,000,000 per bitcoin, with the worked lot open and no sale, Desk `1` shows Status:

```
Spot: Rs. 80,00,000 per bitcoin
Saleable sats: 1,066,666
Open sales: 0
Reserved fiat: Rs. 0
Purchase cost left: Rs. 80,000

0. Go back
```

When the oracle has no spot, its first line is `There is no spot now.`. `0` there shows Desk, and `9` repeats Status.

With no inventory lot, Status shows saleable sats 0, open-sale count 0, reserved fiat 0, and purchase cost left 0. With the worked lot offered and the P1's offer accepted, the lot stays offered, and Status shows saleable sats 506,666, open-sale count 1, reserved fiat 46,480, and purchase cost left 0. With both worked offers accepted and the lot closing, Status shows saleable sats 106,666, open-sale count 2, reserved fiat 80,000, and purchase cost left 0. With the worked lot open and no sale, saleable sats are 1,066,666, the open-sale count is 0, reserved fiat is 0, and purchase cost left is 80,000. With that lot recorded earlier than a newer open lot of purchase cost 20,000, net sats 266,666, and purchase cost left 20,000, the worked lot's purchase cost left is 80,000 and its saleable sats are 1,066,666. Status shows saleable sats 1,333,332 and purchase cost left 100,000. The open-sale count is 0. Reserved fiat is 0. With the open sale of fiat 46,480 on the worked lot, saleable sats are 506,666, the open-sale count is 1, reserved fiat is 46,480, and purchase cost left is 33,520. With the worked lot open, saleable sats 1,066,666, purchase cost left 80,000, and reserved fiat 0, and a newer offered lot of purchase cost 80,000, acquisition price 7,500,000 per bitcoin, and base price 8,000,000 per bitcoin whose offer the P1 has accepted, that offered lot stays offered, its saleable sats are 506,666, and its reserved fiat is 46,480. Status shows saleable sats 1,573,332, purchase cost left 80,000, open-sale count 1, and reserved fiat 46,480. With that offer sent and not accepted, Status shows saleable sats 1,066,666, open-sale count 0, reserved fiat 0, and purchase cost left 80,000. Standing alone, the worked lot has recovered fiat 78,000, saleable sats 91,666, and purchase cost left 2,000. A newer lot is open, with purchase cost 20,000, net sats 266,666, saleable sats 266,666, and purchase cost left 20,000. No open sale exists. Status shows saleable sats 358,332 and purchase cost left 22,000. The open-sale count is 0. Reserved fiat is 0. Standing alone, the worked lot has recovered fiat 78,000, saleable sats 91,666, and purchase cost left 2,000, and the newer open lot has saleable sats 266,666 and purchase cost left 20,000. P1 names 10,000. The sale opens on the newer lot. That open sale is the only one. That lot's saleable sats are 146,474, its reserved fiat is 10,000, and its purchase cost left is 10,000. The worked lot stays at saleable sats 91,666 and purchase cost left 2,000. Status shows saleable sats 238,140 and purchase cost left 12,000. The open-sale count is 1. Reserved fiat is 10,000. Standing alone, with those two open lots in that state and a third offered lot whose offer of 46,480 another P1 has accepted, so that offered lot stays offered with saleable sats 506,666 and reserved fiat 46,480, Status shows saleable sats 744,806, open-sale count 2, reserved fiat 56,480, and purchase cost left 12,000. With the worked lot offered and no acceptance, and no other lot, Status shows saleable sats 1,066,666, open-sale count 0, reserved fiat 0, and purchase cost left 0. With both worked offers accepted and both receipts confirmed, the lot is settlement pending and it is the only lot. Status shows saleable sats 106,666, open-sale count 0, reserved fiat 0, and purchase cost left 0. Standing alone, both worked offers are accepted, the lot is closing, and a newer open lot of purchase cost 20,000, net sats 266,666, saleable sats 266,666, and purchase cost left 20,000 has no open sale. Every open sale is on the closing lot. Status shows saleable sats 373,332 and purchase cost left 20,000. The open-sale count is 2. Reserved fiat is 80,000. Standing alone, the worked lot is open and was recorded earlier, with no open sale. A newer offered lot has purchase cost 80,000, acquisition price 7,500,000 per bitcoin, and base price 8,000,000 per bitcoin. Its accepted sale of 46,480 has been confirmed. That lot stays offered. Reserved fiat on it is 0. No open sale exists. Status shows saleable sats 1,066,666, open-sale count 0, reserved fiat 0, and purchase cost left 80,000. Standing alone, the worked lot is open with a sale of 46,480. Its saleable sats are 506,666, its reserved fiat is 46,480, and its purchase cost left is 33,520. A newer offered lot has purchase cost 80,000, acquisition price 7,500,000 per bitcoin, and base price 8,000,000 per bitcoin. Another P1 has accepted that offer. That offered lot stays offered. Its saleable sats are 506,666 and its reserved fiat is 46,480. Status shows saleable sats 1,013,332, purchase cost left 33,520, open-sale count 2, and reserved fiat 92,960. Standing alone, the worked lot is offered and a newer lot is offered, each with purchase cost 80,000, acquisition price 7,500,000 per bitcoin, and base price 8,000,000 per bitcoin. Neither offer has been accepted. No lot is open. Each lot's saleable sats are 1,066,666 and its reserved fiat is 0. Status shows saleable sats 2,133,332, open-sale count 0, reserved fiat 0, and purchase cost left 0. Standing alone, both worked offers are accepted, the allocations are 560,000 and 400,000 sats, and both receipts are confirmed. That offered lot is settlement pending. Its saleable sats are 106,666 and its reserved fiat is 0. A newer offered lot has purchase cost 80,000, acquisition price 7,500,000 per bitcoin, and base price 8,000,000 per bitcoin. It is confirmed more than 30 days after those receipts. Both of its offers are accepted, the allocations are 560,000 and 400,000 sats, and both receipts are confirmed. It is settlement pending. Its saleable sats are 106,666 and its reserved fiat is 0. No open sale exists. No lot is open. No lot is offered. Status shows saleable sats 213,332, open-sale count 0, reserved fiat 0, and purchase cost left 0. P2 main `5` answers `To be implemented.`.

Given P2 is adding a P1, the Signal number `+910000000003` has been entered, `+910000000001` is already a P1, and the base premium `3%` has been accepted, the introduction menu shows `1` Yes, `2` No, and `0` Go back. `0` returns to the base premium prompt. `2` names no introduction. The referral share prompt does not appear. The next prompt is the default trade amount. `0` on that prompt returns to the introduction menu. Standing alone, `1` on the introduction menu shows the friend list. `0` returns to the introduction menu and does not name an introduction. The row for `+910000000001` prompts for the referral share. `0` returns to the friend list and does not set a share. `0%` is that share. The next prompt is the default trade amount. `0` on that prompt returns to the referral share prompt. The lot comment, the external-sale note, and the announcement file each have a menu of `1` Enter, `2` Skip, and `0` Go back. Skip leaves the field empty. `0` on the value prompt returns to that menu. A comment or a note whose whole text is `0` returns to that menu. Back from the next step returns to that menu.

On the worked lot, plugin off, spot 8,000,000 per bitcoin, the worked self-custody P1's default trade amount is 46,480 ([offer](offer.md)). Standing alone, Buy `1` shows fiat 2,500, premium 7%, price 8,560,000 per bitcoin, sale allocation 29,205 sats, and Confirm:

```
Amount: Rs. 2,500
You receive: 29,205 sats
Spot: Rs. 80,00,000 per bitcoin
Your price: Rs. 85,60,000 per bitcoin
Your premium: 7%

1. Confirm
2. Change amount
0. Go back
```

`2` prompts for another amount. `0` shows Buy. Confirm leads to the address prompt:

```
Enter your bitcoin address.

0. Go back
```

`0` there shows that price screen. The address prompt accepts `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. That address is the destination. The open-a-sale command is sent with 2,500 and carries that destination. The open sale is fiat 2,500 and sale allocation 29,205 sats. Reserved fiat is 2,500. The reply is the pay screen:

```
Pay Rs. 2,500 to p2-lot@fixture.

1. I've paid
2. Cancel
```

`1` there is I've paid. It replies:

```
⏳ Waiting for me to confirm your Rs. 2,500 to p2-lot@fixture.

This may take a few minutes to a few hours. You'll get a message when I confirm it.
```

That screen has no rows, and any digit repeats it. `0` on the pay screen repeats it. During that sale, `buy` and `trade` each show the pay screen, and after I've paid, the screen I've paid replied. The P2 main menu's first row is `1. Open sales (1)`.

Standing alone, the address prompt also accepts `bc1p0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vqzk5jj0`, `1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2`, and `3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy`. Each opens the sale of fiat 2,500 with that address as its destination. Standing alone, it refuses `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlj` and `1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN3`, whose checksums fail, the segwit version 2 address `bc1z0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vq2tdauy`, the testnet address `tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx`, and the Lightning invoice `lnbc2500u1pvjluezpp5qqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqqqsyqcyq5rqwzqfqypq`. Each refusal repeats the prompt with `That was not accepted.` on the line above it. No sale opens. Reserved fiat stays 0.

Standing alone, with no open sale, Other amount `46480` shows fiat 46,480, 560,000 sats, price 8,300,000 per bitcoin, premium 3.75%, and Confirm, as `Amount: Rs. 46,480`, `You receive: 560,000 sats`, `Spot: Rs. 80,00,000 per bitcoin`, `Your price: Rs. 83,00,000 per bitcoin`, and `Your premium: 3.75%` above those three rows. Confirm leads to the address prompt. The address prompt accepts `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. That address is the destination. The open-a-sale command is sent with the fiat amount 46,480 and carries that destination. The open sale is fiat 46,480 and sale allocation 560,000 sats. A Lightning invoice is refused, and the address prompt repeats. In custody mode the same amount sends the open-a-sale command with no address and no destination. The pay screen shows fiat account `p2-lot@fixture` and 46,480. I've paid tells P2. The sale stays open. P2 Confirm fiat on that open sale sends the confirm-fiat command. Before I've paid, `2` Cancel sends the cancel-a-sale command. Reserved fiat is 0. There is no open sale. `buy` shows the P1 menu. After I've paid, Cancel is not on the screen. The P1's cancel leaves the sale open. Reserved fiat stays 46,480. P2 Cancel sends the cancel-a-sale command. A clock 24 hours after that sale opened, with no I've paid, no confirmation, and no cancellation, expires it. `buy` shows the P1 menu, and the sale is not on the screen. Reserved fiat is 0. Standing alone, I've paid, then a clock 24 hours after that sale opened, leaves the sale open. Reserved fiat stays 46,480.

The alert cases run with Code item `mark-paid`. Given that open sale, the worked self-custody P1's nickname `Wren`, and P2 on the main menu, the P1's I've paid sends P2, in Note to Self, only this alert, which opens that sale as P2's screen:

```
Wren marked Rs. 46,480 as paid.
Check p2-lot@fixture.

1. Confirm fiat
2. Cancel
0. Go back
```

`0` there shows Open sales:

```
Choose the sale to open.

1. Wren — Rs. 46,480
0. Go back
```

`1` there shows that sale:

```
Wren — Rs. 46,480
Fiat account: p2-lot@fixture

1. Confirm fiat
2. Cancel
0. Go back
```

Its `0` shows Open sales. The sale stays open. Reserved fiat stays 46,480. `9` on the alert shows that sale too. Standing alone, P2 has no screen, or has the stored screen `not a screen`, which BB does not know. The alert is the same, and its `0` shows Open sales. Standing alone, signal-cli rejects that alert for a reason other than a network failure, and BB drops it. P2's `0` gets no reply. P2's `menu` shows the P2 main menu, whose `1` shows Open sales with that sale.

Standing alone, P2 is at Record a lot's confirm at I've paid. BB sends P2 this notice in place of that alert, and `1` then records the lot. The sale stays open.

```
Wren marked Rs. 46,480 as paid. Check p2-lot@fixture, then confirm the fiat in Open sales.
```

Standing alone, P2 is on Open sales, or on that sale there. BB sends P2 that notice, and `1` on Open sales then shows that sale. Standing alone, the worked P1C, nickname `Cid`, has an open sale of fiat 33,520 too, and P2 is on the main menu. Wren marks I've paid, and then Cid does. BB sends P2 that alert for Wren's sale, and then the notice `Cid marked Rs. 33,520 as paid. Check p2-lot@fixture, then confirm the fiat in Open sales.` `9` then shows Wren's sale. `2` on that alert runs with Code item `cancel-sale`, and shows [Cancel](#message-cancel)'s confirm. `1` on it runs with Code item `confirm-fiat`, and does what `1` on that sale in Open sales does ([Confirm fiat](#message-confirm-fiat)).

On that lot, Buy shows at spot 8,000,000 per bitcoin, and the oracle then gives no spot. 65 minutes and 1 second after that spot was fetched, Other amount `46480` says `There is no price now.`, with `2. Change amount` and `0. Go back` below it. Confirm is not on the screen. No sale opens. Reserved fiat stays 0.

With spot 6,000,000 per bitcoin, P1 main `1` says `Sats are not available for sale now.`, then shows the P1 main menu. Buy is not on the screen. No sale opens. Reserved fiat stays 0. Standing alone, with spot 7,600,000 per bitcoin, P1 main `1` shows Buy, because the price of 1,000 is 8,132,000 per bitcoin. Standing alone, Buy shows at spot 8,000,000 per bitcoin, and spot then moves to 6,000,000 per bitcoin. 5 minutes after the first fetch, Other amount `46480` says `Sats are not available for sale now.`, with `0. Go back` below it, because its price is 6,225,000 per bitcoin. `2` there repeats that screen. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. Standing alone, a newer lot is open, with purchase cost 20,000, acquisition price 4,000,000 per bitcoin, base price 5,000,000 per bitcoin, and net sats 500,000. At spot 6,000,000 per bitcoin, P1 main `1` shows Buy, and Buy `1` shows `Amount: Rs. 2,500`, `You receive: 38,940 sats`, `Spot: Rs. 60,00,000 per bitcoin`, `Your price: Rs. 64,20,000 per bitcoin`, `Your premium: 7%`, and Confirm. That price is below the worked lot's base price and at least the newer lot's.

With spot 8,000,000 per bitcoin, Other amount `50001` says `That is above the maximum buy of Rs. 50,000.`, with `2. Change amount` and `0. Go back` below it. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. P2 gets no notice. Standing alone, the worked lot is open with no recovered fiat and base price 8,000,000 per bitcoin. A newer lot is open, with purchase cost 20,000, acquisition price 4,000,000 per bitcoin, base price 5,000,000 per bitcoin, and net sats 500,000. Spot is 6,000,000 per bitcoin. Other amount `25000` shows:

```
I can't fill this right now. Try a smaller amount, or check back later.
Available now: 320,512 sats, for Rs. 20,000

2. Change amount
0. Go back
```

Confirm is not on the screen. No sale opens. Reserved fiat on both lots stays 0. P2's Note to Self says `Wren wants to buy Rs. 25,000, and no open lot has room for it. Record an open lot in Inventory.`, and P2's screen stays as it is. `1` repeats that P1's screen, and sends P2 nothing. Standing alone, with spot 7,700,000 per bitcoin, Other amount `30000` shows that screen with `Available now: 312,175 sats, for Rs. 24,999`, because its price of 7,988,750 per bitcoin is below the base price and 24,999 has price 8,008,000 per bitcoin. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. This screen runs with Code item `oversized-request`.

The default minimum buy is 1,000. With spot 8,000,000 per bitcoin, Other amount `999` says `That is below the default minimum buy of Rs. 1,000.`, with `2. Change amount` and `0. Go back` below it. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. Standing alone, Other amount `1000` shows fiat 1,000, premium 7%, price 8,560,000 per bitcoin, and Confirm. Confirm leads to the address prompt. The address prompt accepts `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. That address is the destination. The open-a-sale command is sent with 1,000 and carries that destination. The open sale is fiat 1,000. Reserved fiat is 1,000. Standing alone, the default minimum buy is 2,500, the worked lot is open, and that P1 has no open sale. Other amount `2499` says the amount is below the default minimum buy. Confirm is not on the screen. No sale opens. Reserved fiat stays 0.

Given an external sale of 795,720 sats for 79,572 fiat, Other amount `1000` says `I can't fill this right now. Try a smaller amount, or check back later.`, with `2. Change amount` and `0. Go back` below it. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. P2's Note to Self says `Wren wants to buy Rs. 1,000, and no open lot has room for it. Record an open lot in Inventory.` Standing alone, Other amount `428` shows that screen. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. Standing alone, Other amount `400` shows that screen. Confirm is not on the screen. No sale opens. Reserved fiat stays 0. Recovered fiat stays 79,572. Standing alone, with no external sale, Buy shows at spot 8,000,000 per bitcoin, and spot then moves to 6,000,000 per bitcoin. 5 minutes after the first fetch, Other amount `999` says `Sats are not available for sale now.`, with `0. Go back` below it, because its price is 6,420,000 per bitcoin, below the base price. No sale opens. Reserved fiat stays 0. These screens run with Code item `final-sale`.

Given no lot, Buy `3` shows:

```
I can't fill this right now. Try a smaller amount, or check back later.

2. Change amount
0. Go back
```

Confirm is not on the screen. No sale opens. P2's Note to Self says `Wren wants to buy Rs. 10,000, and no lot is open. Record an open lot in Inventory.` `1` repeats that P1's screen, and sends P2 nothing. Given the worked lot locked, Other amount `46480` shows that screen. No sale opens. Reserved fiat stays 0. Recovered fiat stays 80,000. Given one offered lot and no open lot, Other amount `2500` shows that screen. No sale opens. Reserved fiat stays 0. Given two offered lots and no open lot, Other amount `2500` shows that screen. No sale opens. Reserved fiat on both lots stays 0. P2's Note to Self says `Wren wants to buy Rs. 2,500, and no lot is open. Record an open lot in Inventory.`, and P2's screen stays as it is. Given that the worked P1 and the P1C each got an offer on the older lot and then on the newer one, and that P1 named `2500` after `trade`, that P1 has left their offer, and an acceptance by that P1 does not open a sale. Reserved fiat on both lots stays 0. The P1C is still on the newer lot's offer. `1` there opens a sale of 33,520 on the newer lot and shows `Pay Rs. 33,520 to p2-lot@fixture.` above `1. I've paid` and `2. Cancel`. The older lot's reserved fiat stays 0. Standing alone, the default minimum buy is 2,500. Given two offered lots and no open lot, Other amount `2499` shows that screen, and P2's Note to Self names Rs. 2,499.

Given the worked lot settlement pending, custodial sats 320,000, the 560,000 sats not yet paid, and no reserve address, Payouts counts that custody-reserve payout and `2` lists the lot. The reserve-address prompt accepts `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, and its confirm sends the give-the-reserve-address command. The payout batch is not yet acknowledged, so no payout is returned and the daemon is not told to send. The lot stays listed. That command records the address in both modes. The row shows the reserve address and says no payout is returned yet. Acknowledge is not on that row. With the plugin off, acknowledging that payout batch sends the acknowledge-a-payout command with an on-chain fee of 2,000 sats. That command returns one custody-reserve payout of 320,000 sats to that address, and the row shows it. Opening that lot then does not offer the acquisition fee, and the row stays 320,000 sats. Acknowledge sends the acknowledge-a-payout command. With the plugin on, when that payout batch is acknowledged and the 30,000 was entered before that moment, BB tells the daemon to send 350,000 sats and the row shows that sent payout. Standing alone, no acquisition fee was entered, so BB tells the daemon to send 320,000 sats. Entering 30,000 after that send does not record. The row stays 320,000 sats. No further custody-reserve payout is sent. Acknowledge sends the acknowledge-a-payout command and omits the fee argument. The lot locks. Standing alone, the lot closed at a loss by send-now allocations of 946,416 sats and 120,250 sats, the entire net sats, with an entered acquisition fee of 30,000 sats, no custodial sats, and no send-later allocation, is on Payouts `2`. None of that fee is withheld from the lot.

Opening the worked lot closed at a loss offers `6` Acquisition fee. Entering 30,000, then Confirm, sends the enter-the-acquisition-fee command. The acquisition fee is 30,000 sats. Opening that lot again does not offer the acquisition fee. Standing alone, the lot is closed at a loss by send-now allocations of 946,416 sats and 120,250 sats, the entire net sats, with no custodial sats and no send-later allocation. That payout batch is acknowledged. Entering 30,000, then Confirm, sends the enter-the-acquisition-fee command. The acquisition fee is 30,000 sats. No payout is returned and the daemon is not told to send. The lot is on Payouts `2`. The reserve-address prompt accepts `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`, and its confirm sends the give-the-reserve-address command. With the plugin on, that command records the address and BB tells the daemon to send 30,000 sats to that address. The reply is `Reserve address recorded.`, then that payout's row, which says `No payout is returned yet.` on its own line. No manual payout is returned. With the plugin off, that command returns 30,000 sats to that address. The lot stays closed at a loss.

Given the worked lot closing, the acquisition fee not yet entered, and the P1's completed self-custody purchase of 46,480 not yet in a payout batch, opening the lot shows `6` Acquisition fee and `7` Pay now. `7` asks for that payout batch. With the plugin off, BB returns the manual batch for that purchase, and the lot is then on Payouts `1`.

This Payouts `1` row runs with Code item `electrum-send`, which sends with the plugin on. Given the Electrum plugin is on and BB has told the daemon to send an open lot's completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, whether Pay now or the clock 168 hours after the lot was recorded, sent it, Payouts `1` lists that batch. Pay now replies `Payout batch of 50,000 sats sent. It is in Payouts.` above the lot's screen. No manual payout is returned. Standing alone, the daemon gives no answer to that Pay now, which replies `Electrum signed no payout batch. Use Pay now to try again.` above the lot's screen and records nothing. Acknowledge sends the acknowledge-a-payout command and omits the fee argument. The screen does not ask. The recorded fee stays the 2,000 sats the daemon reported. The lot stays open. Given the offered lot, before any acceptance, P2 uses Pay now before the 168 hours, while the lot is offered, and BB tells the daemon to send a send-now external sale of 50,000 sats for 4,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. The clock 168 hours after the lot was recorded is after the 24 hours, and the lot is no longer offered, so that clock is not this send. The lot was recorded at the time it was offered. Payouts `1` lists that batch. Acknowledge sends the acknowledge-a-payout command and omits the fee argument. The screen does not ask. The recorded fee stays the 2,000 sats the daemon reported. The lot stays offered. Recovered fiat stays 4,000. The offers are not expired. Given the worked lot closing after the P1 receipt of 46,480 is confirmed, recovered fiat is 46,480, reserved fiat is 33,520, and the P1C sale of 33,520 fiat stays open. That completed P1 purchase does not expire. P2 uses Pay now while that P1C sale's 24 hours have not ended, and BB tells the daemon to send the completed purchase of 560,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. Payouts `1` lists that batch. Acknowledge sends the acknowledge-a-payout command and omits the fee argument. The screen does not ask. The recorded fee stays the 2,000 sats the daemon reported. Reserved fiat stays 33,520. The lot stays closing. It is not settlement pending and it is not locked. When that P1C sale's 24 hours end, that open sale expires, reserved fiat is 0, recovered fiat stays 46,480, and the lot is open. Standing alone, that batch was not acknowledged before the P1C sale expired. It is still on Payouts `1`. Acknowledging it then leaves the lot open. The send at 168 hours is after those 24 hours, so it is not this Pay now.

This Payouts `1` row runs with Code item `electrum-send` too. Given the Electrum plugin is on and an open restored lot whose payout batch of 50,000 sats was returned, Payouts `1` lists that batch, and its row says that the lot was restored and to check the inventory wallet before paying. Acknowledge asks for the on-chain fee, and `2000`, then Confirm, sends the acknowledge-a-payout command with 2,000 sats. Standing alone, the worked lot is a restored lot, settlement pending, with its payout batch acknowledged. The reserve-address confirm for `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` has the line `Confirm returns this payout. Its address and the acquisition fee cannot change after that.`, and `1` replies `Custody-reserve payout of 320,000 sats returned.` The daemon is not told to sign.

P2 Add, at the Signal-number prompt, accepts `+910000000001`. `+91000000` repeats the prompt, says a `+91` number has 10 digits after `+91`, and does not record. `+9100000000011` does the same. `+10000000001` is accepted. Given Ada's values entered, the confirm shows `+910000000001`. Before the default minimum buy is set, it is `1000`. Default trade amount `999` repeats the prompt and says the amount is below the default minimum buy, and does not record. Default trade amount `1000` records. Default trade amount `2499` records. When the default minimum buy is `2500`, default trade amount `2499` repeats the prompt and says the amount is below the default minimum buy, and does not record. Default trade amount `2500` records. Default trade amount `50001` repeats the prompt and shows `Rs. 50,000`, and does not record. Record a lot, at the net-sats prompt, accepts `1066666`. Announce, at the message prompt, accepts `Desk note`.

Default minimum buy prompts for the fiat amount. Confirming `999` repeats that prompt, says the amount is below the lowest default minimum buy, and leaves the default minimum buy `1000`. Confirming `50001` repeats that prompt, shows `Rs. 50,000`, and leaves the default minimum buy `1000`. Given an open sale, confirming `999` repeats that prompt, says the amount is below the lowest default minimum buy, and leaves the default minimum buy `1000`. Given an open sale, confirming `50001` repeats that prompt, shows `Rs. 50,000`, and leaves the default minimum buy `1000`. Given an open sale, no offer that was not accepted and has not expired, and no offered or open lot, confirming `2500` repeats that prompt, says there is an open sale, and leaves the default minimum buy `1000`. Given an offered lot and an offer that was not accepted and has not expired, and no open sale, confirming `2500` repeats that prompt, says an offer has not been accepted and has not expired, says a lot is offered, and leaves the default minimum buy `1000`. Given an open lot, no open sale, and no offer that was not accepted and has not expired, confirming `2500` repeats that prompt, says a lot is open, and leaves the default minimum buy `1000`. Given an offered lot, no open sale, and no offer that was not accepted and has not expired, confirming `2500` repeats that prompt, says a lot is offered, and leaves the default minimum buy `1000`. Standing alone, with no open sale, no offer that was not accepted and has not expired, and no offered or open lot, confirming `2500` replaces the default minimum buy. It is `2500`.

`1` on the worked P1's offer prompts for one mainnet address, with the copy of Buy's address prompt: `Enter your bitcoin address.`, with `0. Go back` below it. The address prompt accepts `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. That address is the destination. The accept-an-offer command is sent and carries that destination. The open sale is fiat 46,480 and sale allocation 560,000 sats. Reserved fiat is 46,480. The lot stays offered. A Lightning invoice is refused, and the address prompt repeats with `That was not accepted.` on the line above it. In custody mode, `1` sends the accept-an-offer command with no address and no destination. The pay screen shows fiat account `p2-lot@fixture` and 46,480, as `Pay Rs. 46,480 to p2-lot@fixture.` above `1. I've paid` and `2. Cancel`. I've paid tells P2. The sale stays open. `0` on the offer is Back and reserves nothing. `0` on the address prompt returns to the offer, with its screenshot, and reserves nothing. A clock 24 hours after the lot was offered, with no acceptance, expires the offer. `1` says `The offer has expired.` on the line above the offer, with its screenshot, does not ask for an address, and does not show the pay screen. No sale opens. The offer stays. Nothing is reserved.

Given that P1 offer sent, and then an external sale of 1,000,000 sats for 40,000 fiat on that lot, recovered fiat is 40,000 and saleable sats left are 66,666. `1` says `The fiat or the sats do not fit.` on the line above the offer, with its screenshot, does not ask for an address, and does not show the pay screen. No sale opens. The offer stays. The lot stays offered. Recovered fiat stays 40,000. Reserved fiat stays 0. Standing alone, that P1 is at the offer's address prompt when that external sale records. `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` gets that same reply, and no sale opens.

Given the offered lot closed at a loss by send later of 946,416 sats for 59,151 fiat and send later of 120,250 sats for 4,810 fiat, recovered fiat is 63,961 and saleable sats are 0. The P1 offer was sent before that close. `1` says `The lot is closed at a loss.` on the line above the offer, with its screenshot, does not ask for an address, and does not show the pay screen. No sale opens. The offer stays. The lot stays closed at a loss. Recovered fiat stays 63,961. Reserved fiat stays 0. When the 24 hours end, the offers expire and the lot stays closed at a loss.

With Code item `outbound-queue`, given P1 `+910000000001` on More, before signal-cli has answered the send that showed More, `1` gets no reply and leaves More. `trade` sends More again. Once signal-cli answers the first of those two sends with a timestamp, `0` gets no reply. Once it answers the second, `0` shows the P1 main menu.

### Message: later row

A P1 or P2 sends the digit of a later row, or of a row whose Code item has not landed.

A P1 later row with no open sale and no offer runs with Code item `p1-menu`. More `1` replies:

```
To be implemented.

1. Refer a friend
0. Go back
```

A P2 later row runs with the Code item that lands its menu in the table above ([roadmap](../roadmap.md)).

With Code item `p2-menu`, P2 main `5` replies this, and `2` does until Code item `payout-batch` lands:

```
To be implemented.

1. Open sales (0)
2. Payouts (0)
3. Inventory (0)
4. Friends (0)
5. Reports
6. Desk
```

Each of these replies `To be implemented.` and shows the same menu: P1 Purchases `2` and `3`; P1 More `1`; Payout batch `2` Mark one paid and `3` Payment failed; Payouts `3` and `4`; a lot's screen `3`, `4`, and `5`; a friend's screen `3`; a P1C's screen `5`; P2 main `5` Reports; Desk `3` Wallet; and Phone `1`, `2`, and `3`. The digit of each row stays. Reports, Wallet, the referral payout, and SIP do not open.

### Message: Inventory and Record a lot

P2 sends a digit or a value on Inventory, on a lot's screen, or on a screen of Record a lot.

This runs with Code item `record-lot` ([roadmap](../roadmap.md)). A locked lot leaves Inventory's list with Code item `lock-lot`, which lands Archive.

Given no lot, P2 main `3` shows Inventory:

```
1. Record a lot
2. Open a lot
3. Archive
0. Go back
```

`9` and `hello` each repeat it. `0`, `menu`, and `Menu` each show the P2 main menu. `2` replies `There is no lot to open.`, then the four rows. `3` replies `There is no locked lot.`, then the four rows.

Given the worked lot locked ([lot](lot.md)), P2 main `3` shows the four rows with no lot above them, and `2` replies `There is no lot to open.`, then the four rows. `3` shows Archive:

```
Lot 1: locked
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 186,666 sats left, Rs. 0 to recover

0. Go back
```

Archive lists each locked lot in the order the lots were recorded, with a blank line after each lot. `9` and `hello` each repeat it. `0` shows Inventory. Standing alone, a later lot is recorded. Inventory lists only lot 2, and `2` shows lot 2's screen. Archive lists only lot 1. Standing alone, P2 is on Inventory listing lot 1 settlement pending when lot 1 locks. `2` replies `There is no lot to open.`, then the four rows. Archive cases run with Code item `lock-lot`.

Inventory `1` prompts `1/7 Enter the sats to sell.` `1066666` prompts `2/7 Enter the acquisition price per bitcoin, like 92,00,000.` `7500000` prompts `3/7 Enter the base price per bitcoin, like 95,00,000.` `8000000` prompts `4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.` Each of those four prompts has `0. Go back` below it. `p2-lot@fixture` shows the offered menu:

```
5/7 Offer this lot to your friends?

1. Yes
2. No
0. Go back
```

`2` shows the comment menu:

```
6/7 Add a comment? You can skip it.

1. Enter
2. Skip
0. Go back
```

`2` shows the confirm:

```
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat account: p2-lot@fixture
Not offered
No comment

1. Confirm
0. Go back
```

`1` records the worked lot of [inventory](inventory.md), which is open, and replies:

```
Lot 1 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back
```

`9` then shows that reply without its first line. `3` then replies `There is no locked lot.`, then that reply without its first line. `2` then shows that lot's screen:

```
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
0. Go back
```

`6`, `7`, `9`, and `hello` each repeat that screen. `1` opens External sale. `2` opens Lot sales. `0` shows Inventory with that lot. Standing alone, `Menu` on that screen shows the P2 main menu.

The same messages with the net sats `266666` then record a second lot, and the reply is:

```
Lot 2 recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

Lot 2: open
Lot Opening: 266,666 sats, Rs. 20,000 purchased
Current: 266,666 sats left, Rs. 20,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back
```

`2` then prompts `Enter the lot number.` `3` and `abc` each repeat that prompt. With Code item `add-p1`, each repeat has `That was not accepted.` on the line above it. `2` shows the second lot's screen, which is the screen above with `Lot 2`, `266,666` in place of each `1,066,666`, and `Rs. 20,000` in place of each `Rs. 80,000`. `0` shows Inventory with both lots. Standing alone, `0` at that prompt shows Inventory with both lots. Standing alone, `1` at that prompt shows the first lot's screen.

Standing alone, comment menu `1` prompts `6/7 Enter the comment.`, with `0. Go back` below it. `0` returns to the comment menu. `1` and then `March buy` show that confirm with `Comment: March buy` in place of `No comment`. `1` then replies `Lot 1 recorded.`, then Inventory with that lot, which shows no comment. `2` then shows that lot's screen with the line `Comment: March buy` below `p2-lot@fixture`. Standing alone, `0` on that confirm with the comment returns to the comment menu, and `2` shows the confirm with `No comment`.

A prompt repeats on a value it rejects and keeps none of it. The net-sats prompt repeats on `-1`, `+5`, `abc`, `1.5`, and `00`. With Code item `add-p1`, each repeat in this paragraph has `That was not accepted.` on the line above the prompt. Standing alone, the reply to `abc` at the net-sats prompt is exactly `That was not accepted.`, a line break, `1/7 Enter the sats to sell.`, two line breaks, and `0. Go back` The acquisition-price prompt and the base-price prompt each repeat on `abc`, `00`, and `Rs. 75,00,000`. Each also repeats on `1`, `99999`, and `100000001`, with `A price is from Rs. 1,00,000 to Rs. 10,00,00,000 per bitcoin.` on the line above it. Standing alone, the acquisition price `100000` and the base price `100000000` show that confirm with `Base price: Rs. 10,00,00,000 per bitcoin`. Standing alone, the acquisition price `100000000` and the base price `100000` show that confirm with `Base price: Rs. 1,00,000 per bitcoin`. The fiat-account prompt and the comment prompt each repeat on a message of three spaces, and on file `qr.png` of type `image/png` with no text. The values of the worked lot after them show the confirm above. Standing alone, `10,66,666`, `75,00,000`, and `80,00,000` in place of the worked lot's three numbers show that confirm. Standing alone, with the net sats `1`, the acquisition-price prompt repeats on `7500000`, at which the purchase cost would be 0. Standing alone, with the net sats `1000001`, that confirm shows `Net sats: 1,000,001` and `Purchase cost: Rs. 75,000`. `1` then records a lot that Inventory shows with `Lot Opening: 1,000,001 sats, Rs. 75,000 purchased`. Standing alone, with the net sats `20`, that confirm shows `Purchase cost: Rs. 2`. Standing alone, with the base price `12500000`, that confirm shows `Base price: Rs. 1,25,00,000 per bitcoin`.

`9` repeats the offered menu, the comment menu, and the confirm.

The next cases run with Code item `offered-lot`. `1` on the offered menu prompts `5/7 Send a screenshot of the base price.`, with `0. Go back` below it. `hello` repeats that prompt, and so does file `notes.pdf` of type `application/pdf`. With Code item `add-p1`, each repeat has `That was not accepted.` on the line above it. `0` returns to the offered menu. File `rate.png` of type `image/png`, with no text, shows the comment menu. `0` there returns to the screenshot prompt. Standing alone, files `notes.pdf` of type `application/pdf`, `spot.png` of type `image/png`, and `rate.png` of type `image/png`, in one message with no text, show the comment menu, and `2` then shows that confirm with `Screenshot: spot.png`. `2` shows the confirm with these two lines in place of `Not offered`:

```
Offered
Screenshot: rate.png
```

`1` records the worked lot as an offered lot with screenshot `rate.png`, and replies:

```
Lot 1 recorded.
Lot 1: offered
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,066,666 sats left, Rs. 80,000 to recover

1. Record a lot
2. Open a lot
3. Archive
0. Go back
```

Standing alone, `0` on that confirm returns to the comment menu, and `2` shows that confirm again.

`0` goes back one screen: from that confirm to the comment menu, then to the offered menu, the fiat-account prompt, the base-price prompt, the acquisition-price prompt, the net-sats prompt, and Inventory. Standing alone, `0` three times from that confirm returns to the fiat-account prompt, and `p2-lot@fixture`, `2`, and `2` show that confirm again. Standing alone, `Menu` at the fiat-account prompt shows the P2 main menu.

The next cases run with Code item `deposit-address`. Given the Electrum plugin is on and the fixture daemon gives `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, comment menu `2` shows that confirm with `Deposit address: bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` on the line below `No comment`:

```
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat account: p2-lot@fixture
Not offered
No comment
Deposit address: bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

1. Confirm
0. Go back
```

`9` and a restart each show it again, and the daemon is asked once. `1` records the worked lot with the reply above. Standing alone, `0` returns to the comment menu, the daemon then gives `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`, and `2` shows that confirm with that address. Standing alone, `1` and `March buy` show that confirm with `Comment: March buy` in place of `No comment`. Given the daemon gives no address, comment menu `2` shows:

```
7/7 Electrum gave no deposit address.

1. Retry
0. Go back
```

`9`, `hello`, and a restart each repeat it. `1` asks again and shows it again. When the daemon then gives `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, `1` shows the confirm with it. Standing alone, `0` returns to the comment menu. Standing alone, `1` and `March buy` show it too, the daemon then gives `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, and `1` shows the confirm with that address and `Comment: March buy` in place of `No comment`.

The next case runs with Code item `external-sale`. Given the worked lot and an external sale of 795,720 sats for 79,572 fiat, Inventory shows that lot as:

```
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 270,946 sats left, Rs. 428 to recover
```

### Message: External sale

P2 sends a digit or a value on a screen of External sale.

This runs with Code item `external-sale` ([roadmap](../roadmap.md)). The lot is the worked lot of [inventory](inventory.md), and the recipient is `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`.

Given P2 on that lot's screen, `1` prompts:

```
Enter the sats sold.

0. Go back
```

`50000` prompts:

```
Enter the fiat received, like 10,000.

0. Go back
```

`4000` shows the note menu:

```
Add a note? You can skip it.

1. Enter
2. Skip
0. Go back
```

`2` shows:

```
Send the sats now or later?

1. Send now (To a recipient address, in the next payout batch)
2. Send later (With the custody-reserve payout)
0. Go back
```

`1` prompts:

```
Enter the recipient's bitcoin address.

0. Go back
```

The recipient shows the confirm:

```
Confirm this external sale on lot 1.
Sats: 50,000
Fiat: Rs. 4,000
Price: Rs. 80,00,000 per bitcoin
No note
Send now
Recipient: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq

1. Confirm
0. Go back
```

`1` records send now, 50,000 sats, 4,000 fiat, no note, and that recipient, and replies:

```
External sale recorded.
Lot 1: open
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 1,016,666 sats left, Rs. 76,000 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
7. Pay now
0. Go back
```

Standing alone, 100,000 sats, 8,000 fiat, Skip, and `2` on the send menu show that confirm with `Sats: 100,000` and `Fiat: Rs. 8,000`, and with `Send later` in place of the two send-now lines. `1` records send later, 100,000 sats, 8,000 fiat, and no note. Standing alone, 100,000 sats for 7,000 fiat shows `Price: Rs. 70,00,000 per bitcoin`, below the base price, and Confirm records it. Standing alone, 7 sats for 2 fiat shows `Price: Rs. 2,85,71,429 per bitcoin`, because a price that is not a whole fiat amount shows as the nearest whole fiat, with a half rounded up.

Standing alone, `1` on the note menu prompts `Enter the note.`, with `0. Go back` below it. `0` returns to the note menu. `1`, then `cash at the meetup`, shows the send menu, and the confirm then shows `Note: cash at the meetup` in place of `No note`. Confirm records that note.

The sats and the fiat are each a whole number above 0, in digits with or without commas. The sats prompt and the fiat prompt each repeat on `-1`, `+5`, `abc`, `1.5`, and `00`, with `That was not accepted.` on the line above. The note prompt repeats on a message of three spaces, with that line above it. The recipient prompt repeats on `hello` and on a message of three spaces, with that line above it, so send now with no recipient does not record.

Standing alone, after 545 sats, 40 fiat, and Skip, `1` on the send menu repeats that menu with `Send now takes 546 sats or more.` on the line above. `2` there shows the confirm with `Sats: 545` and `Send later`. Standing alone, after 546 sats, 40 fiat, and Skip, `1` prompts for the recipient.

The fiat prompt repeats when the lot does not take that fiat for those sats, with two lines above it: `The fiat or the sats do not fit.`, then the lot's `Current:` line. After 50,000 sats, `80001` repeats it with `Current: 1,066,666 sats left, Rs. 80,000 to recover`. After 1,066,667 sats, `4000` repeats it the same way. Given the open P1 sale of [sale](sale.md), which reserves 46,480, `50000` after 50,000 sats repeats it with `Current: 506,666 sats left, Rs. 33,520 to recover`. No external sale records. Recovered fiat stays 0. Reserved fiat stays 46,480. Standing alone, P2 is at the send-now confirm for 50,000 sats and 40,000 fiat when that P1 sale opens. `1` records nothing, and shows those two lines, with `Current: 506,666 sats left, Rs. 33,520 to recover`, above the fiat prompt. Recovered fiat stays 0. Reserved fiat stays 46,480. Standing alone, on a lot of 184,467,440,738 net sats recorded at Rs. 10,00,00,000 per bitcoin, `184467440738` after 1 sat repeats it with `Current: 184,467,440,738 sats left, Rs. 1,84,46,74,40,738 to recover`, because that price is above the most fiat BB holds ([external sale](external-sale.md)). No external sale records.

`9` repeats the note menu, the send menu, and the confirm. `0` goes back one screen: from the send-now confirm to the recipient prompt, then to the send menu, the note menu, the fiat prompt, the sats prompt, and the lot's screen. Standing alone, `0` on the send-later confirm returns to the send menu.

Given the worked lot and the second lot of [Inventory and Record a lot](#message-inventory-and-record-a-lot), External sale from lot 2's screen works on lot 2. `10000` then `30000` repeats the fiat prompt with `Current: 266,666 sats left, Rs. 20,000 to recover`, though lot 1 would take that fiat. `800`, Skip, and `2` on the send menu show the confirm with `Confirm this external sale on lot 2.`, `Sats: 10,000`, `Fiat: Rs. 800`, `Price: Rs. 80,00,000 per bitcoin`, and `Send later`. BB stops and starts again. `1` then records that external sale on lot 2, and replies `External sale recorded.` above lot 2's screen, with `Current: 256,666 sats left, Rs. 19,200 to recover`. Lot 1 has no external sale.

### Message: Lot sales

P2 sends a digit on Lot sales.

This runs with Code item `lot-sales` ([roadmap](../roadmap.md)). The lot is the worked lot of [inventory](inventory.md). The P1 sale is the open P1 sale of [sale](sale.md), fiat 46,480 and sale allocation 560,000 sats, by the worked self-custody P1, whose nickname is `Wren`.

Given P2 on that lot's screen, with no sale and no external sale on that lot, `2` replies `There is no sale on this lot.`, then that lot's screen.

Given that P1 sale, then a send-now external sale of 50,000 sats for 4,000 fiat, `2` on that lot's screen shows:

```
Sales on lot 1:
Wren — Rs. 46,480, 560,000 sats, open
External sale — Rs. 4,000, 50,000 sats, send now

0. Go back
```

`1`, `9`, and `hello` each repeat that screen. `0` shows that lot's screen. Standing alone, `Menu` on it shows the P2 main menu.

Standing alone, that external sale is recorded before that P1 sale opens, and its row is above Wren's. Standing alone, after Wren's I've paid, Wren's row ends in `I've paid` in place of `open`. Standing alone, a send-later external sale of 100,000 sats for 8,000 fiat, in place of the send-now one, has the row `External sale — Rs. 8,000, 100,000 sats, send later`.

The next case runs with Code item `confirm-fiat`. Standing alone, after P2 confirms the fiat of that P1 sale, Wren's row ends in `completed` in place of `open`.

The next case runs with Code item `cancel-sale`. Standing alone, after P2 cancels that P1 sale, Lot sales shows the external sale's row and not Wren's.

The next case runs with Code item `expire-sale`. Standing alone, after that P1 sale expires, Lot sales shows the external sale's row and not Wren's.

### Message: Acquisition fee

P2 sends a digit or a value on a lot's screen, at the acquisition-fee prompt, or on its confirm.

This runs with Code item `acquisition-fee` ([roadmap](../roadmap.md)). The lot is the worked lot of [inventory](inventory.md).

Given the open P1 sale and the open P1C sale of [sale](sale.md), the lot is closing, and its screen is:

```
Lot 1: closing
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 186,666 sats left, Rs. 0 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
6. Acquisition fee
0. Go back
```

`6` prompts:

```
Enter the acquisition fee in sats.

0. Go back
```

`30000` shows the confirm, and no fee is recorded:

```
Confirm this acquisition fee on lot 1.
Sats: 30,000

1. Confirm
0. Go back
```

`1` sends the enter-the-acquisition-fee command. The acquisition fee is 30,000 sats. The reply is `Acquisition fee of 30,000 sats recorded.`, then that lot's screen without its `6` row. `6` then repeats that screen. Standing alone, `30,000` at the prompt shows the same confirm. Standing alone, `0` on the confirm shows the prompt, `0` there shows that lot's screen, with its `6` row, and no fee is recorded.

Standing alone, P2 sends `6` twice on that lot's screen, and BB reads the second one at the prompt. It shows the confirm with `Sats: 6`. `30000` and `9` each repeat that confirm, and no fee is recorded.

The prompt repeats on `-1`, `+5`, `abc`, `1.5`, and `00`, with `That was not accepted.` on the line above it, and no fee is recorded.

Standing alone, P2 is on the confirm for 140,000 sats when 30,000 sats is entered on that lot. `1` records nothing, and replies `That was not accepted.`, then that lot's screen without its `6` row. The acquisition fee stays 30,000 sats.

Given the offered lot and an external sale of 1,000,000 sats for 80,000 fiat ([external sale](external-sale.md)), the lot's screen starts `Lot 1: settlement pending` and has the `6` row. `6`, `30000`, then `1` records 30,000 sats with that reply. Standing alone, the offered lot's screen before that sale has no `6` row, and `6` repeats it. Standing alone, P2 is on that screen when that sale is recorded. `6` shows that lot's screen as it is now, with its `6` row, and `6` then prompts.

### Message: Payouts and Pay now

P2 sends a digit on Payouts, on Payout batches, on one payout batch, or on a lot's screen.

This runs with Code item `payout-batch` ([roadmap](../roadmap.md)). The lot is the worked lot of [inventory](inventory.md), with the Electrum plugin off. What a batch holds and when it is due is in [payouts](payouts.md).

Given no payout batch, P2 main `2` shows Payouts:

```
1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back
```

`9` and `hello` each repeat it. `0` shows the P2 main menu. `1` replies `There is no payout batch.`, then Payouts. `3` and `4` each reply `To be implemented.`, then Payouts. `2` is in [Custody-reserve payouts](#message-custody-reserve-payouts).

Given the open P1 sale and the open P1C sale of [sale](sale.md), P1 nickname `Wren`, and P2's confirmation of Wren's fiat 46,480, the lot's screen is:

```
Lot 1: closing
Lot Opening: 1,066,666 sats, Rs. 80,000 purchased
Current: 186,666 sats left, Rs. 0 to recover
Base price: Rs. 80,00,000
Acquisition price: Rs. 75,00,000
Fiat account:
p2-lot@fixture

1. External sale
2. Lot sales
3. Edit the base price
4. Remove an external sale
5. Remove lot
6. Acquisition fee
7. Pay now
0. Go back
```

`7` returns one payout batch of Wren's 560,000 sats, and replies `Payout batch of 560,000 sats returned. It is in Payouts.`, then that lot's screen without its `7` row. The lot stays closing. `7` then repeats that screen and returns no batch. `menu` then shows `2. Payouts (1)`. Payouts `1` shows Payout batches:

```
Choose the payout batch to open.

1. Lot 1 — 560,000 sats
0. Go back
```

`2` and `hello` each repeat it. `0` shows Payouts. `1` shows that batch:

```
Lot 1 — payout batch of 560,000 sats
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh — 560,000 sats

1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back
```

`9` repeats it. `0` shows Payout batches. `2` and `3` each reply `To be implemented.`, then that batch. `1` is in the block below.

Standing alone, with no confirmation, that lot's screen has no `7` row, and `7` repeats it. Standing alone, P2 is on that screen without its `7` row when Wren's fiat is confirmed. `7` shows that lot's screen as it is now, with its `7` row, and returns no batch. `7` then returns it. Standing alone, P2 is on that screen with its `7` row when the clock returns that batch. `7` replies `There is nothing to pay on this lot.`, then that lot's screen without its `7` row, and returns no second batch.

Standing alone, Cid's custody purchase is the only one P2 confirmed. That lot's screen has no `7` row. Standing alone, a send-later external sale is the only one on the open lot. That lot's screen has no `7` row.

Standing alone, the worked lot is open, with a send-now external sale of 50,000 sats for 4,000 fiat to `bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq`. Its screen has the `7` row and no `6` row. `6` repeats it. `7` returns that batch. A second send-now external sale of 60,000 sats for 4,800 fiat to that recipient records, and `7` returns a second batch. P2 main shows `2. Payouts (2)`, and Payout batches is:

```
Choose the payout batch to open.

1. Lot 1 — 50,000 sats
2. Lot 1 — 60,000 sats
0. Go back
```

Standing alone, both of those external sales record before `7`. `7` returns one batch of 110,000 sats, and its screen is:

```
Lot 1 — payout batch of 110,000 sats
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 50,000 sats
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 60,000 sats

1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back
```

Standing alone, a restored lot has a returned batch of one send-now external sale of 50,000 sats to that recipient. That batch is:

```
Lot 1 — payout batch of 50,000 sats
This lot was restored. Check the inventory wallet before you pay.
bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq — 50,000 sats

1. Acknowledge
2. Mark one paid
3. Payment failed
0. Go back
```

Standing alone, P2 is on Payout batches with one row when the clock returns a batch of a second lot. `2` repeats the list, now with two rows, and `2` then opens the second lot's batch.

### Message: Acknowledge a payout batch

P2 sends a digit on one payout batch, or the on-chain fee.

This runs with Code item `acknowledge-payout` ([roadmap](../roadmap.md)). The lot is the closing lot of the block above, with the Electrum plugin off and Wren's batch of 560,000 sats returned. What the command records is in [payouts](payouts.md).

`1` on that batch prompts:

```
Enter the on-chain fee in sats.

0. Go back
```

`2000` shows the confirm, and no fee is recorded:

```
Acknowledge this payout batch of lot 1.
Payout batch: 560,000 sats
On-chain fee: 2,000 sats

2. Confirm
0. Go back
```

`2,000` shows that confirm too. `2` sends the acknowledge-a-payout command with 2,000 sats. The recorded fee is 2,000 sats, and the lot stays closing. The reply is `Payout batch of 560,000 sats acknowledged.`, then Payouts. `menu` then shows `2. Payouts (0)`.

Standing alone, `0` on the confirm shows the prompt, `0` there shows that batch, and it stays unacknowledged.

Standing alone, P2 sends `1` twice on that batch, and BB reads the second one at the prompt. It shows the confirm with `On-chain fee: 1 sats`. A third `1`, `2000`, and `9` each repeat that confirm. The batch stays unacknowledged.

The prompt repeats on `-1`, `+5`, `abc`, `1.5`, and `00`, with `That was not accepted.` on the line above it, and the batch stays unacknowledged.

Standing alone, the worked lot is open, with the two send-now external sales of the block above in two returned batches. Acknowledging the batch of 50,000 sats with 2,000 sats replies:

```
Payout batch of 50,000 sats acknowledged.
Choose the payout batch to open.

1. Lot 1 — 60,000 sats
0. Go back
```

The batch of 60,000 sats stays unacknowledged, and the lot stays open.

Standing alone, P2 is on the confirm for 2,000 sats when Wren's batch is acknowledged with 3,000 sats. `2` records nothing, and replies `That was not accepted.`, then Payouts. The recorded fee stays 3,000 sats. Standing alone, P2 is at the prompt then. `2000` shows Payouts, with `There is no payout batch.` above it.

### Message: Custody-reserve payouts

P2 sends a digit on Payouts, on Custody-reserve payouts, or on one custody-reserve payout, or sends the reserve address or the on-chain fee.

This runs with Code item `custody-reserve-payout` ([roadmap](../roadmap.md)). The lot is the worked lot settlement pending, with the Electrum plugin off, custodial sats 320,000, no acquisition fee, no reserve address, and Wren's payout batch of 560,000 sats returned. What the commands record is in [payouts](payouts.md).

P2 main shows `2. Payouts (2)`. Payouts `2` shows Custody-reserve payouts:

```
Choose the custody-reserve payout to open.

1. Lot 1 — 320,000 sats
0. Go back
```

`2` and `hello` each repeat it. `0` shows Payouts. `1` prompts:

```
Enter lot 1's reserve address, a new address outside the inventory wallet.

0. Go back
```

`0` shows Custody-reserve payouts. The prompt repeats on `1`, `hello`, and a Lightning invoice, with `That was not accepted.` on the line above it, and no address is recorded. `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` shows the confirm, and no address is recorded:

```
Confirm this reserve address for lot 1.
bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none

1. Confirm
0. Go back
```

`9` repeats it. `0` shows the prompt. `1` records the address, returns no payout, and replies `Reserve address recorded.`, then that payout:

```
Lot 1 — custody-reserve payout of 320,000 sats
No payout is returned yet. Acknowledge each payout batch of this lot first.
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Change the reserve address
0. Go back
```

`9` repeats it. `0` shows Custody-reserve payouts, and `1` there shows that payout again. `1` on that payout shows the prompt, and `0` there shows that payout. `bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3`, then `1`, records that address, and that payout then shows `Reserve address: bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3`.

Given `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4` recorded, acknowledging Wren's batch with `2000` replies:

```
Payout batch of 560,000 sats acknowledged.
Custody-reserve payout of 320,000 sats returned. It is in Payouts.

1. Payout batches
2. Custody-reserve payouts
3. Referral payout
4. Broadcast with Electrum
0. Go back
```

`menu` then shows `2. Payouts (1)`. The lot's screen has no `6` row. Custody-reserve payouts `1` shows:

```
Lot 1 — custody-reserve payout of 320,000 sats
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Reserve address: bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4

1. Acknowledge
0. Go back
```

`1` shows the prompt for the on-chain fee, as for a payout batch. `1000` shows the confirm, and no fee is recorded:

```
Acknowledge this custody-reserve payout of lot 1.
Custody-reserve payout: 320,000 sats
On-chain fee: 1,000 sats

2. Confirm
0. Go back
```

`1` repeats it. `0` shows the prompt, and `0` there shows that payout. `2` sends the acknowledge-a-payout command with 1,000 sats. The recorded fee is 1,000 sats. The reply is `Custody-reserve payout of 320,000 sats acknowledged.`, then Payouts. `menu` then shows `2. Payouts (0)`, and Payouts `2` replies `There is no custody-reserve payout.`, then Payouts.

Standing alone, Wren's batch is already acknowledged. The confirm then has one more line, and `1` returns the payout:

```
Confirm this reserve address for lot 1.
bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4
Custodial sats: 320,000
Send-later sats: 0
Acquisition fee: none
Confirm returns this payout. Its address and the acquisition fee cannot change after that.

1. Confirm
0. Go back
```

The reply is `Custody-reserve payout of 320,000 sats returned.`, then that payout with `1. Acknowledge`. Standing alone, with an acquisition fee of 30,000 sats entered, that payout is 350,000 sats, and its line is `Acquisition fee: 30,000 sats`.

Standing alone, the offered lot's external sale of 1,000,000 sats for 80,000 fiat is send later ([external sale](external-sale.md)). Its payout is 1,000,000 sats, with `Custodial sats: 0` and `Send-later sats: 1,000,000`. Standing alone, that external sale is send now, and no acquisition fee is entered. Payouts `2` replies `There is no custody-reserve payout.`, then Payouts. Standing alone, an open lot and a closing lot are not on Custody-reserve payouts either.

Standing alone, the lot is a restored lot. Its returned payout has `This lot was restored. Check the inventory wallet before you pay.` on the line above `Custodial sats`.

Standing alone, P2 is on that payout with `1. Change the reserve address` when Wren's batch is acknowledged. `1` shows that payout as it is now, with `1. Acknowledge`. Standing alone, P2 is on the confirm for `bc1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3qccfmv3` then. `1` records nothing, and replies `That was not accepted.`, then that payout as it is now. Standing alone, P2 is on the confirm for an on-chain fee of 1,000 sats when that payout is acknowledged with 3,000 sats. `2` records nothing, and replies `That was not accepted.`, then Payouts. The recorded fee stays 3,000 sats.

### Message: Record a lot — fiat accounts

P2 records a split lot or a slot lot, and a P1 buys from it.

The split-lot cases run with Code item `split-lot`. The slot-lot cases run with Code item `slot-lot` ([roadmap](../roadmap.md)). The lots are the worked lots in [fiat account](fiat-account.md).

From Code item `split-lot`, `8000000` at Record a lot's base-price prompt shows:

```
4/7 How is this lot paid?

1. One fiat account
2. Split across fiat accounts
3. Split, with a cap on each fiat account
4. Payment slots, an exact amount to each fiat account
0. Go back
```

`1` prompts `4/7 Enter the fiat account that receives payment, such as a UPI ID or NEFT bank details.`, and the record goes on as in the block above. From this item, each Record a lot case above and in after a restart reaches that prompt through `1` on this menu. `9` repeats this menu. `2` prompts for that fiat account. `p2-upi1@fixture` shows:

```
4/7 Add another fiat account?

1. Yes
2. No
0. Go back
```

`9` repeats it. `1` prompts for the next fiat account. `p2-upi2@fixture`, then `2`, shows the offered menu. `2`, `2`, and the confirm then show:

```
7/7 Confirm this lot.
Net sats: 1,066,666
Acquisition price: Rs. 75,00,000 per bitcoin
Purchase cost: Rs. 80,000
Base price: Rs. 80,00,000 per bitcoin
Fiat accounts:
p2-upi1@fixture
p2-upi2@fixture
Not offered
No comment

1. Confirm
0. Go back
```

The recorded lot's screen shows:

```
Fiat accounts:
p2-upi1@fixture
p2-upi2@fixture
```

Standing alone, `2` right after `p2-upi1@fixture` shows the offered menu. One fiat account with no cap shows as it does after `1`, so the confirm shows `Fiat account: p2-upi1@fixture`.

Standing alone, `3` prompts for the fiat account. `p2-upi1@fixture` prompts `4/7 Enter the most this fiat account takes, like 40,000. Rs. 80,000 left to place.` `40000` prompts for the next fiat account. `p2-upi2@fixture` prompts `4/7 Enter the most this fiat account takes, like 40,000. Rs. 40,000 left to place.` `39999` repeats that prompt, because it leaves 1, which is below the default minimum buy. `40001` repeats it. `40000` leaves nothing to place and shows the offered menu. The confirm shows:

```
Fiat accounts:
p2-upi1@fixture, up to Rs. 40,000
p2-upi2@fixture, up to Rs. 40,000
```

A cap prompt refuses a cap that is below the default minimum buy, that is above what is left to place, or that leaves less than the default minimum buy but not nothing. At the first cap prompt, `999`, `80001`, and `abc` each repeat it. `79500` repeats it, because it leaves 500. Standing alone, `79000` prompts for the next fiat account. Standing alone, `80000` shows the offered menu. On each path, an empty fiat account repeats its prompt. Each prompt here that repeats has `That was not accepted.` on the line above it.

`0` goes back one screen along the path P2 took. On the offered menu it returns to the fiat-account prompt after `1`, to `Add another fiat account?` after `2`, to the last cap prompt after `3`, and to the last payment-slot prompt after `4`. On `Add another fiat account?`, on a cap prompt, and on a payment-slot prompt it returns to that fiat account's prompt. On a later fiat account's prompt it returns to the screen before it, and on the first one's to the how-paid menu. On the how-paid menu it returns to the base-price prompt.

Given the P1's open sale of 40,000 on the recorded lot with caps, that lot's screen shows:

```
Fiat accounts:
p2-upi1@fixture: Rs. 0 left of Rs. 40,000
p2-upi2@fixture: Rs. 40,000 left of Rs. 40,000
```

The P1's pay screen shows fiat account `p2-upi1@fixture` and 40,000. With P2 on the main menu, the P1's I've paid sends P2 the alert, which names `p2-upi1@fixture`. That sale in Open sales shows `p2-upi1@fixture` above Confirm fiat. Given the P1C's sale of 33,520 opened after it, that P1C's pay screen and I've paid, and that sale in Open sales, show `p2-upi2@fixture`.

Standing alone, Open a lot → External sale on that lot, after the note and Send later, or after the note, Send now, and the recipient, shows:

```
Which fiat account?

1. p2-upi1@fixture
2. p2-upi2@fixture
0. Go back
```

In the rows of this menu and of `Which payment slot?`, a line break in a fiat account shows as a space, so that no line of bank details looks like a row. That includes the one that pasted text can hold as U+2028. Every other screen shows the fiat account as P2 typed it.

`3`, `abc`, and `2,` each repeat it. `0` returns to the send menu, or to the recipient prompt after Send now. `2`, with 81,000 sats and 6,480 fiat, shows the confirm, which ends:

```
Send later
Fiat account: p2-upi2@fixture

1. Confirm
0. Go back
```

`0` there returns to that menu. Confirm records that external sale on `p2-upi2@fixture`.

Standing alone, the first fiat account of a split lot with no caps is `1. A/C: 000000000001`, a line break, and `2. IFSC: FIXT0000001`. With 81,000 sats and 6,480 fiat, that menu shows:

```
Which fiat account?

1. 1. A/C: 000000000001 2. IFSC: FIXT0000001
2. p2-upi2@fixture
0. Go back
```

`1` shows the confirm, which ends:

```
Send later
Fiat account: 1. A/C: 000000000001
2. IFSC: FIXT0000001

1. Confirm
0. Go back
```

Standing alone, that fiat account has U+2028 in place of the line break, and that menu shows the same rows.

Standing alone, `1` on the menu of the lot with caps, given that sale of 40,000, replies this, then that menu, because the cap left on `p2-upi1@fixture` is below the fiat:

```
The fiat or the sats do not fit.
p2-upi1@fixture: Rs. 0 left of Rs. 40,000
```

The fiat prompt takes fiat that at least one fiat account takes. On that lot, 500,000 sats and 40,000 fiat shows the note menu. Standing alone, on the lot with caps and no sale, 500,013 sats and 40,001 fiat repeats that prompt, with the two lines above it that [External sale](#message-external-sale) shows. Standing alone, P2 is on that lot's confirm for 6,480 fiat on `p2-upi1@fixture` when the P1's sale of 40,000 opens. `1` records nothing and repeats the fiat prompt the same way. A lot with one fiat account, capped or not, shows no such menu and no fiat account on that confirm. The lot with no caps shows that menu.

Standing alone, `4` prompts for the fiat account. `p2-upi1@fixture` prompts `4/7 Enter the exact amount one sale pays to this fiat account, like 5,000. Rs. 80,000 left to place.` `50001` repeats it. `46480` prompts for the next fiat account. `p2-upi2@fixture`, then `33520`, shows the offered menu. The confirm shows:

```
Payment slots:
p2-upi1@fixture, Rs. 46,480
p2-upi2@fixture, Rs. 33,520
```

A payment-slot prompt refuses what a cap prompt refuses, and an amount above the maximum buy. At the first one, `999`, `80001`, and `abc` each repeat it. After a payment slot of 46,480, `33000` repeats the second one, because it leaves 520. On this path an empty fiat account repeats its prompt. Each prompt here that repeats has `That was not accepted.` on the line above it.

The recorded slot lot's screen shows each payment slot, and whether it is free:

```
Payment slots:
p2-upi1@fixture, Rs. 46,480: free
p2-upi2@fixture, Rs. 33,520: free
```

Given the P1's open sale of 46,480 on it, the first of those lines ends `: taken`.

Given that slot lot open and the worked self-custody P1, Buy shows its six rows, with no row for a payment slot, because a row that comes and goes would move the digits ([ADR-0038](../adr/0038-numbered-signal-menus.md)). `1` opens no sale and shows:

```
That amount is no free payment slot. The free ones are:
Rs. 46,480
Rs. 33,520

2. Change amount
0. Go back
```

`5` on Buy, then `46480`, shows fiat 46,480, 560,000 sats, price 8,300,000 per bitcoin, premium 3.75%, and Confirm. Given that sale open, that P1's pay screen shows `p2-upi1@fixture` and 46,480. The I've-paid alert and that sale in Open sales name `p2-upi1@fixture`.

Given that slot lot offered, the P1's offer shows:

```
Base price: Rs. 80,00,000 per bitcoin

1. Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin
2. Rs. 33,520 — 403,855 sats at Rs. 83,00,000 per bitcoin
0. Back
```

`3` repeats it, and `hello` gets no reply. `2` prompts for the address, and `0` there returns to this offer. The address opens a sale of 33,520 on `p2-upi2@fixture`, and the pay screen shows that fiat account. Given the P1C's open sale on the 46,480 payment slot, `1` on the P1's offer replies `That payment slot is taken.` above the offer, does not ask for an address, and leaves the offer. No sale opens. Standing alone, the P1C's sale on that payment slot opens while the P1 is at the address prompt after `1`. The address gets that same reply, and no sale opens.

Standing alone, Open a lot → External sale on that slot lot with no sale, after the note and Send later, or after the note, Send now, and the recipient, shows:

```
Which payment slot?

1. p2-upi1@fixture, Rs. 46,480: free
2. p2-upi2@fixture, Rs. 33,520: free
0. Go back
```

It repeats and goes back as `Which fiat account?` does. `2`, with 419,000 sats and 33,520 fiat, shows the confirm, which ends:

```
Send later
Payment slot: p2-upi2@fixture, Rs. 33,520

1. Confirm
0. Go back
```

Confirm records that external sale on `p2-upi2@fixture`.

Standing alone, the slot lot's first payment slot is 33,520 on the fiat account `1. A/C: 000000000001`, a line break, and `2. IFSC: FIXT0000001`, and its second is 46,480 on `p2-upi2@fixture`. With 419,000 sats and 33,520 fiat, that menu shows:

```
Which payment slot?

1. 1. A/C: 000000000001 2. IFSC: FIXT0000001, Rs. 33,520: free
2. p2-upi2@fixture, Rs. 46,480: free
0. Go back
```

`1` shows the confirm, which ends:

```
Send later
Payment slot: 1. A/C: 000000000001
2. IFSC: FIXT0000001, Rs. 33,520

1. Confirm
0. Go back
```

Standing alone, `1` on the worked slot lot's menu replies this, then that menu, because the fiat is not that payment slot's:

```
The fiat or the sats do not fit.
p2-upi1@fixture, Rs. 46,480: free
```

A taken payment slot keeps its row, so that each digit stays the one P2 was shown, and it replies the same way with its line ending `: taken`. The fiat prompt takes fiat that at least one payment slot takes. On that lot, 412,500 sats and 33,000 fiat repeats that prompt, with these lines above it:

```
The fiat or the sats do not fit.
Current: 1,066,666 sats left, Rs. 80,000 to recover
Payment slots:
p2-upi1@fixture, Rs. 46,480: free
p2-upi2@fixture, Rs. 33,520: free
```

Standing alone, P2 is on that confirm for 33,520 fiat on `p2-upi2@fixture` when the P1C's sale of 33,520 opens. `1` records nothing and repeats the fiat prompt the same way, with the second payment slot `: taken`. A slot lot with one payment slot shows no such menu and no payment slot on that confirm.

### Message: Friends and Add

P2 sends a digit or a value on Friends or on a screen of Add.

This runs with Code item `add-p1` ([roadmap](../roadmap.md)). Ada is the P1 the add-a-P1 seam in [p1](p1.md) gives `+910000000001`.

Given P2 on the P2 main menu and no P1, `4` shows Friends:

```
Total friends: 0

1. Add
2. Open a friend
3. Announce
0. Go back
```

`9` and `hello` each repeat it. `0` and `menu` each show the P2 main menu.

Friends `1` prompts `1/8 Enter the Signal number, with the country code, like +91 00000 00000.` `+910000000001` prompts `2/8 Enter the display name. They see this name.` `Ada` prompts `3/8 Enter the nickname. Only you see this name.` `North` prompts `4/8 Enter the base premium as a number from 1 to 5, like 3.` `3` shows the introduction menu:

```
5/8 Did anyone refer North?

1. Yes
2. No
0. Go back
```

`2` prompts `6/8 Enter the default trade amount, like 10,000.` Each of those five prompts has `0. Go back` below it. `10000` shows the custody mode menu:

```
7/8 Choose the custody mode.

1. Custody (You hold sats on their behalf)
2. Self-custody (You send to their wallet)
0. Go back
```

`1` shows the confirm:

```
8/8 Confirm this friend.
Signal number: +910000000001
Display name: Ada
Nickname: North
Base premium: 3%
No introduction
Default trade amount: Rs. 10,000
Custody mode: custody

1. Confirm
0. Go back
```

`1` adds Ada, queues the welcome from adding Ada to `+910000000001`, and replies `North added.`, then Friends with `Total friends: 1`. Standing alone, `2` on the custody mode menu shows that confirm with `Custody mode: self-custody`, and `1` there adds Ada in self-custody. Standing alone, `2.5` at the base premium prompt shows that confirm with `Base premium: 2.5%`, and `3` there shows it with `Base premium: 3%`. Standing alone, `10,000` at the default trade amount prompt shows that confirm.

With Code item `add-p1c`, given Ada added, Friends `1`, `+910000000003`, `Cid`, `West`, and `3` show the introduction menu, with `5/8 Did anyone refer West?` above its rows. `1` shows the friend list:

```
5/8 Who referred West?

1. North
0. Go back
```

`1` prompts `5/8 Enter the referral share, from 0% to 100%, like 50%.`, with `0. Go back` below it. `50%` prompts for the default trade amount. `10000` shows the custody mode menu, and `1` shows the confirm:

```
8/8 Confirm this friend.
Signal number: +910000000003
Display name: Cid
Nickname: West
Base premium: 3%
Introduced by: North
Referral share: 50%
Default trade amount: Rs. 10,000
Custody mode: custody

1. Confirm
0. Go back
```

`1` adds Cid as a P1C introduced by `+910000000001`, with referral share `50%`, queues the welcome from adding Cid to `+910000000003`, and replies `West added.`, then Friends with `Total friends: 2`. Standing alone, `0%` at the referral share prompt shows that confirm with `Referral share: 0%`, and `1` there records `0%`. On the friend list, `2`, `abc`, and `1,` each repeat it. Standing alone, with Bea (`+910000000002`) added after Ada with the nickname `east`, the friend list shows `1. east` and `2. North`. `2` names Ada, and the confirm shows `Introduced by: North`. Given P2 adding Ada with no P1 recorded, `1` on the introduction menu repeats it with `There is no friend to choose.` on the line above. The referral share prompt repeats on `101%` and `abc`, with `That was not accepted.` on the line above.

At the Signal number prompt, each `+91` number the reply-on-an-open-screen seam refuses repeats it with `A +91 number has 10 digits after +91.` on the line above. `+91 00000 0000` does the same. `910000000001` and `+0123` each repeat it with `That was not accepted.` on the line above. Standing alone, `+91 00000 00001` prompts for the display name, and Ada's confirm then shows `Signal number: +910000000001`. The same number with no-break spaces does the same. Standing alone, `+1 (202) 555-0123` prompts for the display name, and that confirm shows `Signal number: +12025550123`. After Ada is added, `+910000000001` and `+91 00000 00001` each repeat it with `That Signal number is already a friend.` on the line above. The display name prompt and the nickname prompt each repeat on a message of three spaces, with `That was not accepted.` on the line above. With Code item `add-p1c`, after Ada is added, `North` and `north` each repeat the nickname prompt with `That nickname is already taken.` on the line above. `Menu` at the display name prompt shows the P2 main menu. The base premium prompt repeats on `0.5`, `6`, `3%`, and `abc`, with `That was not accepted.` on the line above. At the default trade amount prompt, the amount below the default minimum buy in the reply-on-an-open-screen seam repeats it with `That is below the default minimum buy of Rs. 1,000.` on the line above, the amount above 50,000 there repeats it with `That is above the maximum buy of Rs. 50,000.` on the line above, and `abc` repeats it with `That was not accepted.` on the line above. `9` repeats the custody mode menu and the confirm.

`0` on each screen of Add returns to the screen before it, with the values entered before that screen. `0` on the Signal number prompt shows Friends. `0` on the confirm shows the custody mode menu.

### Message: Open a friend

P2 sends a digit on Open a friend's list or on a friend's screen.

This runs with Code item `list-p1s` ([roadmap](../roadmap.md)). Ada, Bea, and Cid are the three P1s the add-a-P1 seam in [p1](p1.md) gives `+910000000001`, `+910000000002`, and `+910000000003`.

Given no P1, Friends `2` replies `There is no friend to open.`, then Friends.

Given Ada, Bea, and Cid, Friends `2` shows Open a friend's list:

```
Choose the friend to open.

1. North, base premium 3%
2. East, base premium 5%
3. West, base premium 3%, referral share 50%
0. Go back
```

`4`, `abc`, and `1,` each repeat it. `0` shows Friends. `1` shows Ada's screen:

```
Nickname: North
Display name: Ada
Signal number: +910000000001
Base premium: 3%
Default trade amount: Rs. 10,000
Custody mode: custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back
```

`5`, `9`, and `hello` each repeat it. `1` and `4` are in the Default trade amount and Base premium seam below. `2` is in the Deactivate seam below. `3` replies `To be implemented.`, then that screen. `0` shows Open a friend's list. `Menu` shows the P2 main menu.

Standing alone, `2` on that list shows Bea's screen, which is Ada's screen with `East`, `Bea`, `+910000000002`, `5%`, `Rs. 5,000`, and `self-custody` in place of `North`, `Ada`, `+910000000001`, `3%`, `Rs. 10,000`, and `custody`. Standing alone, `3` on that list shows Cid's screen:

```
Nickname: West
Display name: Cid
Signal number: +910000000003
Base premium: 3%
Default trade amount: Rs. 10,000
Custody mode: custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
5. Referral share
0. Go back
```

`5` there replies `To be implemented.`, then that screen. Standing alone, given only Ada, Friends `2` shows the list with the one row `1. North, base premium 3%`, and `2` repeats it.

### Message: Deactivate

P2 sends `2` on a friend's screen, then a digit on the confirm.

This runs with Code item `deactivate-p1` ([roadmap](../roadmap.md)). Ada, Bea, and Cid are the three P1s of the Open a friend seam above.

Given Ada, Bea, and Cid, `2` on Bea's screen shows the confirm:

```
Deactivate East?

1. Confirm
0. Go back
```

`2` and `abc` each repeat it. `0` shows Bea's screen. `1` deactivates `+910000000002` and replies:

```
East deactivated.
Nickname: East
Display name: Bea
Signal number: +910000000002
Base premium: 5%
Default trade amount: Rs. 5,000
Custody mode: self-custody
Status: deactivated

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back
```

`2` there replies `East is already deactivated.`, then that screen, and records nothing. `0` there shows Open a friend's list with `2. East, base premium 5%, deactivated` in place of `2. East, base premium 5%`. `0` on that list shows Friends with `Total friends: 2` in place of `Total friends: 3`. Standing alone, `2` then `1` on Cid's screen deactivates `+910000000003` and replies `West deactivated.`, then Cid's screen with `Status: deactivated` on the line after `Custody mode: custody`. `0` there shows Open a friend's list with `3. West, base premium 3%, referral share 50%, deactivated` in place of `3. West, base premium 3%, referral share 50%`.

This case runs with Code item `reserve-fiat`. Given Ada's open sale of fiat 46,480, `2` then `1` on Ada's screen replies `North has an open sale and stays active.`, then Ada's screen, and records nothing. The sale stays open. Reserved fiat stays 46,480.

### Message: Default trade amount and Base premium

P2 sends `1` or `4` on a friend's screen, then a value on its prompt.

This runs with Code item `default-trade-amount`, except the cases with a default minimum buy of `2500`, which run with Code item `default-minimum-buy` ([roadmap](../roadmap.md)). Ada, Bea, and Cid are the three P1s of the Open a friend seam above.

Given Ada, Bea, and Cid, `1` on Ada's screen prompts:

```
Enter the default trade amount, like 10,000.

0. Go back
```

`0` shows Ada's screen. `25000` records Ada's default trade amount `25000` and replies:

```
Default trade amount set.
Nickname: North
Display name: Ada
Signal number: +910000000001
Base premium: 3%
Default trade amount: Rs. 25,000
Custody mode: custody

1. Default trade amount
2. Deactivate
3. SIP
4. Base premium
0. Go back
```

Standing alone, `25,000` does the same. Before the default minimum buy is set, it is `1000`. Standing alone, `999` repeats the prompt with `That is below the default minimum buy of Rs. 1,000.` on the line above, and Ada's default trade amount stays `10000`. Standing alone, `1000` records `1000`. Standing alone, `50001` repeats the prompt with `That is above the maximum buy of Rs. 50,000.` on the line above, and the amount stays `10000`. `abc` repeats it with `That was not accepted.` on the line above. When the default minimum buy is `2500`, standing alone, `2499` repeats the prompt with `That is below the default minimum buy of Rs. 2,500.` on the line above and leaves `10000`, and `2500` records `2500`.

`4` on Ada's screen prompts:

```
Enter the base premium as a number from 1 to 5, like 3.

0. Go back
```

`0` shows Ada's screen. `4` records Ada's base premium `4%` and replies `Base premium set.`, then Ada's screen with `Base premium: 4%`. `0` there shows Open a friend's list with `1. North, base premium 4%`. Standing alone, `2.5` records `2.5%`. `0.5`, `6`, `4%`, and `abc` each repeat the prompt with `That was not accepted.` on the line above, and the base premium stays `3%`.

Standing alone, given the base premium range 4% through 10%, `4` on Ada's screen prompts `Enter the base premium as a number from 4 to 10, like 4.` `3` and `10.5` each repeat it with `That was not accepted.` on the line above, and `10` records `10%`. Standing alone, given the range 1.5% through 5%, it prompts `Enter the base premium as a number from 1.5 to 5, like 3.`

Standing alone, given the base premium range 4% through 10% and no P1, Add's nickname `North` prompts `4/8 Enter the base premium as a number from 4 to 10, like 4.` `3` repeats it with `That was not accepted.` on the line above. `10` shows the introduction menu. BB restarts there, and `2`, `10000`, and `1` show Ada's confirm with `Base premium: 10%`.

Given Bea deactivated, `1` on Bea's screen replies `East is deactivated.`, then that screen, and records nothing. `4` there does the same.

### Message: Announce

P2 sends a digit, a message, or a file on a screen of Announce.

This runs with Code item `announce` ([roadmap](../roadmap.md)). Ada, Bea, and Cid are the three P1s of the Open a friend seam above, and Bea is deactivated.

Given P2 on Friends, `3` prompts `1/3 Enter the announcement.`, with `0. Go back` below it. `Desk note` shows the file menu:

```
2/3 Add a file? You can skip it.

1. Enter
2. Skip
0. Go back
```

`2` shows the confirm:

```
3/3 Confirm this announcement.
Announcement: Desk note
No file
Recipients: 2

1. Confirm
0. Go back
```

`1` queues `Desk note` to `+910000000001` at once and to `+910000000003` 15 seconds later, and replies `Sending to 2 friends. The result comes when the last one is done.`, then Friends. The result is in [p1](p1.md#announce). Standing alone, with Cid deactivated as well, the confirm shows `Recipients: 1`, and `1` replies `Sending to 1 friend. The result comes when the last one is done.`, then Friends. Standing alone, `1` on the file menu prompts `2/3 Send the file.`, with `0. Go back` below it. File `note.png` of type `image/png`, with no text, shows that confirm with `File: note.png` in place of `No file`. `1` there queues `Desk note` with file `note.png` to each of them. Standing alone, files `notes.pdf` of type `application/pdf` and `note.png`, in one message with no text, show that confirm with `File: notes.pdf`. Standing alone, with Ada and Cid deactivated as well, the confirm shows `Recipients: 0`, and `1` queues nothing and replies `There is no friend to announce to.`, then Friends.

The announcement prompt repeats on a message of three spaces, and on file `note.png` with no text, each with `That was not accepted.` on the line above. The file prompt repeats on `hello`, with `That was not accepted.` on the line above. `9` repeats the file menu and the confirm. `0` on the announcement prompt shows Friends. `0` on the file menu shows the announcement prompt. `0` on the file prompt shows the file menu. `0` on the confirm shows the file menu, and `2` there shows the confirm with `No file`.

### Message: Desk and Backups

P2 sends a digit or a value on Desk, on Backups, or on a Backups prompt.

This runs with Code item `backup` ([roadmap](../roadmap.md)).

Given P2 on the P2 main menu, `6` shows Desk:

```
1. Status
2. Default minimum buy
3. Wallet
4. Phone
5. Backups
6. Base premium range
0. Go back
```

`9` and `hello` each repeat it. `0` and `menu` each show the P2 main menu. `2` is in the Default minimum buy seam below, and `6` is in the Base premium range seam.

Given no backup key and no backup holder, Desk `5` shows Backups:

```
Backup key: not set
Backup holder: not set

1. Backup key
2. Backup holder
3. Back up now
4. How to make a backup key
0. Go back
```

`0` shows Desk. Backups `4` shows:

```
Make the backup key on a computer, not this phone. Install age 1.3 or later from age-encryption.org, then run:
age-keygen -pq=false -o backup-key.txt
It prints the public key, which starts with age1. Enter that at Backups 1. Keep backup-key.txt off this phone. It holds the secret key that opens each backup.

0. Go back
```

`0` there shows Backups, and `9` repeats it. Backups `1` prompts `Enter the backup key, the age public key that starts with age1.`, with `0. Go back` below it. `0` there shows Backups. `age1notakey` repeats the prompt with `That was not accepted.` on the line above it, and BB records no key. The three lines of a key file that `age-keygen` writes, which start with `# created:`, then `# public key:` and a public key, then a line that starts with `AGE-SECRET-KEY-1`, repeat the prompt with `That is a secret key. Delete that message, and make a new key pair.` on the line above it. BB records no key. The public key of a key pair the case holds replies `Backup key set. Keep its secret key off this phone, and check it by opening a backup with age on another device.`, then Backups, and records that key.

Given P2 `+910000000000`, Backups `2` prompts `Enter the backup holder's Signal number, with the country code.`, with `0. Go back` below it. `+910000000000` repeats the prompt with `The backup holder must be another number.` on the line above it, and records no backup holder. `+91 00000 00000` does the same. `+910000000005` replies `Backup holder set. Turn off disappearing messages in that chat.`, then Backups, and records that backup holder. Standing alone, `+91 (00000) 00-005` does the same. Backups then shows `Backup key: ` and that key on its first line, and `Backup holder: +910000000005` on its second. `3` replies `Backing up now.`, then Backups. Given no backup key and no backup holder, Backups `3` replies `No backup sent. Set the backup key and the backup holder in Desk → Backups.`, then Backups.

Given backup holder `+910000000005` and no backup key, `age1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq5cu47z`, an age public key that BB cannot encrypt to, repeats the backup key prompt with `That was not accepted.` on the line above it. BB records no key, and no backup falls due.

### Message: Phone and Electrum on or off

P2 sends a digit on Phone or on Electrum on or off.

This runs with Code item `electrum-rpc` ([roadmap](../roadmap.md)). What BB then asks the daemon is the reach-the-daemon seam in [electrum plugin](electrum-plugin.md).

Desk `4` shows Phone:

```
1. Analytics export
2. Update signal-cli
3. Info
4. Electrum on or off
0. Go back
```

`1`, `2`, and `3` each reply `To be implemented.`, then Phone. `9` repeats it. `0` shows Desk. Given P2 has not turned Electrum on, `4` shows:

```
Electrum: off

1. Turn on
2. Turn off
0. Go back
```

`9` repeats it, and `0` shows Phone. `2` replies `Electrum is off.`, then that same screen. Given a fake Electrum daemon that answers `version`, `1` replies `Electrum is on.`, then that screen with `Electrum: on` as its first line. Given no daemon there, `1` replies `Electrum is on, but it did not answer. Start it, then load and unlock the wallet.`, then that same screen. A restart keeps `Electrum: on`.

Given Electrum on and an open lot with one completed self-custody purchase of 50,000 sats to `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` not yet in a payout batch, `2` replies `Electrum is off.`, then that screen with `Electrum: off`. The daemon is not asked for a confirmation. Pay now on that lot then returns a manual payout batch, and the daemon is not asked to sign. Standing alone, BB stops and starts again after that `2`. Electrum on or off shows `Electrum: off`, and Pay now returns a manual payout batch.

Standing alone, BB has told the daemon to send that batch of 50,000 sats, and the daemon reports 0 confirmations for it. `2` replies as follows, then that screen with `Electrum: off`:

```
Electrum is off. These payouts are not confirmed:
Lot 1 — payout batch of 50,000 sats
Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.
```

A clock one hour later asks the daemon for nothing. Then `1` turns Electrum on, and a clock one hour after that asks the daemon to add and broadcast that payout again. Standing alone, a second `2` replies `Electrum is off.`, then that same screen, and the daemon is asked nothing. Standing alone, P2 then acknowledges that batch at Payouts. BB does not ask for an on-chain fee, and the recorded fee stays the one the daemon reported. Each of these, standing alone, gives the same reply to `2`: the daemon answers with the error `Transaction not in wallet.`, or P2 has acknowledged that batch. Standing alone, the daemon reports 1 confirmation, and the reply is `Electrum is off.`

Standing alone, BB has also told the daemon to send lot 2's payout batch of 20,000 sats, and then lot 3's custody-reserve payout of 320,000 sats. The daemon reports 0 confirmations for each, and `2` names all three in that order:

```
Electrum is off. These payouts are not confirmed:
Lot 1 — payout batch of 50,000 sats
Lot 2 — payout batch of 20,000 sats
Lot 3 — custody-reserve payout of 320,000 sats
Until each one confirms, or you have replaced it in Electrum, spend nothing from the inventory wallet by hand. BB broadcasts them again only while Electrum is on.
```

When the daemon reports 1 confirmation for lot 2's, the reply leaves that line out. Standing alone, BB told the daemon to send lot 2's payout batch before lot 1's, and `2` names lot 2's first. Standing alone, the daemon reports 0 confirmations for lot 1's and gives no answer for lot 2's. It is not asked about lot 3's, and `2` replies as follows, then that screen with `Electrum: off`:

```
Electrum is off. It did not answer, so BB cannot tell which payouts are confirmed.
Before you spend from the inventory wallet by hand, check in Electrum that each payout BB sent is confirmed. One that Electrum does not show is not confirmed. BB broadcasts a payout again only while Electrum is on.
```

The reply is the same when nothing listens on the daemon's socket, and when the daemon answers with the error `wallet not loaded`.

Standing alone, a lot owes a custody-reserve payout of 320,000 sats, and P2 gives the reserve address `bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`. The daemon signs nothing. P2 turns Electrum off and gives the reserve address `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, and BB returns that payout as a manual payout. One hour later, BB still replies to P2's `menu`.

### Message: Default minimum buy

P2 sends `2` on Desk, then a value on its prompt.

This runs with Code item `default-minimum-buy` ([roadmap](../roadmap.md)). What a confirm does to each default trade amount is the set-the-default-minimum-buy seam in [minimum buy](minimum-buy.md).

Given no inventory lot, Desk `2` prompts:

```
Enter the default minimum buy, like 2,500.

0. Go back
```

`0` shows Desk. `2500` replaces the default minimum buy with `2500`, and replies `Default minimum buy set.`, then Desk. Standing alone, `2,500` does the same. `999` repeats the prompt with `That is below the lowest default minimum buy of Rs. 1,000.` on the line above. `50001` repeats it with `That is above the maximum buy of Rs. 50,000.` on the line above. `abc` repeats it with `That was not accepted.` on the line above. Each of those three leaves `1000`.

A confirm that a sale, an offer, or a lot blocks repeats the prompt with one line above it for each that is present, in this order: `There is an open sale.`, `An offer has not been accepted and has not expired.`, `A lot is offered.`, and `A lot is open.` Given the offered lot and the worked P1's offer ([offer](offer.md)), `2500` leaves `1000` and replies:

```
An offer has not been accepted and has not expired.
A lot is offered.
Enter the default minimum buy, like 2,500.

0. Go back
```

### Message: Base premium range

P2 sends `6` on Desk, then a value on its prompt.

This runs with Code item `default-trade-amount` ([roadmap](../roadmap.md)). What a confirm does to each base premium is the set-the-base-premium-range seam in [P1](p1.md).

Desk `6` prompts:

```
Base premium range: 1% to 5%
Enter the lowest and the highest base premium, like 1 to 5.

0. Go back
```

`0` shows Desk. `2 to 8` sets the base premium range to 2% through 8%, and replies `Base premium range set.`, then Desk. `6` there shows that prompt with `Base premium range: 2% to 8%`. Standing alone, `2-8`, `2 - 8`, `2to8`, and `2  TO  8` each do the same. Standing alone, `1.5 to 5` sets 1.5% through 5%. BB restarts on that prompt, and `2 to 8` does the same.

`0.5 to 5` replies:

```
Base premiums go from 1% to 20%.
Base premium range: 1% to 5%
Enter the lowest and the highest base premium, like 1 to 5.

0. Go back
```

`1 to 21` and `21 to 1` each do the same. `5 to 1`, `1% to 5%`, `5`, `1 to`, `1 to 3 to 5`, and `abc` each repeat the prompt with `That was not accepted.` in place of that first line. Each of those leaves 1% through 5%.

### Command: I've paid

A P1 marks I've paid on that P1's open sale.

This runs with Code item `mark-paid`. The clock 24 hours after that sale opened runs with Code item `expire-sale` ([roadmap](../roadmap.md)).

Given the worked self-custody P1's open sale of fiat 46,480, I've paid tells P2 `+910000000000`, in one message, to check that sale's fiat account. A second I've paid records nothing and tells P2 nothing. The sale stays open. Reserved fiat stays 46,480. A clock 24 hours after that sale opened leaves it open. Reserved fiat stays 46,480.

### Message: Cancel

A P1 sends `2` on the pay screen, or P2 sends `2` on a sale in Open sales, then a digit on the confirm.

This runs with Code item `cancel-sale` ([roadmap](../roadmap.md)). The sale is the worked self-custody P1's open sale of fiat 46,480 on the worked lot. That P1's nickname is `Wren`.

Wren's `2` on the pay screen cancels that sale and replies:

```
You cancelled your sale of Rs. 46,480.
trade or buy opens the menu
```

Reserved fiat is 0. P2 gets no message. Wren then has no screen, so `1` gets no reply, and `buy` shows the P1 menu. Standing alone, the I've-paid command marks that sale while Wren is on the pay screen. `2` there cancels nothing, and shows the screen I've paid replied. Reserved fiat stays 46,480.

P2's `2` on that sale shows the confirm:

```
Cancel Wren's sale of Rs. 46,480?

1. Confirm
0. Go back
```

The sale stays open, reserved fiat stays 46,480, and Wren gets no message. `2`, `9`, and `abc` each repeat it. `0` shows that sale. `1` cancels it and replies `Wren's sale of Rs. 46,480 cancelled.`, then the P2 main menu, whose first row is `1. Open sales (0)`. Reserved fiat is 0. BB sends Wren:

```
I cancelled your sale of Rs. 46,480. Do not pay it. If you already paid, message me.
trade or buy opens the menu
```

Wren then has no screen, so `1` gets no reply and P2 is not told of an I've paid, and `buy` shows the P1 menu. Standing alone, Wren has marked I've paid, and P2's `1` on that confirm does the same and sends Wren that same message. Standing alone, the worked P1C, nickname `Cid`, has an open sale of fiat 33,520 too. `1` on that confirm replies that line, then Open sales with `1. Cid — Rs. 33,520` as its one row, and sends Cid nothing. Standing alone, with both sales open, P2 sends `2` twice on Open sales. The first shows Cid's sale, and the second shows `Cancel Cid's sale of Rs. 33,520?` with those two rows. Reserved fiat stays 80,000.

Standing alone, Wren cancels that sale while P2 is on it, or on that confirm. Each of `1`, `2`, `0`, and `9` there records nothing and replies `There is no open sale.`, then the P2 main menu. Standing alone, Cid's sale is open too, and `2` on Wren's sale and `1` on that confirm each cancel nothing and show Open sales with Cid's sale as its one row. Reserved fiat stays 33,520.

### Message: Confirm fiat

P2 sends `1` on a sale in Open sales, then a digit on the confirm.

This runs with Code item `confirm-fiat` ([roadmap](../roadmap.md)). The sales are the ones in [Cancel](#message-cancel), and each `1` and each confirm below is on Wren's sale unless it names Cid's. What a confirmation does to the lot is in [lot](lot.md) and [offer](offer.md).

`1` shows the confirm:

```
Did Rs. 46,480 from Wren arrive?

2. Confirm
0. Go back
```

The sale stays open, reserved fiat stays 46,480, and Wren gets no message. `1`, `9`, and `abc` each repeat it. `0` shows that sale. Standing alone, Wren has marked I've paid, and P2 sends `1` twice on the alert. The second repeats that confirm. Recovered fiat stays 0.

`2` confirms that sale's fiat and replies `Wren's sale of Rs. 46,480 confirmed.`, then the P2 main menu, whose first row is `1. Open sales (0)`. Recovered fiat is 46,480 and reserved fiat is 0. BB sends Wren:

```
✅ I received your Rs. 46,480.

Your 560,000 sats go out in my next payout, to:
bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh

You'll get a message when they are sent.
```

Wren then has no screen, so `1` gets no reply, and `buy` shows the P1 menu. Standing alone, Wren has marked I've paid, and `1` then `2` on the alert do the same and send Wren that same message. Standing alone, Cid's sale of fiat 33,520 and 320,000 sats, in custody mode, is open too. `2` replies that line, then Open sales with `1. Cid — Rs. 33,520` as its one row, and sends Cid nothing. P2's `2` on the confirm for Cid's sale then sends Cid:

```
✅ Purchase complete.

Amount: Rs. 33,520
Bitcoin: 320,000 sats
Held by: me, until you ask for it

30-day volume: Rs. 33,520
Rs. 16,481 more now drops your premium to 4.5%.

“The more bitcoin we buy, the less politicians matter.”
```

Standing alone, Cid's sale is open too, and Wren cancels Wren's sale while P2 is on it, or on that confirm. `1` on that sale and `2` on that confirm each confirm nothing and show Open sales with Cid's sale as its one row. Recovered fiat stays 0. Standing alone, Wren's `buy` has queued the pay screen again when P2 sends `2`. BB drops that pay screen, and Wren gets only the message above.

### Command: confirm fiat — the purchase-complete message

P2 confirms the fiat of a custody P1's sale, and BB sends that P1 the purchase-complete message.

This runs with Code item `confirm-fiat` ([roadmap](../roadmap.md)). In each case P2 confirms, one after another, the fiat of sales of a P1 with no earlier completed purchase. The case gives what the last message shows between its `Held by` line and its saying.

| Base premium | Fiat of each sale | Shown |
|---|---|---|
| 5% | 2,500 | `30-day volume: Rs. 2,500`, then `Rs. 2,500 more now drops your premium to 6%.` |
| 5% | 10,000 | `30-day volume: Rs. 10,000`, then `Rs. 15,000 more now drops your premium to 4.75%.` |
| 5% | 50,000 | `30-day volume: Rs. 50,000`, then `Rs. 1 more now drops your premium to 4.5%.` |
| 5% | 40,000, then 10,001 | `30-day volume: Rs. 50,001`, and no line below it |
| 1% | 5,000 | `30-day volume: Rs. 5,000`, then `Rs. 5,000 more now drops your premium to 1%.` |
| 1% | 10,000 | `30-day volume: Rs. 10,000`, and no line below it |

Given seven sales of 2,500, the messages end with these sayings, in this order, and the seventh ends with the first again:

```
“The more bitcoin we buy, the less politicians matter.”
“It’s inevitable that all governments will print their own fiat currency to shreds to buy Bitcoin.”
“The only way to know that the #Bitcoin you bought really exists is to withdraw from the exchange or service to your own wallet.”
“Do you realize how stupid we are going to look to future generations when they find out most of us believed the only way for money to work is to have a banking cartel that can create it out of thin air?”
“Bitcoin is not a scam. The real scam is going to a 9-5 for 40 years.”
“Separation of money and state is a moral imperative.”
```

Standing alone, base premium is 5%, and P2 confirms a sale of 33,520 and, 30 days later, a sale of 2,500. The second message shows `30-day volume: Rs. 2,500`, then `Rs. 2,500 more now drops your premium to 6%.`, and ends with the second saying.

### Command: sale expiry — the P1 and P2 are told

The clock expires each open sale that is due at its time.

This runs with Code item `expire-sale` ([roadmap](../roadmap.md)).

Given the worked self-custody P1, nickname `Wren`, on the pay screen of that P1's open sale of fiat 46,480, a clock 24 hours after that sale opened, with no I've paid, sends that P1:

```
Your sale of Rs. 46,480 expired. You did not mark I've paid within 24 hours.

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat
```

It sends P2, in Note to Self, `Wren's sale of Rs. 46,480 expired. I've paid was not marked within 24 hours.` That P1's `1` then shows Buy. Standing alone, P2 is at Record a lot's net-sats prompt when P2's message arrives, and `1066666` prompts for the acquisition price. Standing alone, that P1 has marked I've paid, and the clock sends neither message.

### Message: Purchases

A P1 opens Purchases and pages through it.

This runs with Code item `confirm-fiat` ([roadmap](../roadmap.md)).

Given the worked self-custody P1 has no completed purchase, P1 main `3` replies `There are no purchases yet.`, then the P1 main menu. Another P1's completed purchase changes nothing there. Given that P1's one completed purchase of fiat 46,480 and 560,000 sats, at price 8,300,000 per bitcoin, whose fiat P2 confirmed on 2 November 2026 at 15:00, P1 main `3` shows:

```
Rs. 46,480 — 560,000 sats at Rs. 83,00,000 per bitcoin, 2 Nov 2026

1. Next page
2. Add from CSV
3. Export to CSV
0. Go back
```

`1` replies `There are no more purchases.`, then that screen. `2` and `3` each reply `To be implemented.`, then that screen. `9` repeats it, and `abc` gets no reply. `0` shows the P1 main menu. Standing alone, P2 confirmed that fiat on 31 December 2026 at 23:59:59, and the row ends in `31 Dec 2026`. Standing alone, P2 confirmed it one second later, and the row ends in `1 Jan 2027`. Standing alone, P2 confirmed it on 29 February 2028 at 12:00, and the row ends in `29 Feb 2028`. Standing alone, that sale opened on 1 November 2026 at 16:00 and P2 confirmed its fiat on 2 November 2026 at 15:00, and the row ends in `2 Nov 2026`.

Given eleven completed purchases for that P1, the first page shows ten rows, newest first. The oldest ten are of fiat 1,001 through 1,010, one more each day from 1 September 2026, and the newest is the one above. The first page starts with that row and ends with the row of fiat 1,002. `1` there shows:

```
Rs. 1,001 — 11,693 sats at Rs. 85,60,000 per bitcoin, 1 Sep 2026

1. Next page
2. Add from CSV
3. Export to CSV
0. Go back
```

`2` there replies `To be implemented.`, then that page. `1` there replies `There are no more purchases.`, then that page. `0` there shows the P1 main menu.

### Message: Check bitcoin price

A P1 opens Check bitcoin price.

This runs with Code item `check-price` ([roadmap](../roadmap.md)).

Given the worked self-custody P1, base premium 4%, no completed purchase in the 30 days, and spot 8,000,000 per bitcoin, P1 main `2` replies:

```
Spot: Rs. 80,00,000 per bitcoin
Your price: Rs. 83,20,000 per bitcoin, at your base premium
Base premium: 4%
Premium now: 7%, on a 30-day volume of Rs. 0

1. Buy
2. Check bitcoin price
3. Purchases
4. FAQ
5. More
0. Back to chat
```

It has no Premium row. No sale opens. Reserved fiat stays 0. When the oracle has no spot, `2` replies `There is no price now.`, then the P1 main menu, and no sale opens. Standing alone, base premium is 5%, and spot is 8,000,010 per bitcoin. The price is 8,400,010.5 per bitcoin, so `2` shows `Spot: Rs. 80,00,010 per bitcoin` and `Your price: Rs. 84,00,011 per bitcoin, at your base premium`.

With Code item `confirm-fiat`, given that P1's completed purchase of fiat 46,480 confirmed in the 30 days, and spot 8,000,000 per bitcoin, `2` shows `Your price: Rs. 83,20,000 per bitcoin, at your base premium`, `Base premium: 4%`, and `Premium now: 3.75%, on a 30-day volume of Rs. 46,480`.

### Message: after a restart

BB stops and starts again on the same database file. Then a P1 or P2 sends a message.

From Code item `p2-menu`, a screen survives a restart, and the cases on More, no screen, and a stored screen BB does not know run with it. Each other case runs with the Code item the table above names for its screen, except where it names one ([roadmap](../roadmap.md)).

Given P1 `+910000000001` on More, `1` replies `To be implemented.` and shows More. Given Ada on the second onboarding step, `4 years` shows the third. Given P1 `+910000000001` with no screen, `1` gets no reply. Given P2 with no screen, `1` shows the P2 main menu. Given P1 `+910000000001` with the stored screen `not a screen`, which BB does not know, `1` gets no reply. Given P2 with that stored screen, `1` shows the P2 main menu. Given P2 with the stored screen `{"screen":"Record a lot: not a step"}`, which BB does not know, `1` shows the P2 main menu. Given P2 on the main menu, `5` replies `To be implemented.` and shows it. Given P1 `+910000000001` on More, P2 on the main menu, and then `0` from `+910000000002` on the P1 main menu, `1` from `+910000000001` replies `To be implemented.` and shows More, `1` from P2 replies `There is no open sale.` and shows the P2 main menu, and `1` from `+910000000002` gets no reply.

Given P2 at Record a lot's acquisition-price prompt, with the net sats `1066666` entered, no lot is recorded. `7500000` prompts for the base price. `8000000`, then fiat account `p2-lot@fixture`, not offered, Skip, and confirm record the worked lot, with purchase cost 80,000 and net sats 1,066,666. Standing alone, a fault at the persistence port stops BB right after the write that records that lot. The next message, `1`, records no second lot. Standing alone, a fault at the persistence port stops that write before it completes. No lot is recorded, and P2 is still at that confirm. With the fault gone, `1` records one lot. Standing alone, BB restarts before every message from P2 main `3` to that confirm's `1`, and then before Open a lot's `2`, External sale's `1`, and `0`, once with the comment skipped and once with the comment `March buy`. No reply changes. Standing alone, with a second lot recorded, BB restarts at the lot-number prompt, and `2` shows the second lot's screen. BB restarts again, and `9` repeats that screen. The next case runs with Code item `offered-lot`. Standing alone, P2 is at the confirm of that lot as an offered lot, with screenshot `rate.png`, and BB restarts there. Confirm records one offered lot, with net sats 1,066,666 and screenshot `rate.png`.

With Code item `external-sale`, BB restarts before every message from the worked lot's screen to External sale's confirm `1`, once send now with the note `cash at the meetup` and once send later with the note skipped. No reply changes, and each confirm records one external sale. With Code item `split-lot`, BB restarts before every message from Record a lot's base-price prompt to that confirm's `1`, once for the split lot with no caps and once for the one with caps, and then before Open a lot's `2` for the one with caps. No reply changes. Given the split lot with caps and the P1's open sale of 40,000, BB restarts before every message from that lot's screen to External sale's confirm `1` on `p2-upi2@fixture`, once send later and once send now. No reply changes, and each confirm records one external sale on `p2-upi2@fixture`. With Code item `slot-lot`, BB restarts the same way along Record a lot for the slot lot, along External sale of 33,520 on its `p2-upi2@fixture` payment slot, and along the P1's offer on that lot from `2` to the pay screen, and at Buy's reply that the amount is no free payment slot, where `9` repeats it. No reply changes. With Code item `add-p1`, BB restarts before every message from P2 main `4` to Add's confirm `1` for Ada, once in custody and once in self-custody. No reply changes, and one P1 is added in that custody mode. With Code item `add-p1c`, given Ada added, BB restarts before every message from P2 main `4` to Add's confirm `1` for Cid with referral share `2.5%`. No reply changes, and Cid is added as a P1C introduced by `+910000000001`, with referral share `2.5%`. With Code item `list-p1s`, given Ada, Bea, and Cid, BB restarts on Open a friend's list, and `3` shows Cid's screen. BB restarts again, and `9` repeats that screen. With Code item `deactivate-p1`, given Ada, Bea, and Cid, BB restarts on Bea's Deactivate confirm, and `1` deactivates `+910000000002` and replies `East deactivated.`, then Bea's screen with `Status: deactivated`. With Code item `default-trade-amount`, given Ada, Bea, and Cid, BB restarts at Ada's default trade amount prompt, and `25000` replies `Default trade amount set.`, then Ada's screen with `Default trade amount: Rs. 25,000`. BB restarts at Ada's base premium prompt, and `4` replies `Base premium set.`, then Ada's screen with `Base premium: 4%`. With Code item `default-minimum-buy`, BB restarts at the default minimum buy prompt, and `2500` replies `Default minimum buy set.`, then Desk. BB restarts again, and the default minimum buy is `2500`. With Code item `acquisition-fee`, given the worked lot, the second lot, and a send-later external sale of 100,000 sats for 20,000 fiat on lot 2, which is then settlement pending, BB restarts on lot 2's screen, at its acquisition-fee prompt, and on its confirm for 30,000 sats. No reply changes, and `1` on that confirm replies `Acquisition fee of 30,000 sats recorded.`, then lot 2's screen without its `6` row. Lot 2's acquisition fee is 30,000 sats, and lot 1 has none. With Code item `announce`, given Ada, Bea, and Cid, and Bea deactivated, BB restarts before every message from Friends `3` to the confirm's `1`, with file `note.png`. No reply changes, and `+910000000001` and `+910000000003` each get one announcement with that file.

Given P2 adding `+910000000003`, at the introduction menu with the base premium `3%` accepted, `2` prompts for the default trade amount.

Given the worked self-custody P1 at Buy's Other amount prompt, spot 8,000,000 per bitcoin, `46480` shows fiat 46,480, 560,000 sats, price 8,300,000 per bitcoin, premium 3.75%, and Confirm, as `Amount: Rs. 46,480`, `You receive: 560,000 sats`, `Spot: Rs. 80,00,000 per bitcoin`, `Your price: Rs. 83,00,000 per bitcoin`, and `Your premium: 3.75%` above `1. Confirm`, `2. Change amount`, and `0. Go back`.

The price cases run with Code item `reserve-fiat`. Given that price screen, with spot still 8,000,000 per bitcoin, `1` leads to the address prompt. Standing alone, spot is now 10,000,000 per bitcoin. `1` shows fiat 46,480, 448,000 sats, spot 10,000,000 per bitcoin, price 10,375,000 per bitcoin, premium 3.75%, and Confirm. No sale opens. Reserved fiat stays 0. `1` then leads to the address prompt, and `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` opens a sale of fiat 46,480 and sale allocation 448,000 sats. Standing alone, a custody-mode P1 with base premium 4% and no completed purchase in the 30 days is on that price screen, and spot is now 10,000,000 per bitcoin. `1` shows those same figures. `1` then opens a sale of fiat 46,480 and sale allocation 448,000 sats, with no address and no destination. Standing alone, spot is now 6,000,000 per bitcoin. `1` says sats are not available for sale now, and opens no sale. Standing alone, there is now no spot. `1` says there is no price, and no sale opens. Standing alone, that custody-mode P1 names `46480` at spot 10,000,000 per bitcoin, and spot is now 8,000,000 per bitcoin. `1` shows fiat 46,480, 560,000 sats, spot 8,000,000 per bitcoin, price 8,300,000 per bitcoin, premium 3.75%, and Confirm. No sale opens. Reserved fiat stays 0.

Given that P1 at the address prompt, with spot still 8,000,000 per bitcoin, `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` opens a sale of fiat 46,480 and sale allocation 560,000 sats. Standing alone, spot is now 10,000,000 per bitcoin. That address shows the price screen with 448,000 sats, spot 10,000,000 per bitcoin, and price 10,375,000 per bitcoin, and no sale opens. `1` opens a sale of fiat 46,480 and sale allocation 448,000 sats with that destination, and does not ask for the address. Standing alone, spot is now 6,000,000 per bitcoin. That address says `Sats are not available for sale now.`, with `0. Go back` below it, and no sale opens.

With Code item `reserve-fiat`, and no restart, spot moving to 10,000,000 per bitcoin while that price screen, or that address prompt, is open gives those same replies.

Given that P1's open sale of fiat 46,480, the pay screen's `1` tells P2. The sale stays open. Reserved fiat stays 46,480. Given P2 on the alert of that I've paid, `9` shows that sale. The next cases run with Code item `cancel-sale`. Given that pay screen, `2` cancels the sale, with the reply of [Cancel](#message-cancel). Standing alone, P2 cancels that sale, BB restarts, and that P1's `1` gets no reply. Standing alone, P2 is on Cancel's confirm for that sale, BB restarts, and `1` cancels it. Standing alone, given Open sales with the P1 sale of 46,480 on row `1` and the P1C sale of 33,520 on row `2`, and the P1 sale then cancelled, `2` opens the P1C sale. Standing alone, `1` records nothing and shows Open sales with the P1C sale as its one row. Reserved fiat stays 33,520. The next two cases run with Code item `confirm-fiat`. Standing alone, P2 is on Confirm fiat's confirm for that sale, BB restarts, and `2` confirms its fiat, with the replies of [Confirm fiat](#message-confirm-fiat). Standing alone, P2 confirms that sale's fiat, BB restarts, and that P1's `1` gets no reply. The next two cases run with Code item `expire-sale`. Given that pay screen, and that sale then expired, `1` shows Buy. Given the worked lot's Open sales, with the P1 sale of 46,480 on row `1` and the P1C sale of 33,520 on row `2`, and the P1 sale then expired, `2` opens the P1C sale, and `1` then `2` there leave recovered fiat 33,520 and reserved fiat 0. Standing alone, `1` records nothing and shows Open sales with the P1C sale as its one row. Reserved fiat stays 33,520.

This runs with Code item `accept-offer`. Given the worked P1's offer, `1` prompts for the address. These two run with Code item `expire-offer`. Given that offer, and then offer expiry, `1` says the offer has expired. Given that offer's address prompt, and then offer expiry, `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh` says the offer has expired. Neither opens a sale.

With Code item `confirm-fiat`, given that P1's eleven completed purchases and the second page of Purchases, `1` replies `There are no more purchases.`, then that page.

With Code item `payout-batch`, BB restarts before every message from the closing lot's screen with its `7` row through Pay now, P2 main `2`, Payout batches, and that batch to its `0`. No reply changes, and one payout batch is returned. With Code item `custody-reserve-payout`, BB restarts before every message from Payouts `2` through the reserve address and its confirm, Wren's batch's acknowledgement, and the custody-reserve payout's acknowledgement. No reply changes, and one custody-reserve payout is returned.
