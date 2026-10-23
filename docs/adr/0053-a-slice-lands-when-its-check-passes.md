# A slice lands when its check passes

pstack's TDD flow is used as it is. A slice is the one Code item named by Next on main, and it lands when the project check passes, the pull request includes each new test's failing output and the passing check, and the pull request quotes each new assertion beside the spec sentence it pins. Merge, a real chain, a real Signal account, and the phone check stay a human decision, and a new ADR is required only when a slice would choose something the specs and existing ADRs do not already say.

## Considered options

- Treating code as the only spec.
