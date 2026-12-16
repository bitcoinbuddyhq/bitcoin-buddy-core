# Agent instructions

Bitcoin Buddy (BB) is a Signal-native, friend-mediated bitcoin desk. Vocabulary: [`GLOSSARY.md`](GLOSSARY.md). Phase: [`docs/STATUS.md`](docs/STATUS.md). Remaining work, in order: [`docs/roadmap.md`](docs/roadmap.md).

## Voice

A "what is X?" answer is one defining sentence, then stop. [`.cursor/rules/voice.mdc`](.cursor/rules/voice.mdc).

## Where truth lives

| File | Job |
|------|-----|
| [`GLOSSARY.md`](GLOSSARY.md) | Vocabulary. Glossary only. |
| [`docs/adr/`](docs/adr/) | Why a hard-to-reverse choice was made. |
| [`docs/spec/`](docs/spec/) | What the product does — behavior, flows, copy. |
| [`docs/spec/cases/`](docs/spec/cases/) | The seam cases and worked figures of each spec that has a case file. |
| [`docs/future.md`](docs/future.md) | Later behavior. Not in the current specify or code lists. |
| [`ISSUE.md`](ISSUE.md) | Open questions to settle later. Each names the Code item that needs the answer. Its Review notes hold the minor findings that a review left on a pull request. |

Open `docs/inputs` only when the user explicitly asks for it. [`.cursor/rules/inputs.mdc`](.cursor/rules/inputs.mdc).

## Spec maintenance

Keep specs as the durable behavioral contract: user-visible rules, flows, copy, seams, and worked figures. Remove duplicated implementation and test detail as code and tests develop. An ADR states the choice and why, and does not copy the spec's worked figures or case procedure. The glossary defines the word, including the bounds of the term, and does not compute a figure the spec pins. STATUS is the phase. It names the current Next item. The roadmap names each item and links the spec; it does not copy the spec's worked figures or case list. The development loop below is the slice procedure. [`tests/README.md`](tests/README.md) is the project check. A spec with a case file keeps its worked figures and seam cases there, and states none. In any other spec, a seam repeats the literal its test quotes, including when two seams state one clock. Narrative in the file that owns the topic may state the rule that seam pins. Narrative in a file that says it does not own the topic does not restate that rule.

## Development loop

1. **Vocabulary.** Read `GLOSSARY.md`. Use its terms. Done when every name in the change matches the glossary, or the glossary is updated first.
2. **Decisions.** Before the spec, write `docs/adr/NNNN-slug.md` (next unused number, above the removed ones in [`docs/adr/README.md`](docs/adr/README.md)) only when all three hold: hard to reverse (changing your mind later costs real effort), surprising without context (a later reader will ask why), and a real trade-off (genuine alternatives, with a reason for this one). The file has a title and states the context, the choice, and why. Done when all three hold and the new ADR does that, or when any one is missing and this change adds no ADR.
3. **Spec.** Specs for the Code list are written. Update the matching file in `docs/spec/`, including `## Seams` and its case file, when the change alters seam behavior. That includes a change that is not the Code item named under **Next**.
4. **Slice.** Implement the Code item named under **Next** on main in [`docs/STATUS.md`](docs/STATUS.md). The landing commit changes **Next** from that item to the immediately following Code item. An item is done when a merged landing commit moved **Next** past it. An abandoned pull request leaves **Next** on main unchanged. A second branch that changes the same **Next** line conflicts, and an open pull request that already changes it means that item is taken. Run every new test for the behaviors that item's seams assign to it, and include each failing output in the pull request. The slice does not start the next item. pstack's TDD flow is used as it is. [`.cursor/rules/tdd.mdc`](.cursor/rules/tdd.mdc) does not replace it.
5. **Check.** This gate is a Code-item slice. Done when the project check in [`tests/README.md`](tests/README.md) passes. A pass with no tests is not done, as that file states. The pull request includes each new test's failing output and the passing project check, and it quotes each new assertion beside the spec sentence or case it pins. The slice includes every seam case that names that Code item. Any change that alters seam behavior or an expected literal, including one that is not the Code item under **Next**, updates the spec or its case file in that pull request, quotes each changed assertion beside the spec sentence or case, and includes the failing output of each changed test. Calling that behavior ordinary does not skip this evidence. A change carries no seam-test output only when it alters no seam behavior and no expected literal. A change to a function that [`verify-shown-screen`](.agents/skills/verify-shown-screen/SKILL.md) covers, or a new way to send, show, or drop a screen, also runs that skill. When the modeled behavior changes, the same pull request updates the model.
6. **PR.** Open the PR, then run [`review-loop`](.agents/skills/review-loop/SKILL.md) on it. Stop for merge, a real chain, a real Signal account, the phone check, or a choice the specs and existing ADRs do not already say. That choice gets an ADR first. A Code item whose behavior those specs and ADRs already state is ordinary, including recovered fiat, the payout batch, the custody-reserve payout, lock, a loss close paid from the inventory wallet, and the Electrum send. Ordinary does not skip the seam-test evidence.

