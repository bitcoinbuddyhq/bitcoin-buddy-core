# Shared by the pre-commit and commit-msg hooks.
# The package patch becomes one above the newer of origin/main and main.
# A version already at or above that is left alone.

package_version_from_file() {
	awk '
		/^\[package\]/ { in_pkg = 1; next }
		/^\[/ { in_pkg = 0 }
		in_pkg && /^version[[:space:]]*=/ {
			if (match($0, /"[0-9]+\.[0-9]+\.[0-9]+"/)) {
				print substr($0, RSTART + 1, RLENGTH - 2)
				found = 1
				exit
			}
		}
		END { if (!found) exit 1 }
	' "$1"
}

bump_patch() {
	awk -v v="$1" 'BEGIN {
		split(v, P, ".")
		printf "%d.%d.%d\n", P[1], P[2], P[3] + 1
	}'
}

max_version() {
	awk -v a="$1" -v b="$2" 'BEGIN {
		split(a, A, ".")
		split(b, B, ".")
		for (i = 1; i <= 3; i++) {
			if (A[i] + 0 > B[i] + 0) { print a; exit }
			if (A[i] + 0 < B[i] + 0) { print b; exit }
		}
		print a
	}'
}

version_lt() {
	awk -v a="$1" -v b="$2" 'BEGIN {
		split(a, A, ".")
		split(b, B, ".")
		for (i = 1; i <= 3; i++) {
			if (A[i] + 0 < B[i] + 0) exit 0
			if (A[i] + 0 > B[i] + 0) exit 1
		}
		exit 1
	}'
}

on_feature_branch() {
	branch=$(git symbolic-ref --quiet --short HEAD || true)
	[ -n "$branch" ] || return 1
	case "$branch" in
	main|master) return 1 ;;
	esac
	git_dir=$(git rev-parse --absolute-git-dir)
	[ -d "$git_dir/rebase-merge" ] && return 1
	[ -d "$git_dir/rebase-apply" ] && return 1
	[ -d "$git_dir/sequencer" ] && return 1
	[ -f "$git_dir/CHERRY_PICK_HEAD" ] && return 1
	[ -f "$git_dir/MERGE_HEAD" ] && return 1
	[ -f "$git_dir/REVERT_HEAD" ] && return 1
	[ -f "$git_dir/BISECT_LOG" ] && return 1
	return 0
}

highest_base_version() {
	best=
	dir=$(mktemp -d) || return 1
	for ref in origin/main main; do
		if ! git rev-parse --verify --quiet "$ref^{commit}" >/dev/null; then
			continue
		fi
		if ! git show "$ref:Cargo.toml" >"$dir/Cargo.toml" 2>/dev/null; then
			continue
		fi
		v=$(package_version_from_file "$dir/Cargo.toml") || v=
		if [ -z "$v" ]; then
			continue
		fi
		if [ -z "$best" ]; then
			best=$v
		else
			best=$(max_version "$best" "$v")
		fi
	done
	rm -rf "$dir"
	[ -n "$best" ] || return 1
	printf '%s\n' "$best"
}

next_patch_above_main() {
	base=$(highest_base_version) || return 1
	bump_patch "$base"
}

rewrite_package_version() {
	src=$1
	dst=$2
	new=$3
	awk -v new="$new" '
		/^\[package\]/ { in_pkg = 1 }
		/^\[/ && $0 !~ /^\[package\]/ { in_pkg = 0 }
		in_pkg && !done && /^version[[:space:]]*=/ {
			if (sub(/"[0-9]+\.[0-9]+\.[0-9]+"/, "\"" new "\""))
				done = 1
		}
		{ print }
		END { exit done ? 0 : 1 }
	' "$src" >"$dst"
}

package_name_from_file() {
	awk '
		/^\[package\]/ { in_pkg = 1; next }
		/^\[/ { in_pkg = 0 }
		in_pkg && /^name[[:space:]]*=/ {
			if (match($0, /"[^"]+"/)) {
				print substr($0, RSTART + 1, RLENGTH - 2)
				found = 1
				exit
			}
		}
		END { if (!found) exit 1 }
	' "$1"
}

# Cargo.lock repeats the package version; a --locked build fails when it lags.
rewrite_lock_version() {
	src=$1
	dst=$2
	pkg=$3
	new=$4
	awk -v pkg="$pkg" -v new="$new" '
		/^\[\[package\]\]/ { in_pkg = 0 }
		$0 == "name = \"" pkg "\"" { in_pkg = 1 }
		in_pkg && !done && /^version = / {
			if (sub(/"[0-9]+\.[0-9]+\.[0-9]+"/, "\"" new "\""))
				done = 1
		}
		{ print }
		END { exit done ? 0 : 1 }
	' "$src" >"$dst"
}

rewrite_subject_file() {
	file=$1
	ver=$2
	dir=$(mktemp -d) || return 1
	awk -v ver="$ver" '
		NR == 1 {
			line = $0
			if (match(line, /\[v[0-9]+\.[0-9]+\.[0-9]+ schema [0-9]+\]$/)) {
				suffix = substr(line, RSTART)
				schema = suffix
				sub(/^\[v[0-9]+\.[0-9]+\.[0-9]+ schema /, "", schema)
				sub(/\]$/, "", schema)
				rest = substr(line, 1, RSTART - 1)
				print rest "[v" ver " schema " schema "]"
			} else if (match(line, /\[v[0-9]+\.[0-9]+\.[0-9]+\]$/)) {
				rest = substr(line, 1, RSTART - 1)
				print rest "[v" ver "]"
			} else {
				print line " [v" ver "]"
			}
			next
		}
		{ print }
	' "$file" >"$dir/msg"
	cat "$dir/msg" >"$file"
	rm -rf "$dir"
}
