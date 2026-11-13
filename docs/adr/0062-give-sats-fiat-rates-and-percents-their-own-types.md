# Give sats, fiat, fiat-per-bitcoin rates, and percents their own types

The specs divide fiat by a fiat-per-bitcoin rate and floor the result to a whole sat, compare that division before the floor ([ADR-0046](0046-floor-a-sales-sats-and-compare-before-the-floor.md)), mark spot up by a premium, and let gross profit sats go negative. When every figure is a bare integer, passing sats where fiat belongs compiles, and each Code item that does this arithmetic writes its own floor. BB gives each kind of figure its own type in `bitcoin_buddy::domain::money`, and only that module converts one money type into another or rounds, so each rounding the specs state is written once.

## Types

Each figure takes the type of the unit that the glossary or the spec gives it.

- A figure in sats is `Sats`, a whole number that is never negative.
- Gross profit sats and P2 profit sats are `SignedSats`, the only sats the specs let go negative.
- A figure in fiat is `Fiat`, a whole number that is never negative.
- A figure per bitcoin is `FiatPerBitcoin`, including spot, the acquisition price, the base price, a price, and the premium amount. It holds its exact value as a ratio of two integers, so the module never rounds a rate it keeps, such as an external sale's price of that fiat for those sats.
- A base premium, a premium, and a referral share are `Percent`, which is never negative.
- A volume adjustment is `SignedPercent`, the only percent the specs let go negative.

No money type wraps a float.

## Considered options

- Bare integers. A sats value passed as fiat compiles, and every Code item repeats the floor and the compare before the floor.
- `f64`. For the first sale that stands alone in [sale](../spec/sale.md), dividing the fiat by the price that spec states and then scaling to sats floors the sale allocation one sat low. Scaling the fiat to sats before the division lands on that spec's figure.
- A decimal crate. It is exact, but one decimal type for every figure still lets sats and fiat mix.
- `Amount` and `SignedAmount` from the `bitcoin` crate. They cover sats only.
- One signed type for all sats, or for all percents. A negative sale allocation would compile, and so would a volume adjustment passed as a premium.

## Consequences

The module rounds only where a spec states the rounding, such as the floor to a whole sat. Any other rounding goes into its spec before the module does it. Premium sats, when the fiat does not divide evenly at the base price, need one. So does a screen that shows a rate that is not a whole fiat amount.

No Code item of its own creates the module. The first Code item that handles a money figure adds that figure's type, because the types have no spec seam apart from the behaviors that use them.
