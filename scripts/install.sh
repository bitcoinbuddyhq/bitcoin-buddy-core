#!/data/data/com.termux/files/usr/bin/bash
# Installs Bitcoin Buddy on P2's Android phone, in Termux, and starts it:
#   curl -fsSL https://raw.githubusercontent.com/bitcoinbuddyhq/bitcoin-buddy-core/main/scripts/install.sh | bash
# Run it again to upgrade or to finish an install that stopped. It keeps the Signal link and the database.
# Until BB is published as a binary, an upgrade may need a fresh ~/.bitcoin-buddy, since BB keeps no older schema.
# BB_REF=<branch or commit> installs that version in place of main.
set -euo pipefail

REPO=bitcoinbuddyhq/bitcoin-buddy-core
REF=${BB_REF:-main}
BOX=bitcoin-buddy # the Debian container, apart from any other Debian P2 has

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }
die() { printf '\n%s\n' "$*" >&2; exit 1; }

# The script itself arrives on stdin, so a question reads the terminal.
ask() { # ask <variable> <question>
  local answer
  read -r -p "$2 " answer </dev/tty || die 'No answer. Run the install in Termux.'
  printf -v "$1" '%s' "$answer"
}

in_debian() { proot-distro login "$BOX" -- "$@"; }

check_phone() {
  [ -n "${TERMUX_VERSION:-}" ] && [ -n "${PREFIX:-}" ] || die 'Run this in Termux, on the phone.'
  [ "$(uname -m)" = aarch64 ] || die "BB needs a 64-bit ARM phone. This one is $(uname -m)."
  # A run that goes on from an earlier one needs less.
  local need=4000000
  if command -v cargo >/dev/null; then need=1500000; fi
  [ "$(df -Pk "$HOME" | awk 'NR == 2 { print $4 }')" -ge "$need" ] || die "BB needs $((need / 1000000)) GB of free space to install."
}

p2_number() {
  local db=$HOME/.bitcoin-buddy/bitcoin-buddy.db
  [ ! -e "$db" ] || sqlite3 -readonly "$db" 'SELECT number FROM p2' 2>/dev/null
}

