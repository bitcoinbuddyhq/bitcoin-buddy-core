# Shared by the commit-msg hook and scripts/ci-pr-guards.sh.
# The commit message template is in AGENTS.md "Commit messages".

# message_text FILE: the message as git keeps it. Drops comment lines, everything
# from a scissors line on, and trailing blank lines.
message_text() {
	awk '
		/^# -+ >8 -+$/ { exit }
		/^#/ { next }
		{ line[++n] = $0 }
		END {
			while (n > 0 && line[n] ~ /^[[:space:]]*$/) n--
			for (i = 1; i <= n; i++) print line[i]
		}
	' "$1"
}

# message_problems FILE MODE: print one line per way the message breaks the template.
# MODE is branch (subject ends at the version suffix) or main (then " (#N)").
message_problems() {
	text=$(message_text "$1")
	subject=$(printf '%s\n' "$text" | sed -n 1p)
	case "$2" in
	main) suffix='\[v[0-9]+\.[0-9]+\.[0-9]+( schema [0-9]+)?\] \(#[0-9]+\)$' ;;
	*) suffix='\[v[0-9]+\.[0-9]+\.[0-9]+( schema [0-9]+)?\]$' ;;
	esac
	if ! printf '%s\n' "$subject" | grep -Eq "$suffix"; then
		echo "subject does not end with the version suffix${2:+ ($2 form)}: $subject"
	fi
	if [ -n "$(printf '%s\n' "$text" | sed -n 2p)" ]; then
		echo "line 2 is not blank"
	fi
	body=$(printf '%s\n' "$text" | sed -n '3,$p' | grep -c . || true)
	if [ "$body" -gt 1 ]; then
		echo "body has $body lines; at most one is allowed"
	fi
	if printf '%s\n' "$text" | grep -Eq '^[A-Za-z][A-Za-z-]*: .*<[^>]*@[^>]*>$|Generated with \[?Claude Code'; then
		echo "message has a trailer"
	fi
	if printf '%s\n' "$text" | grep -Eq '(^|[^[:alnum:]_])(F[Ss])([^[:alnum:]_]|$)|[Ff]riend[ -]?[Ss]at'; then
		echo "message names the old project name"
	fi
}
