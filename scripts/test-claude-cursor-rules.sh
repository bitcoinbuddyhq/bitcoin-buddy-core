#!/bin/sh
# Hand-run check for scripts/claude-cursor-rules.sh. Needs jq. Run it after changing the hook.
set -u

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
hook=$root/scripts/claude-cursor-rules.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0

pass() { printf 'ok   %s\n' "$1"; }
fail() { printf 'FAIL %s\n' "$1"; failed=1; }

# run DIR EVENT: run the hook for a project dir, output in $tmp/out.
run() { CLAUDE_PROJECT_DIR=$1 "$hook" "$2" </dev/null >"$tmp/out" 2>"$tmp/err"; }

# expect NAME EVENT TEXT: a valid envelope for EVENT, at most 9,000 bytes, context containing TEXT.
expect() {
	if jq -e --arg e "$2" '.hookSpecificOutput.hookEventName == $e and (.hookSpecificOutput.additionalContext | type == "string")' "$tmp/out" >/dev/null 2>&1 &&
		[ "$(wc -c <"$tmp/out")" -le 9000 ] &&
		jq -r .hookSpecificOutput.additionalContext "$tmp/out" | grep -qF -- "$3"; then
		pass "$1"
	else
		fail "$1"
	fi
}

rules() { mkdir -p "$tmp/$1/.cursor/rules" && printf '%s' "$tmp/$1/.cursor/rules"; }

# The repo's own rules go in whole, for both events.
want=$(ls "$root"/.cursor/rules/*.mdc | wc -l | tr -d ' ')
for event in SessionStart SubagentStart; do
	run "$root" "$event"
	expect "repo rules, $event" "$event" '===== .cursor/rules/'
	got=$(jq -r .hookSpecificOutput.additionalContext "$tmp/out" 2>/dev/null | grep -c '^===== ')
	[ "$got" = "$want" ] && pass "all $want repo rules inline, $event" || fail "all $want repo rules inline, $event (got $got)"
done

# Without jq, Claude is told to read the files.
bin=$tmp/bin
mkdir -p "$bin"
for t in sh dirname ls cat awk grep sed wc tr; do ln -s "$(command -v "$t")" "$bin/$t"; done
env -i PATH="$bin" CLAUDE_PROJECT_DIR="$root" "$bin/sh" "$hook" SubagentStart </dev/null >"$tmp/out" 2>"$tmp/err"
expect "no jq" SubagentStart 'Read every .mdc file in .cursor/rules/'

# No rules, no output.
mkdir -p "$tmp/empty"
if run "$tmp/empty" SessionStart && [ ! -s "$tmp/out" ]; then pass "no rules"; else fail "no rules"; fi

# Too long: path-scoped rules are listed first.
d=$(rules scoped)
printf -- '---\nalwaysApply: true\n---\n# Short rule\n' >"$d/short.mdc"
{ printf -- '---\nglobs: "**/*.rs"\nalwaysApply: false\n---\n'; yes 'Path-scoped guidance that takes up room.' | head -n 250; } >"$d/scoped.mdc"
run "$tmp/scoped" SessionStart
expect "always-on rule stays inline" SessionStart '# Short rule'
expect "path-scoped rule listed" SessionStart '- .cursor/rules/scoped.mdc (globs: "**/*.rs")'

# Still too long: every rule is listed.
d=$(rules big)
{ printf -- '---\nalwaysApply: true\n---\n'; yes 'Always-on guidance that takes up room.' | head -n 300; } >"$d/big.mdc"
run "$tmp/big" SessionStart
expect "big always-on rule listed" SessionStart '- .cursor/rules/big.mdc'

# Too many to list: point at the directory.
d=$(rules many)
i=0
while [ "$i" -lt 400 ]; do
	printf -- '---\nalwaysApply: true\n---\n# Rule %s\n' "$i" >"$d/rule-$i.mdc"
	i=$((i + 1))
done
run "$tmp/many" SessionStart
expect "400 rules" SessionStart 'Read every .mdc file in .cursor/rules/'

# The limit counts JSON escaping, not just the text.
d=$(rules quotes)
yes '""""' | head -n 1500 >"$d/quotes.mdc"
run "$tmp/quotes" SessionStart
expect "escaping counted" SessionStart '- .cursor/rules/quotes.mdc'

exit "$failed"
