# Spec

What the product does — behavior, flows, copy. One file per capability. The minimum that states it.

Write the spec for a change before the code. `CONTEXT.md` supplies the words; this directory supplies the behavior.

Each file includes a `## Seams` section: the public interfaces tests will exercise. Tests are written only at seams listed there.
