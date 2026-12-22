---
name: review-loop
description: Take an open pull request through up to three rounds of review by Codex, Grok, and Gemini, where Claude settles each finding with them before it fixes anything, and then through CodeRabbit. Fixes the critical and major findings, and notes the rest in ISSUE.md. Use right after a pull request opens, for "/review-loop 15", "run the review loop", or "address the CodeRabbit comments".
---

# Review loop

Work in a checkout of the pull request's branch, with no uncommitted changes. If another session is at work on that branch, stop and say so. Run the loop only on a pull request whose branch is in this repository and whose author the operator trusts. Before each push, make the pull request's title end with the version in `Cargo.toml`, which the commit hook may have changed. CI reads the title only when a commit is pushed.

```sh
.agents/skills/review-loop/review.sh <command> <PR>
```

| Command | What it does |
|---|---|
| `models` | Starts a round. Codex `gpt-6.3-astra` at high, Cursor `grok-4.7-xhigh` when it is on, and Antigravity `gemini-4-neon` at high review the whole diff, read-only. The reports are in `var/review-loop/<PR>/round-<n>/` |
| `settle` | Records a verdict, or changes it: `settle <PR> <id> <severity> fix\|fixed\|noted\|dismissed\|asked "<why>"` |
| `discuss` | Sends the round's verdicts to every reviewer, once every finding has one, and prints each one they do not agree with |
| `coderabbit` | Waits for CodeRabbit's review of the last commit, and asks for it, once, if CodeRabbit skipped the commit |
| `findings` | Prints CodeRabbit's findings that have no final verdict, worst first |
| `settled` | Prints every verdict |

Grok is off for now, so `models` and `discuss` start only Codex and Gemini, and do not need `cursor-agent`. `reviewers` in [`review.sh`](review.sh) is the list. Grok did not fail, so do not name it as a reviewer that did not answer.

Run `models`, `discuss`, and `coderabbit` in the background. Do not change the checkout while `models` or `discuss` runs, because the reviewers read it.

It needs `gh`, `jq`, pstack, `codex`, `cursor-agent`, and `agy`. Where one is missing, as on Cursor Cloud, run the step that works and say in the pull request which did not run.

## 1. Codex, Grok, and Gemini, up to three rounds

1. Run `models`, and read every report.
2. Give each finding a verdict, as [Verdicts](#verdicts) says. Its id is the reviewer, the round, and its place in the report, such as `grok-1-2`.
3. Run `discuss`. Where a reviewer disagrees, check what it says against the code. Change the verdict if it is right. If it is not, put your answer to it in the reason. Then run `discuss` again, until it prints `aligned`.
4. Fix every `fix`, push once, and settle each one as `fixed` with the commit. That ends the round.
5. If the round fixed anything, start the next one. After a round with nothing to fix, or after the third, go on to CodeRabbit.

Change a verdict for evidence, not to end the discussion. After three exchanges, settle what is still open as `asked`, with each view in the reason, and go on.

A `DROPPED` reviewer failed twice. Go on with the others, and name it in the pull request comment and in the report. Never replace it with another model. On exit 7, pull, and start the round again.

## 2. CodeRabbit, once

CodeRabbit allows a limited number of reviews, so ask for one only here, after the rounds end.

1. Run `coderabbit`. On exit 4 or 5 it may have no reviews left: report what it printed, and do not ask again.
2. Run `findings`, and give each one a verdict.
3. If one needs a fix, fix them all, push once, and start again from item 1, at most twice. Otherwise finish.

## 3. Finish

1. Add the `noted` findings to [`ISSUE.md`](../../../ISSUE.md), as its Review notes section says, in one commit. Push it. It needs no new review.
2. Reply on each CodeRabbit thread, id `t...`, with its verdict and the commit, and resolve it.
3. Comment on the pull request with every verdict and its reason. Start the comment with each reviewer that failed or did not answer, CodeRabbit included: which step or round, and the reason it printed. If none did, say that all of them answered.
4. Report what was fixed, what was noted, what waits for the user, where the reviewers did not agree, and any reviewer that did not run.

Do not merge.

## Verdicts

A finding is a claim, and so is its severity. Read the code, and reproduce a critical or major one before you act on it. Judge the severity by the scale in [`review.md`](review.md), whatever the reviewer called it.

| What you find | Verdict |
|---|---|
| Real, and critical or major. Fix it as the Check step in [`AGENTS.md`](../../../AGENTS.md) says | `fix`, then `fixed` once it is pushed |
| Real, and critical or major, and the fix needs a choice the specs and ADRs do not state, or a change larger than this pull request. Put it to the user when the loop ends, with the options | `asked` |
| Real, and minor or less. Leave the code, unless the next commit rewrites those lines for another reason. Then it is a `fix`, because a note would be wrong at once | `noted` |
| Not real, or the same cause as another finding | `dismissed` |

`findings` exits 3 when CodeRabbit's format changed. Read the reviews on the pull request by hand, then fix [`findings.jq`](findings.jq).
