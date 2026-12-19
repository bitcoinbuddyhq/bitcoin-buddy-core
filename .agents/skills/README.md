# Project skills and guidelines

Cursor loads these from the repo, so they are available in Cloud Agents, where `~/.agents/skills/` is not.

| Skill / Rule | Source | Commit | License |
|--------------|--------|--------|---------|
| [`tdd/`](tdd/SKILL.md) | [mattpocock/skills](https://github.com/mattpocock/skills) `skills/engineering/tdd` | `5beb35b040e3de97e54fa9e386d7e42d15c295c2` | MIT ([`LICENSE-mattpocock-skills`](LICENSE-mattpocock-skills)) |
| [`domain-modeling/`](domain-modeling/SKILL.md) | [mattpocock/skills](https://github.com/mattpocock/skills) `skills/engineering/domain-modeling` | `5beb35b040e3de97e54fa9e386d7e42d15c295c2` | MIT ([`LICENSE-mattpocock-skills`](LICENSE-mattpocock-skills)) |
| [`codebase-design/`](codebase-design/SKILL.md) | [mattpocock/skills](https://github.com/mattpocock/skills) `skills/engineering/codebase-design` | `5beb35b040e3de97e54fa9e386d7e42d15c295c2` | MIT ([`LICENSE-mattpocock-skills`](LICENSE-mattpocock-skills)) |
| [`rust.mdc`](../../.cursor/rules/rust.mdc) + [`Cargo.toml`](../../Cargo.toml) `[workspace.lints]` | [microsoft/rust-guidelines](https://github.com/microsoft/rust-guidelines) ([Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)) | `19723b30aadf1854fef6a56c2da2395dc03255c1` | MIT ([`LICENSE-microsoft-rust-guidelines`](LICENSE-microsoft-rust-guidelines)) |

Project-specific overrides live in [`.cursor/rules/`](../../.cursor/rules/); where they and an upstream skill or guideline disagree, the project rule wins, except pstack's TDD flow, which is used as it is. [`rust.mdc`](../../.cursor/rules/rust.mdc) names the guidelines it adopts and the ones it leaves.

[`verify-bb/`](verify-bb/SKILL.md) is this repo's own skill, generated with pstack's `create-verification-skill`. It drives `bitcoin-buddy dev` as P2 and P1s and keeps proof in `var/verify-bb/`. `.claude/skills/verify-bb` links to it for Claude Code.

[`verify-shown-screen/`](verify-shown-screen/SKILL.md) is this repo's own skill too, generated with pstack's `create-formal-verification-skill`. It checks with TLA+ that BB acts on a digit only on the screen its sender was shown, and replays the model's runs on the real `Bb`. `.claude/skills/verify-shown-screen` links to it.

[`review-loop/`](review-loop/SKILL.md) is this repo's own skill. It takes an open pull request through Codex, Grok, and Gemini, then CodeRabbit, fixes the critical and major findings, and notes the rest in [`ISSUE.md`](../../ISSUE.md). `.claude/skills/review-loop` links to it.

`tdd/SKILL.md` refers to `code-review`; it is not vendored. [`tdd.mdc`](../../.cursor/rules/tdd.mdc) does not replace pstack's TDD flow.
