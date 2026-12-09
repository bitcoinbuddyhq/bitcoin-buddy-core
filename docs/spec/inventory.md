# Inventory

## Record an inventory lot

P2 records an inventory lot from inventory. Adding a P1 is not part of this.

P2 enters the net sats, the acquisition price, the base price, and the fiat accounts, as a split lot or a slot lot ([fiat account](fiat-account.md)), then chooses whether the lot is offered. If the lot is offered, P2 gives a screenshot of the base price, as an image P2 sends in Note to Self. BB keeps signal-cli's id, the file name, and the content type for that image, not the image itself ([ADR-0077](../adr/0077-an-offered-lot-keeps-signal-clis-id-for-its-screenshot.md)). A comment is optional. BB keeps it with the lot, and that lot's screen shows it. The confirm shows the purchase cost. P2 confirms. The acquisition fee is not entered here. P1 never sees the acquisition price, and P1 never sees the lot's net sats. A P1 still sees the sats in their own sale.

The lot keeps the net sats as P2 entered them ([ADR-0076](../adr/0076-a-lot-keeps-the-net-sats-p2-entered.md)). The purchase cost is the fiat P2 paid: those sats at the acquisition price, rounded to the nearest whole fiat, with a half rounded up. A lot recorded event that holds no net sats reads them as its purchase cost at its acquisition price, floored to a whole sat. The base price and the acquisition fee stand outside the purchase cost. Folding the fee into it would not change the sats that referral commission sats are taken from. Sales and external sales recover the purchase cost. Recovering the base price times the net sats would recover a different fiat sum from the fiat P2 paid.

BB does not store the inventory wallet's seed. With the Electrum plugin off, P2 settles by hand, so those net sats have already arrived in the inventory wallet, and BB shows no deposit address. With the plugin on, BB shows a deposit address of that wallet, and the net sats are what P2 will send there. BB does not wait for them to arrive, because recording the lot would then wait on the chain.

On confirm, a lot that is not offered is open, and that confirm sends no offer. An offered lot is on offer for 24 hours, and that confirm sends offers as specified in [offer](offer.md). Its lifecycle and accounting are in [lot](lot.md). An offered lot's window is in [offer](offer.md).

Seeded example, plugin off, not offered: net sats 1,066,666, acquisition price 7,500,000 per bitcoin, purchase cost 80,000, base price 8,000,000 per bitcoin, fiat account `p2-lot@fixture`, no comment.

Seeded example, plugin on, not offered: net sats 1,066,666, acquisition price 7,500,000 per bitcoin, purchase cost 80,000, base price 8,000,000 per bitcoin, fiat account `p2-lot@fixture`, no comment, deposit address `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`. The net sats are what P2 will send.

Seeded example, plugin off, offered: net sats 1,066,666, acquisition price 7,500,000 per bitcoin, purchase cost 80,000, base price 8,000,000 per bitcoin, fiat account `p2-lot@fixture`, no comment. P2 gives screenshot `rate.png` of that base price. The lot is offered. That confirm sends offers as specified in [offer](offer.md).

## Seams

### Command: record an inventory lot

P2 confirms an inventory lot, offered or not.

The case with the plugin off and no offer runs with Code item `record-lot`. The offered case, with its screenshot, runs with Code item `offered-lot`. The plugin-on case runs with Code item `deposit-address`. Whether that confirm sends offers runs with Code item `send-offers`, which has recorded P1s to send to ([roadmap](../roadmap.md)).

With the Electrum plugin off, P2 confirms net sats of 1,066,666, an acquisition price of 7,500,000 per bitcoin, a base price of 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, with no comment. With no offer, the result is an open inventory lot with those net sats and a purchase cost of 80,000, and no offer is sent. If P2 offers the lot, P2 gives screenshot `rate.png` of the base price, which signal-cli keeps as `9bd8f2c1.png`, and the result is an offered lot with those net sats, a purchase cost of 80,000, and screenshot `rate.png` with signal-cli's id `9bd8f2c1.png`. That confirm sends offers as specified in [offer](offer.md). The sale price is not part of the offered result.

When the plugin is on and returns `bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh`, and P2 confirms net sats of 1,066,666, an acquisition price of 7,500,000 per bitcoin, a base price of 8,000,000 per bitcoin, and fiat account `p2-lot@fixture`, with no comment and no offer, the result includes that deposit address, the net sats P2 will send are 1,066,666, the purchase cost is 80,000, and no offer is sent. When the plugin is on and gives no address, nothing is recorded.
