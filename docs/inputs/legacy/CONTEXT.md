# Bitcoin Buddy

> **Target language, not the shipped bot.** The running app (0.5.3) is the OTC desk in [`Idea.md`](Idea.md): per-trade buys, on-chain payout or optional operator custody. Graduation, fiat redeem, the 12-buy / ₹1 lakh cliff, and a reserved balance that survives across months are **not implemented**. Use the words below when designing that phase. Do not treat them as current menus.

Friend-circle bitcoin onboarding: a trusted Operator holds a capped sats balance for each Buyer until Graduation.

## Language

**Operator**:
The bitcoin-knowledgeable friend who runs the circle, takes fiat, holds each Buyer's sats until Graduation, and is the only custodian.
_Avoid_: P2, ambassador, seller, exchange, company

**Buyer**:
A person the Operator has accepted as a counterparty who accumulates a sats balance by sending fiat. They do not hold keys until Graduation. A friend-of-a-friend is a Buyer only after that accept — an Introduction is not enough.
_Avoid_: P1, P1C, uncle, user, customer, normie, referred buyer

**Circle**:
The Operator plus the Buyers they have accepted. Typical 5–20 humans; hard ceiling ~30–40. May include friends-of-friends. Not a market.
_Avoid_: exchange, user base, community (as a growth object)

**Introduction**:
A current Buyer proposing a Nominee. It does not create a Buyer and does not make the Introducer a custodian.
_Avoid_: referral (as a growth loop), invite, signup

**Nominee**:
The person named in an Introduction. Not in the Circle until the Operator accepts them.
_Avoid_: lead, prospect, P1C

**Introducer**:
The Buyer who made the Introduction. They do not see the Nominee's ledger after accept.
_Avoid_: referrer, affiliate

**Buy**:
One fiat payment from Buyer to Operator that credits a sats amount to that Buyer's balance at that day's rate. The Operator must hold those sats.
_Avoid_: trade, order, purchase, deposit (as a bank term)

**Sats balance**:
The Buyer's claim, denominated in sats, equal to the sum of their Buys minus Graduation and Fiat redeem. It is bitcoin they do not yet hold the keys to.
_Avoid_: account, wallet, IOU in rupees, deposit

**Reserve**:
Sats the Operator has earmarked to one Buyer's balance and must not spend, sell, or assign to anyone else. A sats balance that is not Reserved is not a sats balance.
_Avoid_: inventory (as a pool), float, commingled stack

**Fiat redeem**:
The Operator pays the Buyer fiat and the sats balance returns to the Operator. This is an exit from Phase 1, not Graduation, and does not open the Graduation cliff.
_Avoid_: sell, cash out, withdrawal, refund

**Receipt**:
The Buyer's proof-of-record for a Buy or for the current sats balance, issued by the Operator's instance.
_Avoid_: invoice (Lightning), statement, trade confirmation

**Graduation cliff**:
The hard stop on new Buys: 12 Buys or ₹1 lakh notional, whichever hits first. Further accumulation is refused until Graduation.
_Avoid_: limit, KYC threshold, significant value

**Graduation**:
The Buyer takes self-custody of their sats balance. After this, the Operator is no longer custodian of those sats.
_Avoid_: withdrawal (as the only name), offboarding, on-chain send
