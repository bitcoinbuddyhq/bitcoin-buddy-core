#!/bin/sh
# The commands of the review loop. SKILL.md says when to run each. Run them in a checkout of the pull request's branch.
#   review.sh wait PR       wait until CodeRabbit finishes with the PR's last commit
#   review.sh request PR    ask CodeRabbit for a review it skipped, and wait for it
#   review.sh findings PR   CodeRabbit's findings with no row in the settled table
#   review.sh models PR     one round of Codex and Grok on the PR's whole diff
#   review.sh settle PR ID SEVERITY fixed|noted|dismissed|asked NOTE   record what became of a finding
#   review.sh settled PR    the settled table
# Exit 3: CodeRabbit's format changed. Exit 4: it did not review the commit. Exit 5: the wait ran out.
set -eu

usage() {
	sed -n '2,9s/^# \{0,1\}//p' "$0" >&2
	exit 2
}
die() {
	code=$1
	shift
	printf '%s\n' "$*" >&2
	exit "$code"
}

[ $# -ge 2 ] || usage
command=$1 pr=$2
shift 2
case "$pr" in '' | *[!0-9]*) usage ;; esac

skill=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
root=$(git rev-parse --show-toplevel)
cd "$root"
dir=$root/var/review-loop/$pr
settled=$dir/settled.tsv
mkdir -p "$dir"
touch "$settled"

pr_head() { gh pr view "$pr" --json headRefOid --jq .headRefOid; }

# CodeRabbit's latest check run on commit $1: id, status, conclusion, and result, with tabs between.
check_run() {
	gh api "repos/{owner}/{repo}/commits/$1/check-runs?check_name=CodeRabbit" --jq '
		.check_runs | max_by(.id) // empty
		| [.id, .status, .conclusion // "none", (.output.summary // .output.title // "" | split("\n")[0])] | @tsv'
}

# Wait for a finished run other than $1. A push during the wait moves it to the new commit.
wait_for_run() {
	end=$(($(date +%s) + ${WAIT_MINUTES:-40} * 60))
	while [ "$(date +%s)" -lt "$end" ]; do
		if sha=$(pr_head) && run=$(check_run "$sha") && [ -n "$run" ]; then
			id=$(printf '%s' "$run" | cut -f1)
			if [ "$id" != "$1" ] && [ "$(printf '%s' "$run" | cut -f2)" = completed ]; then
				result="$(printf '%s' "$sha" | cut -c1-7) $(printf '%s' "$run" | cut -f4)"
				[ "$(printf '%s' "$run" | cut -f3)" = success ] || die 4 "not reviewed: $result"
				printf 'reviewed: %s\n' "$result"
				return
			fi
		fi
		sleep 30
	done
	die 5 "CodeRabbit did not finish in ${WAIT_MINUTES:-40} minutes. Read its last comment on the pull request."
}

request() {
	before=$(check_run "$(pr_head)" | cut -f1)
	gh pr comment "$pr" --body '@coderabbitai review'
	wait_for_run "${before:-none}"
}

findings() {
	tmp=$(mktemp -d)
	trap 'rm -rf "$tmp"' EXIT
	gh api "repos/{owner}/{repo}/pulls/$pr/reviews" --paginate >"$tmp/reviews"
	# shellcheck disable=SC2016
	gh api graphql --paginate -F owner='{owner}' -F repo='{repo}' -F pr="$pr" -f query='
		query($owner: String!, $repo: String!, $pr: Int!, $endCursor: String) {
			repository(owner: $owner, name: $repo) { pullRequest(number: $pr) {
				reviewThreads(first: 100, after: $endCursor) {
					pageInfo { hasNextPage endCursor }
					nodes { isResolved path line originalLine
						comments(first: 1) { nodes { databaseId body author { login } originalCommit { oid } } } } } } } }' >"$tmp/threads"
	jq -nr --slurpfile reviews "$tmp/reviews" --slurpfile threads "$tmp/threads" --rawfile settled "$settled" \
		-f "$skill/findings.jq" >"$tmp/out" || die 3 "CodeRabbit's format changed. Read its reviews on the pull request by hand, and fix findings.jq."
	cat "$tmp/out"
}

# The runner of the installed pstack, which starts another vendor's CLI read-only and writes a receipt.
pstack_skills() {
	list=${CLAUDE_CONFIG_DIR:-$HOME/.claude}/plugins/installed_plugins.json
	path=$(jq -r '[.plugins | to_entries[] | select(.key | startswith("pstack@")) | .value[].installPath] | last // empty' "$list" 2>/dev/null) || path=
	[ -x "$path/skills/poteto-mode/scripts/runner/pstack-runner" ] || die 1 "pstack is not installed, so Codex and Grok cannot run."
	printf '%s/skills/poteto-mode' "$path"
}

models() {
	poteto=$(pstack_skills)
	[ "$(git rev-parse HEAD)" = "$(pr_head)" ] || die 1 "This checkout is not at the pull request's last commit."
	[ -z "$(git status --porcelain)" ] || die 1 "This checkout has uncommitted changes."
	base=$(gh pr view "$pr" --json baseRefName --jq .baseRefName)
	git fetch -q origin "$base"

	n=1
	while [ -e "$dir/round-$n" ]; do n=$((n + 1)); done
	out=$dir/round-$n
	mkdir "$out"
	git diff "origin/$base...HEAD" -- . ':!docs/inputs' >"$out/diff.patch"
	gh pr view "$pr" --json title,body --jq '"# " + .title + "\n\n" + .body' >"$out/pull-request.md"
	cp "$settled" "$out/settled.tsv"
	{
		printf 'Read %s/worker.md before anything else.\n\n' "$poteto"
		cat "$skill/brief.md"
		printf '\nThe files for this review are in `%s`.\n' "${out#"$root"/}"
	} >"$out/prompt.md"

	lane codex gpt-6.2-sol xhigh &
	codex=$!
	lane cursor grok-4.7-xhigh default &
	cursor=$!
	failed=0
	wait "$codex" || failed=1
	wait "$cursor" || failed=1
	[ "$(git rev-parse HEAD)" = "$(pr_head)" ] || echo "MOVED   the pull request has a newer commit than the one they read"
	return "$failed"
}

# One read-only reviewer: provider, model, effort.
lane() {
	if "$poteto/scripts/runner/pstack-runner" --parent claude --provider "$1" --model "$2" --effort "$3" --mode read-only \
		--prompt "$out/prompt.md" --cwd "$root" --output "$out/$1.md" --receipt "$out/$1.json" >"$out/$1.log" 2>&1 &&
		[ "$(jq -r .status "$out/$1.json")" = complete ] && [ -s "$out/$1.md" ]; then
		printf 'ok      %s: %s\n' "$2" "${out#"$root"/}/$1.md"
	else
		printf 'DROPPED %s: %s\n' "$2" "$(jq -r '"\(.status) \(.error.message // "")"' "$out/$1.json" 2>/dev/null || tail -n 1 "$out/$1.log")"
		return 1
	fi
}

settle() {
	[ $# -eq 4 ] || usage
	case "$3" in fixed | noted | dismissed | asked) ;; *) usage ;; esac
	new=$(mktemp)
	awk -F '\t' -v id="$1" '$1 != id' "$settled" >"$new"
	printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$(printf '%s' "$4" | tr '\t\n' '  ')" >>"$new"
	mv "$new" "$settled"
}

case "$command" in
wait) wait_for_run none ;;
request) request ;;
findings) findings ;;
models) models ;;
settle) settle "$@" ;;
settled) cat "$settled" ;;
*) usage ;;
esac
