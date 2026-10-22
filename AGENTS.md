# Agent instructions

BB is a Signal-native, friend-mediated bitcoin desk. Vocabulary: [`GLOSSARY.md`](GLOSSARY.md). Phase: [`docs/STATUS.md`](docs/STATUS.md). Remaining work, in order: [`docs/roadmap.md`](docs/roadmap.md).

## Voice

A "what is X?" answer is one defining sentence, then stop. [`.cursor/rules/voice.mdc`](.cursor/rules/voice.mdc).

## Where truth lives

| File | Job |
|------|-----|
| [`GLOSSARY.md`](GLOSSARY.md) | Vocabulary. Glossary only. |
| [`docs/adr/`](docs/adr/) | Why a hard-to-reverse choice was made. |
| [`docs/spec/`](docs/spec/) | What the product does — behavior, flows, copy. |
| [`docs/future.md`](docs/future.md) | Later behavior. Not in the current specify or code lists. |

Open `docs/inputs` only when the user explicitly asks for it. [`.cursor/rules/inputs.mdc`](.cursor/rules/inputs.mdc).

## Spec maintenance

Keep specs as the durable behavioral contract: user-visible rules, flows, copy, and seams. Remove duplicated implementation and test detail as code and tests develop.

## Development loop

1. **Vocabulary.** Read `GLOSSARY.md`. Use its terms. Done when every name in the change matches the glossary, or the glossary is updated first.
2. **Decisions.** Before the spec, write `docs/adr/NNNN-slug.md` (next unused number) only when all three hold: hard to reverse (changing your mind later costs real effort), surprising without context (a later reader will ask why), and a real trade-off (genuine alternatives, with a reason for this one). The file has a title and states the context, the choice, and why. Done when all three hold and the new ADR does that, or when any one is missing and this change adds no ADR.
3. **Spec.** Write or update the matching file in `docs/spec/`, including `## Seams`. Done when the intended behavior and the interfaces under test are stated there. While any item under Specify in [`docs/roadmap.md`](docs/roadmap.md) is unwritten, stop here. Leave the tests unwritten.
4. **Red.** Starts once every item under Specify is written. Write the failing tests at those seams. Commit `Red: <behavior>.` Stop for review. Done when the check fails at the seam and the user has the red output. Loop: [`.cursor/rules/tdd.mdc`](.cursor/rules/tdd.mdc).
5. **Green.** Starts only after the user approves the tests. Minimal implementation. Commit `Green: <behavior>.` Done when the project check is green.
6. **Refactor.** After the green commit, stop. The user reviews that commit. This step starts only when the user says `refactor`. One commit of its own. Change structure only: the spec, the tests, and the observable behavior stay as they are, and the project check stays green. Done when that commit is on the branch and the project check is green. This step is skipped only when the user says to merge without a refactor.

A feature branch may carry red commits. The PR merges when the last slice's green commit passes the project check. A refactor commit may be the tip of that branch.

## Cursor Cloud

Default execution environment after the first push. Origin (`bitcoinbuddyhq/bitcoin-buddy-core`) is the remote — not a runtime. The bot still runs on P2's phone.

- Branch, implement, and open an Origin PR. Never push to `main`, including a force-push, and including when asked.
- Commits are `bitcoinbuddyhq <bitcoinbuddyhq@proton.me>`. Never the Cursor display name. Cloud `install`/`start` run `scripts/apply-git-identity.sh`.
- Secrets live in Cloud Agent Secrets or committed templates. Never commit `.env`, tokens, live phone numbers, or live paths.
- Device / Termux verification is local-only. Hand off Cloud → Local for that; Local → Cloud (`/in-cloud`) for unattended work.
- [`.cursor/environment.json`](.cursor/environment.json) installs the Rust toolchain on Cloud. The project check is the cargo command in [`tests/README.md`](tests/README.md).

Repo: https://cursor.com/codebase/bitcoinbuddyhq/bitcoin-buddy-core

## Guardrails

- Work from this repo. Open `docs/inputs` only when the user explicitly asks for it.
- Use seeded and fixture data. Commit config templates only — no live phone numbers, tokens, or live paths. Seeded fixture numbers are fine.
- Ask before destructive git (`reset --hard`, `clean`, force-push, rebase of shared history). One exception: `--force-with-lease` of your own unmerged `cursor/*` branch after a red-review change request ([`tdd.mdc`](.cursor/rules/tdd.mdc)).

## Commit messages

Feature slices:

```
Red: <behavior>.
Green: <behavior>.
Refactor: <what changed>.
```

Everything else:

```
Short summary.

Optional one-sentence why.
```

End every subject with `[vX.Y.Z]` from `Cargo.toml`, and with `[vX.Y.Z schema N]` once a schema version exists. The app version lives in `Cargo.toml` only. On a branch, the git hooks set that patch to one above the newer of `origin/main` and `main`, and rewrite the subject suffix to match. A rebase does not. When `main` later lands the same patch, the next commit sets the following one. A commit on `main` does not. Do not hand-edit the version. The PR title uses the version in `Cargo.toml`.