ask_p2() {
  local yes saved='' p2
  say 'Bitcoin Buddy is not ready for your own Signal account yet.'
  echo 'While it runs, any app on this phone can read and send messages on the linked account.'
  echo 'Use a phone and a Signal number that you keep for testing.'
  ask yes 'Continue? [y/N]'
  [[ $yes == [yY]* ]] || die 'Nothing was installed.'

  [ ! -x "$PREFIX/bin/bb" ] || saved=$(bb number)
  while :; do
    ask NUMBER "Your Signal number, with the country code${saved:+ [$saved]}:"
    NUMBER=${NUMBER//[ -]/}
    NUMBER=${NUMBER:-$saved}
    [[ $NUMBER == +91* && ! $NUMBER =~ ^\+91[0-9]{10}$ ]] && { echo 'A +91 number has 10 digits after +91.'; continue; }
    [[ $NUMBER =~ ^\+[1-9][0-9]{6,14}$ ]] && break
    echo 'That is not a Signal number. Example: +91 and 10 digits.'
  done
  # BB answers as P2 only the number in its database, and bb start checks that too.
  if command -v sqlite3 >/dev/null && p2=$(p2_number) && [[ -n $p2 && $NUMBER != "$p2" ]]; then
    die "BB on this phone keeps the friends and lots of $p2, and cannot move them to another number yet. To start again as $NUMBER, move ~/.bitcoin-buddy away first."
  fi
  while :; do
    ask NAME 'Your name, to label this phone in Signal, under Linked devices:'
    [[ -n $NAME && ${#NAME} -le 30 && ! $NAME =~ [[:cntrl:]] ]] && break
    echo 'Enter a name of 1 to 30 characters.'
  done
}

install_packages() {
  say 'Installing Termux packages'
  export DEBIAN_FRONTEND=noninteractive
  dpkg --configure -a # finishes a package install that Android stopped
  apt-get update -y
  apt-get -y -o Dpkg::Options::=--force-confold full-upgrade
  apt-get -y -o Dpkg::Options::=--force-confold install curl rust proot-distro libqrencode sqlite util-linux
}

install_signal_cli() {
  say 'Installing signal-cli'
  in_debian true 2>/dev/null || proot-distro install --name "$BOX" debian:trixie
  in_debian bash -euo pipefail -s <<'DEBIAN'
version=0.14.9
libsignal=0.103.0
export DEBIAN_FRONTEND=noninteractive
dpkg --configure -a </dev/null
apt-get update -qq </dev/null
apt-get install -y -qq --no-install-recommends openjdk-25-jre-headless ca-certificates curl unzip zip </dev/null >/dev/null
home=/opt/signal-cli-$version
if [ ! -d "$home" ]; then
  work=$(mktemp -d)
  cd "$work"
  curl -fsSL --retry 3 -o signal-cli.tar.gz "https://github.com/AsamK/signal-cli/releases/download/v$version/signal-cli-$version.tar.gz"
  # signal-cli's release has no libsignal for arm64 Linux. signal-cli's wiki names this build of it.
  curl -fsSL --retry 3 -o libsignal.tar.gz "https://github.com/exquo/signal-libs-build/releases/download/libsignal_v$libsignal/libsignal_jni.so-v$libsignal-aarch64-unknown-linux-gnu.tar.gz"
  sha256sum -c <<'SUMS'
c32b87f587198cbd277c9d71228716ee6047ee2b63e8e88728e8280d9407d65a  signal-cli.tar.gz
bc112187bef1989ac5a3de14a0e43c53ba6c0c7fbc20b97cc363e92a7012728f  libsignal.tar.gz
SUMS
  tar xzf signal-cli.tar.gz
  tar xzf libsignal.tar.gz
  zip -qj "signal-cli-$version/lib/libsignal-client-$libsignal.jar" libsignal_jni.so
  # In Termux, sqlite-jdbc looks for an Android library that signal-cli leaves out. bb names this one.
  unzip -qoj "signal-cli-$version"/lib/sqlite-jdbc-*.jar org/sqlite/native/Linux/aarch64/libsqlitejdbc.so -d "signal-cli-$version/lib"
  mv "signal-cli-$version" "$home"
  cd / && rm -rf "$work"
fi
ln -sfn "$home" /opt/signal-cli
DEBIAN
}

# No BB binary is published yet, so the phone builds one.
install_bb() {
  say "Building Bitcoin Buddy ($REF). This can take several minutes."
  local work
  work=$(mktemp -d)
  curl -fsSL --retry 3 "https://github.com/$REPO/archive/$REF.tar.gz" | tar xz -C "$work" --strip-components=1
  (cd "$work" && cargo build --release --locked)
  install -m 700 "$work/target/release/bitcoin-buddy" "$PREFIX/bin/bitcoin-buddy.new"
  mv "$PREFIX/bin/bitcoin-buddy.new" "$PREFIX/bin/bitcoin-buddy"
  rm -rf "$work"
}

install_bb_command() {
  { printf '#!%s/bin/bash\nNUMBER=%q\nBOX=%q\n' "$PREFIX" "$NUMBER" "$BOX"; cat <<'BB'; } >"$PREFIX/bin/bb.new"
# Written by Bitcoin Buddy's scripts/install.sh. Starts and stops BB and its signal-cli.
set -u
umask 077
LOG=$PREFIX/var/log/bitcoin-buddy.log
DB=$HOME/.bitcoin-buddy/bitcoin-buddy.db
LOCK=$PREFIX/var/run/bitcoin-buddy.lock
mkdir -p "${LOG%/*}" "${LOCK%/*}"

signal_cli() {
  proot-distro login "$BOX" -- env JAVA_OPTS=-Dorg.sqlite.lib.path=/opt/signal-cli/lib /opt/signal-cli/bin/signal-cli "$@"
}
# A shared lock, so two checks at once do not see each other as BB.
running() { ! flock -n -s "$LOCK" true; }
# The number P2's messages come from, once BB has read one.
p2_number() { [ ! -e "$DB" ] || sqlite3 -readonly "$DB" 'SELECT number FROM p2'; }

# BB exits when signal-cli closes the connection, so one loop starts both again.
run() {
  exec 9>>"$LOCK"
  if ! flock -w 5 9; then
    echo "$(date '+%F %T') BB is already running, so this start stops."
    exit 0
  fi
  echo $$ >"$LOCK"
  while :; do
    if (exec 8<>/dev/tcp/127.0.0.1/7583) 2>/dev/null; then
      echo "$(date '+%F %T') Another program uses port 7583, so BB waits for it to stop."
    else
      signal_cli -a "$NUMBER" --trust-new-identities always \
        daemon --tcp 127.0.0.1:7583 --receive-mode=manual --no-receive-stdout 9>&- &
      daemon=$!
      while kill -0 "$daemon" 2>/dev/null; do
        if (exec 8<>/dev/tcp/127.0.0.1/7583) 2>/dev/null; then
          bitcoin-buddy 9>&-
          break
        fi
        sleep 1
      done
      # proot ignores TERM, so signal-cli gets it through the process group. This shell outlives it.
      trap : TERM
      kill 0
      wait
      trap - TERM
      echo "$(date '+%F %T') BB stopped."
    fi
    sleep 10 9>&- &
    wait $!
  done
}

case ${1:-} in
start)
  if running; then echo 'Bitcoin Buddy is already running.'; exit; fi
  if ! p2=$(p2_number); then echo "bb could not read $DB." >&2; exit 1; fi
  if [ -n "$p2" ] && [ "$p2" != "$NUMBER" ]; then
    echo "BB keeps the friends and lots of $p2, so it does not run as $NUMBER. Run the install again." >&2
    exit 1
  fi
  termux-wake-lock
  setsid "$0" run >"$LOG" 2>&1 </dev/null &
  echo 'Bitcoin Buddy is starting. Run bb log to watch it.'
  ;;
stop)
  if ! running; then echo 'Bitcoin Buddy is not running.'; exit; fi
  group=$(cat "$LOCK")
  kill -- "-$group"
  for _ in $(seq 20); do kill -0 -- "-$group" 2>/dev/null || break; sleep 1; done
  if kill -0 -- "-$group" 2>/dev/null; then echo 'Bitcoin Buddy did not stop.' >&2; exit 1; fi
  termux-wake-unlock
  echo 'Bitcoin Buddy stopped.'
  ;;
log) tail -n 50 -f "$LOG" ;;
number) echo "$NUMBER" ;;
signal-cli) shift; signal_cli "$@" ;;
run) run ;;
*) echo 'usage: bb start | stop | log | number | signal-cli <arguments>' >&2; exit 2 ;;
esac
BB
  chmod 700 "$PREFIX/bin/bb.new"
  mv "$PREFIX/bin/bb.new" "$PREFIX/bin/bb"

  # The Termux:Boot app, when P2 has it, runs this after the phone restarts.
  mkdir -p "$HOME/.termux/boot"
  printf '#!%s/bin/sh\nexec %s/bin/bb start\n' "$PREFIX" "$PREFIX" >"$HOME/.termux/boot/bitcoin-buddy"
  chmod 700 "$HOME/.termux/boot/bitcoin-buddy"
}