## Cursor Cloud

Default execution environment. GitHub (`bitcoinbuddyhq/bitcoin-buddy-core`) is the remote — not a runtime. Cursor's GitHub app must be installed on it. The bot still runs on P2's phone.

- Branch, implement, and open a GitHub PR. Never push to `main`, including a force-push, and including when asked.
- Commits are `bitcoinbuddyhq <bitcoinbuddyhq@proton.me>`. Never the Cursor display name. Cloud `install`/`start` run `scripts/apply-git-identity.sh`.
- Secrets live in Cloud Agent Secrets or committed templates. Never commit `.env`, tokens, live phone numbers, or live paths.
- Device / Termux verification is local-only. Hand off Cloud → Local for that; Local → Cloud (`/in-cloud`) for unattended work.
- [`.cursor/environment.json`](.cursor/environment.json) installs the Rust toolchain on Cloud. The project check is the cargo command in [`tests/README.md`](tests/README.md).

Repo: https://github.com/bitcoinbuddyhq/bitcoin-buddy-core

## Claude Code

`.claude/settings.json` holds the hooks, and `attribution` set to empty strings so Claude Code adds no commit trailer or PR line. On `SessionStart` and `SubagentStart` they run [`scripts/claude-cursor-rules.sh`](scripts/claude-cursor-rules.sh), which gives Claude the rules in `.cursor/rules/`. That script needs `jq` on the machine running Claude Code. Without it, the hook tells Claude to read the rule files itself. After changing the hook, run [`scripts/test-claude-cursor-rules.sh`](scripts/test-claude-cursor-rules.sh). Personal settings, such as plugin marketplaces, enabled plugins, and model choices, go in `.claude/settings.local.json`, which is ignored.

A checkout with an untracked `.claude/settings.json` must move it aside before pulling, or git refuses the checkout:

```sh
mv -n .claude/settings.json .claude/settings.local.json
git pull
```

If `.claude/settings.local.json` already exists, `mv -n` leaves both files. Merge them by hand, then delete `.claude/settings.json`.

## Guardrails

- Work from this repo. Open `docs/inputs` only when the user explicitly asks for it.
- Use seeded and fixture data. Commit config templates only — no live phone numbers, tokens, or live paths. Seeded fixture numbers are fine.
- Ask before destructive git (`reset --hard`, `clean`, force-push, rebase of shared history).
- Until Code item `publish-binary` lands, no database or backup needs to survive a new build. A schema or lot-event change edits the schema and the decoder, and adds no migration or fallback for an earlier build's rows.

## Commit messages

```
What changed, in one sentence. [vX.Y.Z] (#N)

Why, in one sentence. Optional.
```

The subject is one sentence, then the version suffix, then the PR. GitHub's squash merge adds ` (#N)` on `main`; a branch commit ends at the version suffix. The body is absent or one line. No headings, lists, or tables: detail and test evidence go in the PR description. No trailers: no `Co-authored-by`, `Signed-off-by`, or "Generated with" line, whatever a tool's default. The `commit-msg` hook and CI reject a message that breaks this. [`.gitmessage`](.gitmessage) is the editor template.

End every subject with `[vX.Y.Z]` from `Cargo.toml`, and with `[vX.Y.Z schema N]` once a schema version exists. The app version lives in `Cargo.toml` only. On a branch, the git hooks set that patch to one above the newer of `origin/main` and `main`, copy it into the package's `Cargo.lock` entry, and rewrite the subject suffix to match. A rebase does not. When `main` later lands the same patch, the next commit sets the following one. A commit on `main` does not. Do not hand-edit the version. The PR title uses the version in `Cargo.toml`.
