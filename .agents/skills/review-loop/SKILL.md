---
name: review-loop
description: Take an open pull request through CodeRabbit, then Codex and Grok, until a round brings no new critical or major finding. Fixes the critical and major ones, and notes the rest in ISSUE.md. Use right after a pull request opens, for "/review-loop 15", "run the review loop", or "address the CodeRabbit comments".
---

# Review loop

Work in a checkout of the pull request's branch, with no uncommitted changes. If another session is at work on that branch, stop and say so.

```sh
.agents/skills/review-loop/review.sh <command> <PR>
```

| Command | What it does |
|---|---|
| `wait` | Waits until CodeRabbit finishes with the last commit. Run it in the background |
| `request` | Asks for a review that CodeRabbit skipped, with the comment `@coderabbitai review`, and waits. Run it in the background |
| `findings` | Prints CodeRabbit's open findings that have no row in the settled table, worst first |
| `models` | Runs Codex `gpt-6.2-sol` at xhigh and Cursor `grok-4.7-xhigh` on the whole diff, read-only. Run it in the background. The reports are in `var/review-loop/<PR>/round-<n>/` |
| `settle` | Records a finding: `settle <PR> <id> <severity> fixed\|noted\|dismissed\|asked "<why>"`. Make up the id of a Codex or Grok finding, such as `codex-1-2` for round 1, finding 2 |
| `settled` | Prints the settled table |

It needs `gh`, `jq`, pstack, `codex`, and `cursor-agent`. Where one is missing, as on Cursor Cloud, run the step that works and say in the pull request which did not run.

## 1. CodeRabbit

1. Run `wait`. On exit 4, CodeRabbit skipped the commit: run `request` once. If that fails too, stop and report what it printed.
2. Run `findings`, and [settle](#settle-a-finding) each one.
3. If you fixed any, push once with every fix, and repeat this step. Otherwise go on to Codex and Grok.

## 2. Codex and Grok

1. Run `models`. A `DROPPED` reviewer gets one more run. If it drops again, go on with the other, and say so in the report. Never replace it with another model. On `MOVED`, pull, and settle the findings against the new code.
2. Read both reports, and settle each finding.
3. If you fixed any, push once with every fix, and repeat this step. Otherwise finish. CodeRabbit reads these fixes in step 3.

## 3. Finish

1. Add the `noted` findings to [`ISSUE.md`](../../../ISSUE.md), as its Review notes section says, in one commit. Push it.
2. Run step 1 again on that commit. A minor finding that is new here goes in the report and not in `ISSUE.md`, so that the loop ends.
3. Comment on the pull request with the settled table: each finding, its verdict, and why.
4. Report what was fixed, what was noted, what waits for the user, and any reviewer that did not run.

Do not merge.

## Settle a finding

A finding is a claim, and so is its severity. Read the code, and reproduce a critical or major one before you act on it.

| What you find | Do | Verdict |
|---|---|---|
| Real, and critical or major | Fix it, as the Check step in [`AGENTS.md`](../../../AGENTS.md) says, with each changed test's failing output | `fixed` |
| Real, and critical or major, and the fix needs a choice the specs and ADRs do not state, or a change larger than this pull request | Leave the code. Put it to the user when the loop ends, with the options | `asked` |
| Real, and minor or less | Leave the code | `noted` |
| Not real, or the same cause as a settled one | Leave the code | `dismissed` |

Judge the severity by the scale in [`brief.md`](brief.md), whatever the reviewer called it. A minor that you reproduce as a major is a major.

Reply on a CodeRabbit thread, id `t...`, with the verdict and the commit, and resolve it.

## When it stops

A step ends when a round brings no new finding that is real and critical or major. It also ends after three rounds: report what is still open, and ask.

`findings` exits 3 when CodeRabbit's format changed. Read the reviews on the pull request by hand, then fix [`findings.jq`](findings.jq).
