# A later fee entry does not change net sats

Net sats are the purchase cost divided by the acquisition price, floored to a whole sat ([ADR-0016](0016-purchase-cost-is-what-p2-paid.md)). Entering the acquisition fee at closing does not change them ([ADR-0010](0010-acquisition-fee-comes-out-before-referral.md)). Later payout fees do not change them either. Whether those sats have already arrived depends on the Electrum plugin ([ADR-0014](0014-net-sats-depend-on-the-electrum-plugin.md)).
