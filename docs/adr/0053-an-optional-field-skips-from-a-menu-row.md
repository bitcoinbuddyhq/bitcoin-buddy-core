# An optional field skips from a menu row

`0` is Back on every screen. The lot comment, the external-sale note, the announcement file, and the introduction are optional, so those fields cannot use `0` to skip. Each one is a menu with `1` Enter, `2` Skip, and `0` Go back. Enter opens the prompt, and `0` on that prompt returns to the menu. Skip leaves the field empty. The screens are specified in [menu](../spec/menu.md).

## Considered options

- `0` skips the optional field. There is no one-step back.
- The word `skip` on the prompt. A comment or a note can be that word, and the menu stays the way in ([ADR-0038](0038-numbered-signal-menus.md)).
