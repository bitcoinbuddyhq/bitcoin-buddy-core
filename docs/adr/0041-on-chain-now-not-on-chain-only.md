# On-chain now, not on-chain only

[ADR-0004](0004-settle-on-chain.md) settles on-chain, and [ADR-0039](0039-an-external-wallet-builds-and-signs-every-transaction.md) leaves Lightning settlement out of scope, so P2 can hold exact custodial sats and pay from one inventory wallet. That present scope is not a permanent binding: BB is not tied to on-chain, because later it caters to Lightning, Liquid, Ark, Cashu mints, and others ([future](../future.md)). Specifying those now would replace the on-chain payout specs before any of them is scheduled, so they stay outside Specify and Code.
