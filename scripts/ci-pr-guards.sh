#!/bin/sh
# CI guards for the commit conventions in AGENTS.md.
#   ci-pr-guards.sh pr BASE HEAD TITLE   a pull request: version, identity, template, title
#   ci-pr-guards.sh merged SHA           a commit on main: author and the main form of the template
# The rules and the identity come from BASE (or SHA's parent), so a change cannot loosen what judges it.
set -eu

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
failed=0
fail() {
	printf 'FAIL %s\n' "$1"
	failed=1
}

load_rules() {
	git show "$1:.githooks/version.sh" >"$dir/version.sh"
	git show "$1:.githooks/message.sh" >"$dir/message.sh"
	git show "$1:scripts/git-identity.gitconfig" >"$dir/identity"
	# shellcheck disable=SC1091
	. "$dir/version.sh"
	# shellcheck disable=SC1091
	. "$dir/message.sh"
	who="$(git config -f "$dir/identity" user.name) <$(git config -f "$dir/identity" user.email)>"
}

check_message() {
	git log -1 --format=%B "$1" >"$dir/msg"
	problems=$(message_problems "$dir/msg" "$2")
	[ -z "$problems" ] || fail "$1: $problems"
}

case "${1:-}" in
pr)
	base=$2 head=$3 title=$4
	load_rules "$base"
	git show "$base:Cargo.toml" >"$dir/base.toml"
	git show "$head:Cargo.toml" >"$dir/head.toml"
	base_ver=$(package_version_from_file "$dir/base.toml")
	head_ver=$(package_version_from_file "$dir/head.toml")
	version_lt "$base_ver" "$head_ver" || fail "Cargo.toml version $head_ver is not above main's $base_ver"
	printf '%s\n' "$title" >"$dir/title"
	problems=$(message_problems "$dir/title" branch)
	[ -z "$problems" ] || fail "PR title: $problems"
	case "$title" in
	*"[v$head_ver]" | *"[v$head_ver schema "*"]") ;;
	*) fail "PR title does not end with [v$head_ver]" ;;
	esac
	for c in $(git rev-list "$base..$head"); do
		got=$(git log -1 --format='%an <%ae>|%cn <%ce>' "$c")
		[ "$got" = "$who|$who" ] || fail "$c: author|committer is $got, not $who"
		check_message "$c" branch
	done
	;;
merged)
	sha=$2
	load_rules "$sha^"
	got=$(git log -1 --format='%an <%ae>' "$sha")
	[ "$got" = "$who" ] || fail "$sha: author is $got, not $who"
	check_message "$sha" main
	;;
*)
	echo "usage: $0 pr BASE HEAD TITLE | merged SHA" >&2
	exit 2
	;;
esac

[ "$failed" = 0 ] && echo "ok"
exit "$failed"
