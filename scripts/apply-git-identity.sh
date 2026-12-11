#!/bin/sh
# Point this clone at bitcoinbuddyhq. Idempotent. Safe on a developer machine:
# changes the global config only when its identity is Cursor's. An unset one stays unset.
set -eu

ROOT=$(git rev-parse --show-toplevel)
IDENTITY="$ROOT/scripts/git-identity.gitconfig"
NAME=bitcoinbuddyhq
EMAIL=bitcoinbuddyhq@proton.me

git config --local include.path "$IDENTITY"
git config --local user.name "$NAME"
git config --local user.email "$EMAIL"
# A clone with its own signing key keeps signing. One without, such as Cursor Cloud, does not sign.
if [ -z "$(git config --local --get user.signingkey || true)" ]; then
	git config --local user.signingkey ""
	git config --local commit.gpgSign false
	git config --local tag.gpgSign false
fi
git config --local core.hooksPath .githooks
git config --local commit.template "$ROOT/.gitmessage"

overwrite_cursor_global() {
	global_name=$(git config --global --get user.name || true)
	global_email=$(git config --global --get user.email || true)
	case "$global_name" in
	"Cursor Agent" | "cursoragent")
		git config --global user.name "$NAME"
		git config --global user.email "$EMAIL"
		git config --global commit.gpgSign false || true
		git config --global --unset-all user.signingkey 2>/dev/null || true
		return
		;;
	esac
	case "$global_email" in
	*@users.noreply.cursor.com)
		git config --global user.name "$NAME"
		git config --global user.email "$EMAIL"
		git config --global commit.gpgSign false || true
		git config --global --unset-all user.signingkey 2>/dev/null || true
		;;
	esac
}

overwrite_cursor_global