linked() { bb signal-cli listAccounts </dev/null 2>/dev/null | grep -qxF "Number: $NUMBER"; }

link_signal() {
  if linked; then return; fi
  local png="$HOME/storage/downloads/bitcoin-buddy-link.png"
  say 'Link Signal'
  echo 'You need a second screen, because this phone cannot scan its own.'
  echo 'Allow Termux to use files if Android asks, so the code is also saved in Downloads.'
  [ -d "$HOME/storage" ] || termux-setup-storage </dev/null || true
  ask _ 'Open Signal, then Settings, Linked devices, Link new device. Press Enter for the code.'

  until linked; do
    bb signal-cli link -n "Bitcoin Buddy ($NAME)" </dev/null 2>&1 | while IFS= read -r line; do
      case $line in
      sgnl://*)
        qrencode -t ANSIUTF8 -m 1 "$line"
        if [ -d "${png%/*}" ] && qrencode -s 12 -o "$png" "$line"; then
          echo 'The code is also in Downloads, as bitcoin-buddy-link.png.'
        fi
        echo 'Show the code on another screen, and scan it there with Signal on this phone.'
        ;;
      *) echo "$line" ;;
      esac
    done || true
    rm -f "$png"
    if linked; then break; fi
    echo
    echo "Signal did not link $NUMBER. The code may have expired, or the number may be another one."
    ask _ 'Press Enter for a new code, or Ctrl+C to stop. Run the install again to change the number.'
  done
}

main() {
  check_phone
  ask_p2
  trap '[ $? = 0 ] || say "The install stopped. Run the same command again to go on from here."' EXIT
  install_packages
  install_signal_cli
  install_bb
  if [ -x "$PREFIX/bin/bb" ]; then bb stop; fi
  install_bb_command
  link_signal
  bb start
  say 'Bitcoin Buddy is installed.'
  echo 'In Signal, open Note to Self and send: menu'
  echo 'When Android asks to let Termux always run in the background, tap Allow.'
  echo 'If Android stops Termux, open it and run: bb start'
  echo 'To start BB when the phone restarts, install the Termux:Boot app and open it once.'
}

# Nothing here may read the rest of this script from curl.
main </dev/null
