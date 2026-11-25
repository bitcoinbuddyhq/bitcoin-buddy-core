# Architecture decisions

ADRs stay flat and sequential because decisions can cross capability boundaries. The filename carries the number; the title states the decision. Keep superseded ADRs for history and mark their status.

## Cross-cutting

- [ADR-0001 — Keep custody with P2 outside BB](0001-keep-custody-with-p2.md)
- [ADR-0003 — Run BB on one phone](0003-phone-stack.md)
- [ADR-0072 — The bot runs as P2's own Signal account](0072-the-bot-runs-as-p2s-own-signal-account.md)
- [ADR-0004 — Settle on-chain, not Lightning](0004-settle-on-chain.md)
- [ADR-0038 — Numbered Signal menus](0038-numbered-signal-menus.md)
- [ADR-0053 — An optional field skips from a menu row](0053-an-optional-field-skips-from-a-menu-row.md)
- [ADR-0039 — An external wallet builds and signs every transaction](0039-an-external-wallet-builds-and-signs-every-transaction.md)
- [ADR-0041 — On-chain now, not on-chain only](0041-on-chain-now-not-on-chain-only.md)
- [ADR-0056 — The dev hub follows the P1 menu](0056-the-dev-hub-follows-the-p1-menu.md) — amended by [ADR-0063](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0057 — A slice follows the slices that create its givens](0057-a-slice-follows-the-slices-that-create-its-givens.md) — amended by [ADR-0060](0060-the-lot-ledger-seams-take-lot-events-as-input.md) and [ADR-0063](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0058 — A slice lands the screens that call it](0058-a-slice-lands-the-screens-that-call-it.md) — amended by [ADR-0060](0060-the-lot-ledger-seams-take-lot-events-as-input.md) and [ADR-0063](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0060 — The lot ledger's seams take lot events as input and land no screen](0060-the-lot-ledger-seams-take-lot-events-as-input.md) — amended by [ADR-0064](0064-seams-name-a-message-or-a-command.md)
- [ADR-0062 — Give sats, fiat, fiat-per-bitcoin rates, and percents their own types](0062-give-sats-fiat-rates-and-percents-their-own-types.md)
- [ADR-0063 — Development runs the bot against a fake signal-cli](0063-development-runs-the-bot-against-a-fake-signal-cli.md)
- [ADR-0064 — Seams name a message or a command](0064-seams-name-a-message-or-a-command.md) — amended by [ADR-0065](0065-send-backups-to-a-backup-holder.md)
- [ADR-0065 — Send each backup to a backup holder, encrypted to an age public key](0065-send-backups-to-a-backup-holder.md)
- [ADR-0068 — Worked figures live once, in seam case data](0068-worked-figures-live-once-in-seam-case-data.md)
- [ADR-0069 — A screen survives a restart](0069-a-screen-survives-a-restart.md)
- [ADR-0070 — One clock driver reads what is due from the records](0070-one-clock-driver-reads-what-is-due-from-the-records.md)

## Inventory and settlement

- [ADR-0002 — Lock lots at exact cost recovery](0002-lock-lots-at-exact-cost-recovery.md)
- [ADR-0009 — Saleable sats exclude every sale allocation](0009-saleable-sats-exclude-sale-allocations.md)
- [ADR-0010 — Take the acquisition fee out before referral commission sats](0010-acquisition-fee-comes-out-before-referral.md)
- [ADR-0011 — Batch one lot's self-custody payouts](0011-one-lot-per-payout-batch.md)
- [ADR-0049 — A payout week is seven calendar days](0049-a-payout-week-is-seven-calendar-days.md)
- [ADR-0014 — Net sats depend on whether the Electrum plugin is on](0014-net-sats-depend-on-the-electrum-plugin.md)
- [ADR-0016 — The purchase cost is what P2 paid](0016-purchase-cost-is-what-p2-paid.md)
- [ADR-0022 — P2 chooses send now or send later](0022-p2-chooses-send-now-or-send-later.md)
- [ADR-0023 — An external sale keeps its price](0023-an-external-sale-keeps-its-price.md)
- [ADR-0024 — An offered lot becomes settlement pending when its purchase cost is recovered](0024-an-offered-lot-becomes-settlement-pending-when-recovered.md)
- [ADR-0025 — An external sale stays within the purchase cost left after reserved fiat](0025-an-external-sale-stays-within-reserved-fiat.md)
- [ADR-0026 — A filled offered lot is closing before the fiat is confirmed](0026-a-filled-offered-lot-is-closing.md)
- [ADR-0043 — An offered lot stays offered for 24 hours](0043-an-offered-lot-stays-offered-for-24-hours.md)
- [ADR-0027 — The acquisition fee can be entered in settlement pending](0027-the-acquisition-fee-can-be-entered-in-settlement-pending.md)
- [ADR-0032 — A final sale is an external sale](0032-a-final-sale-is-an-external-sale.md)
- [ADR-0034 — P2 gives the reserve address for the custody-reserve payout](0034-p2-gives-the-reserve-address-for-the-custody-reserve-payout.md)
- [ADR-0036 — A loss close pays what it owes from the inventory wallet](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md)
- [ADR-0037 — P2 enters the on-chain fee only when Electrum is off](0037-p2-enters-the-on-chain-fee-only-when-electrum-is-off.md) — amended by [ADR-0067](0067-a-restored-lot-pays-by-hand.md)
- [ADR-0066 — Record the signed payout transaction before it is broadcast](0066-record-the-signed-payout-transaction-before-it-is-broadcast.md)
- [ADR-0067 — A restored lot pays by hand](0067-a-restored-lot-pays-by-hand.md)
- [ADR-0040 — A recovered lot pays an uncovered custody-reserve fee from other inventory-wallet sats](0040-a-recovered-lot-pays-an-uncovered-custody-reserve-fee-from-other-sats.md)
- [ADR-0042 — An offer and an open sale expire after 24 hours](0042-an-offer-and-an-open-sale-expire-after-24-hours.md)
- [ADR-0054 — I've paid holds the open sale until P2 responds](0054-ive-paid-holds-the-open-sale-until-p2-responds.md)
- [ADR-0055 — A P1 can cancel an open sale before I've paid](0055-a-p1-can-cancel-before-ive-paid.md)
- [ADR-0059 — Store each inventory lot as an append-only lot ledger](0059-store-each-inventory-lot-as-an-append-only-lot-ledger.md)
- [ADR-0061 — Enter the acquisition fee once, before the custody-reserve payout is returned or sent](0061-enter-the-acquisition-fee-once-before-the-custody-reserve-payout.md)

## P1, pricing, offers, and referrals

- [ADR-0018 — Record the base premium and the default trade amount when adding a P1](0018-record-premium-and-default-trade-amount-on-add.md)
- [ADR-0019 — A P1 has a display name and a nickname](0019-a-p1-has-a-display-name-and-a-nickname.md)
- [ADR-0020 — A deactivated P1 stays recorded](0020-a-deactivated-p1-stays-recorded.md)
- [ADR-0048 — P2 deactivates a P1 only when that P1 has no open sale](0048-p2-deactivates-a-p1-only-when-that-p1-has-no-open-sale.md)
- [ADR-0021 — An offer is priced from the lot's base price](0021-an-offer-is-priced-from-the-lot-base-price.md)
- [ADR-0017 — The premium amount is the sale price minus the base price](0017-premium-amount-is-price-minus-base-price.md)
- [ADR-0028 — An oversized request reports the most fiat that still fits](0028-an-oversized-request-reports-the-most-fiat-that-still-fits.md)
- [ADR-0029 — The premium is the base premium plus the volume adjustment](0029-premium-is-base-premium-plus-volume-adjustment.md)
- [ADR-0030 — Pay referral commission sats for an ended calendar quarter](0030-pay-referral-commission-for-an-ended-calendar-quarter.md)
- [ADR-0050 — A referring P1 has one latest self-custody destination](0050-a-referring-p1-has-one-latest-self-custody-destination.md)
- [ADR-0031 — Scale a lot's referral commission sats down to its gross profit sats](0031-scale-referral-commissions-to-gross-profit.md)
- [ADR-0033 — A remainder below the default minimum buy is not the maximum available](0033-a-remainder-below-the-default-minimum-buy-is-not-the-maximum-available.md)
- [ADR-0044 — The default minimum buy starts at 1,000](0044-the-default-minimum-buy-starts-at-1000.md)
- [ADR-0045 — A P1 has at most one open sale](0045-a-p1-has-at-most-one-open-sale.md)
- [ADR-0046 — Floor a sale's sats and compare the division before the floor](0046-floor-a-sales-sats-and-compare-before-the-floor.md)
- [ADR-0051 — Acceptance compares an offer's stored sats](0051-acceptance-compares-an-offers-stored-sats.md)
- [ADR-0071 — A sale opens only at the price the P1 last saw](0071-a-sale-opens-only-at-the-price-the-p1-last-saw.md)
- [ADR-0052 — Status sums purchase cost left across open lots](0052-status-sums-purchase-cost-left-across-open-lots.md)
- [ADR-0047 — Buy uses the oldest open lot the amount fits](0047-buy-uses-the-oldest-open-lot-the-amount-fits.md)

## Superseded

- [ADR-0006 — Use Rust now; build payout transactions later](0006-build-payout-transactions-in-rust.md) — superseded by [ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md).
- [ADR-0035 — A lot closed at a loss does not return a custody-reserve payout](0035-a-lot-closed-at-a-loss-does-not-return-a-custody-reserve-payout.md) — superseded by [ADR-0036](0036-a-loss-close-pays-what-it-owes-from-the-inventory-wallet.md).
