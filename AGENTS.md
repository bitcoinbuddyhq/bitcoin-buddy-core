# Agent instructions

BB is a Signal-native, friend-mediated bitcoin desk. Vocabulary: [`CONTEXT.md`](CONTEXT.md). Phase: [`docs/STATUS.md`](docs/STATUS.md).

## Where truth lives

| File | Job |
|------|-----|
| [`CONTEXT.md`](CONTEXT.md) | Vocabulary. Glossary only. |
| [`docs/adr/`](docs/adr/) | Why a hard-to-reverse choice was made. |
| [`docs/spec/`](docs/spec/) | What the product does — behavior, flows, copy. |

[`docs/inputs/`](docs/inputs/) is raw material. Where it disagrees with the three rows above, the input is out of date.

- **Idea / custody / P1 P2 P1C terms** → [`docs/inputs/idea.md`](docs/inputs/idea.md)
- **Architecture / agent-doc pitfalls** → [`docs/inputs/lessons-from-v1.md`](docs/inputs/lessons-from-v1.md)

## Development loop

1. **Vocabulary.** Read `CONTEXT.md`. Use its terms. Done when every name in the change matches the glossary, or the glossary is updated first.
2. **Decisions.** If the change is hard to reverse, surprising without context, *and* a real trade-off, write `docs/adr/NNNN-slug.md` before code. Done when that file exists, or the three-part test fails (skip the ADR).
3. **Spec.** Write or update the matching file in `docs/spec/`. Done when the intended behavior is stated there.
4. **Red.** Write the failing test that encodes the spec. Done when it fails for the right reason.
5. **Green.** Implement. Run the project check (command pending the stack ADR). Done when the check is green.
6. **Commit.** Follow the convention below. Done when HEAD includes the spec, the tests, and the implementation.

## Cursor Cloud

Default execution environment after the first push. Origin (`bitcoinbuddyhq/bitcoin-buddy-core`) is the remote — not a runtime. The bot still runs on the operator's phone.

- Branch, implement, and open an Origin PR. Do not push `main` unless asked.
- Secrets live in Cloud Agent Secrets or committed templates. Never commit `.env`, tokens, phone numbers, or live paths.
- Device / Termux verification is local-only. Hand off Cloud → Local for that; Local → Cloud (`/in-cloud`) for unattended work.
- Do not invent `.cursor/environment.json` until a stack ADR exists and `install` can run tests.

Repo: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core

## Guardrails

- Work from this repo. Predecessor lessons already live in [`docs/inputs/lessons-from-v1.md`](docs/inputs/lessons-from-v1.md).
- Use seeded and fixture data. Commit config templates only — no phone numbers, tokens, or live paths.
- Ask before destructive git (`reset --hard`, `clean`, force-push, rebase of shared history).

## Commit messages

```
Short summary.

Optional one-sentence why.
```

Put app and schema versions in the subject once a version exists.
