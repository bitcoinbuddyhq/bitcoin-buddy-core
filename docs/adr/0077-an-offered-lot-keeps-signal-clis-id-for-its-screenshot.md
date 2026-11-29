# An offered lot keeps signal-cli's id for its screenshot

P2 gives an offered lot's screenshot as an image in Note to Self, and each offer carries it ([inventory](../spec/inventory.md), [offer](../spec/offer.md)). signal-cli keeps each image it receives on its own disk and names it by an id. The lot keeps that id, the file name, and the content type, not the image. Offers leave the outbound queue right after P2's confirm, so BB needs the image only while signal-cli still holds it, and the lot ledger and the stored screen stay small.

## Considered options

- Keep the image in a file table that the lot names. BB would hold the image through a backup restored on another phone, but no offer leaves after the confirm's offers.
- Keep the image in the lot recorded row and the stored screen. A row is never rewritten ([ADR-0073](0073-keep-each-lot-event-as-one-json-row.md)), and each replay of the lot would read the image.
