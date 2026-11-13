#!/bin/sh
# Claude Code hook: put .cursor/rules/*.mdc into context. $1 is SessionStart or SubagentStart.
set -eu

event=${1:-SessionStart}
root=${CLAUDE_PROJECT_DIR:-$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)}
# Claude Code swaps hook output over 10,000 characters for a 2 KB preview.
limit=9000

# No rules, nothing to add.
ls "$root"/.cursor/rules/*.mdc >/dev/null 2>&1 || exit 0

if ! command -v jq >/dev/null 2>&1; then
	printf '{"hookSpecificOutput":{"hookEventName":"%s","additionalContext":"%s"}}\n' "$event" \
		'jq is not installed, so the project rules were not loaded. Read every .mdc file in .cursor/rules/ before acting, and tell the user to install jq.'
	exit 0
fi

header='Project rules from .cursor/rules (Cursor format). A rule whose frontmatter has globs applies only to files matching them; the rest always apply.'

frontmatter() {
	awk 'NR == 1 && /^---$/ { f = 1; next } f && /^---$/ { exit } f' "$1"
}

# all: inline every rule. always: inline alwaysApply rules, list the rest.
# none: list every rule. brief: point at the directory.
text() {
	printf '%s\n' "$header"
	if [ "$1" = brief ]; then
		printf '\nThe rules are too long to include or list here. Read every .mdc file in .cursor/rules/ before acting.\n'
		return
	fi
	listed=
	for f in "$root"/.cursor/rules/*.mdc; do
		rel=${f#"$root"/}
		if [ "$1" = all ] || { [ "$1" = always ] && frontmatter "$f" | grep -q '^alwaysApply:[[:space:]]*true'; }; then
			printf '\n===== %s =====\n' "$rel"
			cat "$f"
		else
			globs=$(frontmatter "$f" | sed -n 's/^globs:[[:space:]]*//p')
			listed="$listed- $rel${globs:+ (globs: $globs)}
"
		fi
	done
	if [ -n "$listed" ]; then
		printf '\nThese rules are too long to include here. Read each one before acting on the files it covers:\n%s' "$listed"
	fi
}

emit() {
	jq -n --arg event "$event" --arg text "$1" \
		'{hookSpecificOutput: {hookEventName: $event, additionalContext: $text}}'
}

# JSON escaping makes the output longer than the text, so measure the output.
for mode in all always none brief; do
	json=$(emit "$(text "$mode")")
	[ "$(printf '%s' "$json" | wc -c | tr -d ' ')" -gt "$limit" ] || break
done
printf '%s\n' "$json"
