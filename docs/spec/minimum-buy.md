# Default minimum buy

## Set the default minimum buy

P2 sets the default minimum buy. It is one fiat amount for the desk. Before P2 sets it, it is 1,000, and P2 cannot set it below 1,000 ([ADR-0044](../adr/0044-the-default-minimum-buy-starts-at-1000.md)). Opening a sale is not part of this.

P2 confirms a fiat amount. Every confirm, including the first, replaces the minimum only when no open sale exists, no offer that was not accepted and has not expired exists, and no lot is offered or open. The first such confirm replaces 1,000. Otherwise that confirm does not replace the minimum and does not change a default trade amount. A confirm below 1,000, or above the maximum buy, 50,000, does not replace the minimum and does not change a default trade amount.

When the minimum rises, every recorded default trade amount below it becomes that new minimum, except a deactivated P1's amount, which stays. A recorded amount already at or above the new minimum stays. Lowering the minimum does not reduce a recorded amount.

Seeded: before any confirm, the default minimum buy is `1000`. P2 confirms `999`. The default minimum buy stays `1000`. Standing alone, before any confirm, an offer of fiat `46480` has been sent. P2 confirms `50000`. The default minimum buy stays `1000`. The offer stays `46480`. Standing alone, with no open sale, no offer that was not accepted and has not expired, and no offered or open lot, and given a P1 who is not deactivated with default trade amount `1000`, a deactivated P1 with default trade amount `1000`, and a P1 with default trade amount `5000`, P2 confirms `2500`. The default minimum buy is `2500`. The active `1000` becomes `2500`. The deactivated `1000` stays `1000`. The `5000` stays `5000`. P2 confirms `1000` again under those same empty conditions. The default minimum buy is `1000`. The `2500` stays `2500`. Given an open sale, confirming `2500` leaves the default minimum buy `1000` and leaves the amounts as they are. Given an open lot, no open sale, and no offer that was not accepted and has not expired, confirming `2500` leaves the default minimum buy `1000` and leaves the amounts as they are. Given an offered lot, no open sale, and no offer that was not accepted and has not expired, confirming `2500` leaves the default minimum buy `1000` and leaves the amounts as they are. Confirming `50001` leaves the default minimum buy `1000` and leaves the amounts as they are.

## Seams

### `set_default_minimum_buy`

`bitcoin_buddy::application::minimum_buy::set_default_minimum_buy`

The test waits until Specify is done ([roadmap](../roadmap.md)).

Before any confirm, the default minimum buy is `1000`. P2 confirms `999`. The default minimum buy stays `1000`. Standing alone, before any confirm, an offer of fiat `46480` has been sent. P2 confirms `50000`. The default minimum buy stays `1000`. The offer stays `46480`. Standing alone, with no open sale, no offer that was not accepted and has not expired, and no offered or open lot, and given a P1 who is not deactivated with default trade amount `1000`, a deactivated P1 with default trade amount `1000`, and a P1 with default trade amount `5000`, P2 confirms `2500`. The default minimum buy is `2500`. The active `1000` becomes `2500`. The deactivated `1000` stays `1000`. The `5000` stays `5000`. P2 confirms `1000` again under those same empty conditions. The default minimum buy is `1000`. The `2500` stays `2500`. Given an open sale, confirming `2500` leaves the default minimum buy `1000` and leaves the amounts as they are. Given an open lot, no open sale, and no offer that was not accepted and has not expired, confirming `2500` leaves the default minimum buy `1000` and leaves the amounts as they are. Given an offered lot, no open sale, and no offer that was not accepted and has not expired, confirming `2500` leaves the default minimum buy `1000` and leaves the amounts as they are. Confirming `50001` leaves the default minimum buy `1000` and leaves the amounts as they are.
