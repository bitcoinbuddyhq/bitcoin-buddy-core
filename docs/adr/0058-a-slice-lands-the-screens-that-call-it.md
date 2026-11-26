---
status: amended by ADR-0060 and ADR-0063
---

# A slice lands the screens that call it

The Code list built the domain functions first and the menus last. The P1 menu routed a sale and an offer only near the end of the list, and the P2 menu came after that. Until then, only a test could reach a merged slice. Over the dev hub, a P1 saw the main menu and nothing behind it, and P2 could not record a lot or add a P1.

Each Code item lands the P1 and P2 screens that call its functions. The P2 main menu lands with the first P2 screen, Record a lot. That no longer holds. It lands with Code item `p2-menu`, before Record a lot, because one slice with both was too large to review. The P1 and P2 menu items are removed from the Code list, because every screen they held now lands with the item whose function it calls. Until its item lands, a row's digit is treated as a digit that is not on the menu, so it repeats the menu. That no longer holds. [Menu](../spec/menu.md) says what a row answers until its item lands. The dev hub delivers each send to the connection registered as its recipient, so a welcome, an alert, or an offer can be seen by hand. The dev hub can use the fixed-spot fake at the price oracle port, so the price screens work by hand before the oracle adapter exists. That flag picks an adapter for the port. It does not call a function past the menus.

The alternative was dev-only commands on the hub that call each function directly. It was rejected because it is a second interface to keep in step with the menus, and a check through it drives something no P1 or P2 ever sees. The cost of this choice is a larger slice: its function, its screens, and the seam cases of both.
