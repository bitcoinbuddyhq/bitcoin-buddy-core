#!/usr/bin/env bash
# Drive `bitcoin-buddy dev` the way people do: one terminal per Signal number.
# Run from anywhere: .agents/skills/verify-bb/bb.sh <command> ...
# Bash 3.2 compatible (macOS /bin/bash).
set -euo pipefail

REPO=$(cd "$(dirname "$0")/../../.." && pwd)
RUNS="$REPO/var/verify-bb"
CURRENT="$RUNS/current"
BIN="$REPO/target/debug/bitcoin-buddy"
URL="tcp://127.0.0.1:8765"
PORT=8765
P2="+910000000000"
WAIT="${BB_WAIT:-5}"   # seconds to wait for the first reply
QUIET="${BB_QUIET:-1}" # seconds of silence that end a reply

usage() {
  cat >&2 <<'EOF'
usage: bb.sh launch [--spot <fiat-per-bitcoin>] [--deposit-address <address>]
       bb.sh doctor
       bb.sh restart                       stop the bot and start it again on the same database
       bb.sh say <signal-number> <text>    send one message, print every reply
       bb.sh listen <signal-number>        open a terminal for a number that only receives
       bb.sh show <signal-number>          print that number's whole transcript
       bb.sh db <sql>                      read-only query on the dev database
       bb.sh snapshot [label]              copy the dev database into the evidence folder
       bb.sh note <text>                   write a line into the session log
       bb.sh play <script>                 run a script of say/listen/expect/note lines
       bb.sh cleanup                       stop everything this run started; keep evidence
EOF
  exit 2
}

die() { echo "bb.sh: $*" >&2; exit 1; }

cargo_bin() {
  if command -v cargo >/dev/null 2>&1; then echo cargo
  elif [ -x "$HOME/.cargo/bin/cargo" ]; then echo "$HOME/.cargo/bin/cargo"
  else die "cargo not found; install Rust with rustup"
  fi
}

run_dir() {
  [ -L "$CURRENT" ] || die "no run; start one with: bb.sh launch"
  (cd "$CURRENT" && pwd -P)
}

alive() { [ -n "${1:-}" ] && kill -0 "$1" 2>/dev/null; }

listener_pid() {
  if command -v lsof >/dev/null 2>&1; then
    lsof -nP -t -iTCP:$PORT -sTCP:LISTEN 2>/dev/null | head -n1
  elif command -v ss >/dev/null 2>&1; then
    ss -ltnpH "sport = :$PORT" 2>/dev/null | sed -n 's/.*pid=\([0-9]*\).*/\1/p' | head -n1
  else
    die "need lsof or ss to check port $PORT"
  fi
}

port_busy() {
  if command -v lsof >/dev/null 2>&1; then
    lsof -nP -iTCP:$PORT -sTCP:LISTEN >/dev/null 2>&1
  elif command -v ss >/dev/null 2>&1; then
    [ -n "$(ss -ltnH "sport = :$PORT" 2>/dev/null)" ]
  else
    die "need lsof or ss to check port $PORT"
  fi
}

connected() { # pid has an established connection to the dev port
  if command -v lsof >/dev/null 2>&1; then
    lsof -nP -a -p "$1" -iTCP:$PORT -sTCP:ESTABLISHED >/dev/null 2>&1
  else
    ss -tnpH state established "dport = :$PORT" 2>/dev/null | grep -q "pid=$1,"
  fi
}

ours() { # pid runs this checkout's bitcoin-buddy
  ps -ww -o command= -p "$1" 2>/dev/null | grep -qF "$BIN "
}

stop_holder() { # holder-file: stop the sleep that holds a terminal's fifo, if it is still ours
  local p; p=$(cat "$1" 2>/dev/null || true)
  alive "$p" || return 0
  ps -ww -o command= -p "$p" 2>/dev/null | grep -qx "sleep 2147483647" || return 0
  kill "$p" 2>/dev/null || true
  local i=0; while alive "$p" && [ $i -lt 20 ]; do sleep 0.1; i=$((i + 1)); done
}

bot_up() { # dir: this run's bot is up and owns the port
  local pid; pid=$(cat "$1/dev.pid" 2>/dev/null || true)
  alive "$pid" && ours "$pid" && [ "$(listener_pid || true)" = "$pid" ]
}

size_of() { if [ -f "$1" ]; then wc -c <"$1" | tr -d ' '; else echo 0; fi; }

log() { printf '%s\n' "$*" >>"$(run_dir)/evidence/session.log"; }

check_number() {
  case "$1" in
    +[1-9]*) ;;
    *) die "$1 is not a Signal number (+, then digits, the first not 0)" ;;
  esac
}

cmd_launch() {
  local args=("$@")
  if [ -L "$CURRENT" ]; then
    local old; old=$(run_dir)
    if alive "$(cat "$old/dev.pid" 2>/dev/null)"; then
      die "a run is live at $old; use it, or run: bb.sh cleanup"
    fi
    echo "the last run's bot had stopped; cleaning that run up first"
    cmd_cleanup
  fi
  if port_busy; then
    die "port $PORT is in use (pid $(listener_pid)): another bitcoin-buddy dev may be running. Not touching it."
  fi
  (cd "$REPO" && "$(cargo_bin)" build --quiet) || die "cargo build failed"

  mkdir -p "$RUNS"
  local dir; dir="$RUNS/$(date +%Y%m%d-%H%M%S)"
  mkdir -p "$dir/home" "$dir/term" "$dir/evidence"
  ln -s "$dir" "$CURRENT"
  touch "$dir/built"
  local a; for a in ${args[@]+"${args[@]}"}; do printf '%s\n' "$a"; done >"$dir/launch.args"

  # HOME points at scratch, so the bot's ~/.bitcoin-buddy-dev starts empty and
  # never touches the real one.
  (cd "$dir" || exit 1
   HOME="$dir/home" nohup "$BIN" dev ${args[@]+"${args[@]}"} >"$dir/evidence/dev.log" 2>&1 &
   echo $! >"$dir/dev.pid")
  local pid; pid=$(cat "$dir/dev.pid")
  log "# run $(basename "$dir"): bitcoin-buddy dev ${args[*]+"${args[*]}"} (pid $pid)"

  local i=0
  until grep -qxF "$URL" "$dir/evidence/dev.log" 2>/dev/null; do
    alive "$pid" || { cat "$dir/evidence/dev.log" >&2; die "bitcoin-buddy dev exited"; }
    i=$((i + 1)); [ $i -lt 300 ] || die "no URL line after 30s; see $dir/evidence/dev.log"
    sleep 0.1
  done

  bot_up "$dir" || die "bitcoin-buddy dev does not own port $PORT; see $dir/evidence/dev.log"

  # Ready means usable: P2's `menu` must answer with the P2 main menu. The URL line comes
  # before the bot subscribes, so an early probe can go unanswered: try up to 5 times.
  local probe="" try
  : >"$dir/evidence/launch-probe.txt"
  for try in 1 2 3 4 5; do
    probe=$(printf 'menu\n' | "$BIN" client "$P2" 2>&1) || true
    printf '# probe %s\n%s\n' "$try" "$probe" >>"$dir/evidence/launch-probe.txt"
    case "$probe" in *"1. Open sales"*) break ;; esac
    sleep 0.5
  done
  case "$probe" in
    *"1. Open sales"*) ;;
    *) printf '%s\n' "$probe" >&2; die "P2 menu probe failed 5 times; see $dir/evidence/launch-probe.txt" ;;
  esac
  echo "ready: $URL, pid $pid, run $dir"
}

cmd_doctor() {
  local dir; dir=$(run_dir)
  local ok=1 pid; pid=$(cat "$dir/dev.pid" 2>/dev/null || true)
  echo "run:      $dir"
  if alive "$pid" && ours "$pid"; then echo "dev:      up (pid $pid)"; else echo "dev:      DOWN"; ok=0; fi
  local lp; lp=$(listener_pid || true)
  if [ -n "$lp" ] && [ "$lp" = "$pid" ]; then echo "port:     $PORT owned by this run"
  elif [ -n "$lp" ]; then echo "port:     $PORT owned by pid $lp, NOT this run"; ok=0
  else echo "port:     nothing listens on $PORT"; ok=0; fi
  local newer; newer=$(find "$REPO/src" "$REPO/domain/src" "$REPO/Cargo.toml" -newer "$dir/built" -type f 2>/dev/null | head -n3)
  if [ -n "$newer" ]; then echo "build:    STALE: source changed after launch ($(echo "$newer" | tr '\n' ' ')); cleanup and launch again"; ok=0
  else echo "build:    current (no source changed since launch)"; fi
  local f n cp
  for f in "$dir"/term/*.client; do
    [ -e "$f" ] || continue
    n=$(basename "$f" .client); cp=$(cat "$f")
    if alive "$cp"; then echo "terminal: $n up (pid $cp)"; else echo "terminal: $n DOWN"; fi
  done
  echo "evidence: $dir/evidence"
  [ $ok = 1 ] || exit 1
}

cmd_restart() {
  local dir; dir=$(run_dir)
  local pid; pid=$(cat "$dir/dev.pid" 2>/dev/null || true)
  alive "$pid" && ours "$pid" || die "the dev pid of this run is not up; run: bb.sh cleanup, then bb.sh launch"
  local open="" f n p i
  for f in "$dir"/term/*.client; do
    [ -e "$f" ] || continue
    n=$(basename "$f" .client)
    if alive "$(cat "$f")"; then open="$open $n"; fi
  done
  for f in "$dir"/term/*.holder; do [ -e "$f" ] || continue; stop_holder "$f"; done
  kill "$pid"; i=0; while alive "$pid" && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
  alive "$pid" && die "dev pid $pid did not stop"
  for f in "$dir"/term/*.client; do
    [ -e "$f" ] || continue; p=$(cat "$f")
    i=0; while alive "$p" && [ $i -lt 30 ]; do sleep 0.1; i=$((i + 1)); done
    if alive "$p" && ours "$p"; then kill "$p" 2>/dev/null || true; fi
  done
  rm -f "$dir"/term/*.client "$dir"/term/*.holder "$dir"/term/*.fifo
  log "# restart: bot stopped (pid $pid)"

  local args=() a before
  while IFS= read -r a; do args+=("$a"); done <"$dir/launch.args"
  before=$(grep -cxF "$URL" "$dir/evidence/dev.log" || true)
  (cd "$dir" || exit 1
   HOME="$dir/home" nohup "$BIN" dev ${args[@]+"${args[@]}"} >>"$dir/evidence/dev.log" 2>&1 &
   echo $! >"$dir/dev.pid")
  pid=$(cat "$dir/dev.pid"); i=0
  until [ "$(grep -cxF "$URL" "$dir/evidence/dev.log" || true)" -gt "$before" ]; do
    alive "$pid" || { tail -n 5 "$dir/evidence/dev.log" >&2; die "bitcoin-buddy dev exited on restart"; }
    i=$((i + 1)); [ $i -lt 300 ] || die "no URL line after 30s on restart"
    sleep 0.1
  done
  bot_up "$dir" || die "bitcoin-buddy dev does not own port $PORT after restart; see $dir/evidence/dev.log"
  log "# restart: bot started (pid $pid)"
  for n in $open; do open_terminal "$dir" "$n"; done
  echo "restarted: pid $pid; terminals reopened:${open:- none}"
}

open_terminal() { # number
  local dir="$1" n="$2"
  local client="$dir/term/$n.client"
  if [ -f "$client" ] && alive "$(cat "$client")"; then return 0; fi
  bot_up "$dir" || die "this run's bot is down or does not own port $PORT; run: bb.sh doctor"
  stop_holder "$dir/term/$n.holder"
  local fifo="$dir/term/$n.fifo"
  rm -f "$fifo"; mkfifo "$fifo"
  touch "$dir/evidence/$n.txt"
  nohup "$BIN" client "$n" <"$fifo" >>"$dir/evidence/$n.txt" 2>&1 &
  echo $! >"$client"
  nohup sleep 2147483647 >"$fifo" 2>/dev/null &   # holds the fifo open so the terminal's input never ends
  echo $! >"$dir/term/$n.holder"
  local cp i=0; cp=$(cat "$client")
  until connected "$cp"; do
    alive "$cp" || { cat "$dir/evidence/$n.txt" >&2; die "terminal for $n exited"; }
    i=$((i + 1)); [ $i -lt 100 ] || die "terminal for $n did not connect"
    sleep 0.1
  done
  sleep 0.3 # connect_as returns after subscribeReceive; give the socket a beat
  log "# terminal open: $n"
}

cmd_listen() {
  [ $# -eq 1 ] || usage
  check_number "$1"
  open_terminal "$(run_dir)" "$1"
  echo "listening as $1"
}

cmd_say() {
  [ $# -eq 2 ] || usage
  local n="$1" text="$2" dir; dir=$(run_dir)
  check_number "$n"
  case "$text" in *$'\n'*) die "one line per message" ;; esac
  open_terminal "$dir" "$n"

  local files=() sizes=() f
  for f in "$dir"/evidence/+*.txt; do [ -e "$f" ] || continue; files+=("$f"); sizes+=("$(size_of "$f")"); done

  log ">>> $n: $text"
  # Opening a fifo with no reader blocks, so write in the background, with a deadline.
  (printf '%s\n' "$text" >"$dir/term/$n.fifo") 2>/dev/null &
  local w=$! i=0
  while alive "$w" && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
  if alive "$w"; then
    kill "$w" 2>/dev/null || true; wait "$w" 2>/dev/null || true
    log "!!! the terminal for $n did not take the line"
    die "the terminal for $n did not take the line within 5s; run: bb.sh doctor"
  fi
  wait "$w" || die "could not write to the terminal for $n"

  local start=$SECONDS last_change=-1 grew=0 total prev cur i
  prev=0; for i in "${!files[@]}"; do prev=$((prev + sizes[i])); done
  while :; do
    sleep 0.2
    total=0; for i in "${!files[@]}"; do total=$((total + $(size_of "${files[i]}"))); done
    if [ "$total" != "$prev" ]; then prev=$total; grew=1; last_change=$SECONDS; fi
    if [ $grew = 0 ] && [ $((SECONDS - start)) -ge "$WAIT" ]; then break; fi
    if [ $grew = 1 ] && [ $((SECONDS - last_change)) -ge "$QUIET" ]; then break; fi
    [ $((SECONDS - start)) -lt 60 ] || break
  done

  if [ $grew = 0 ]; then
    echo "(no reply within ${WAIT}s)"; log "(no reply within ${WAIT}s)"; return 0
  fi
  local replied=0
  for i in "${!files[@]}"; do
    cur=$(size_of "${files[i]}")
    [ "$cur" -gt "${sizes[i]}" ] || continue
    local who; who=$(basename "${files[i]}" .txt)
    [ "$who" != "$n" ] || replied=1
    local delta; delta=$(tail -c +"$((sizes[i] + 1))" "${files[i]}")
    printf -- '--- %s received ---\n%s\n' "$who" "$delta"
    log "--- $who received ---"; log "$delta"
  done
  if [ $replied = 0 ]; then echo "(no reply to $n)"; log "(no reply to $n)"; fi
}

cmd_show() {
  [ $# -eq 1 ] || usage
  cat "$(run_dir)/evidence/$1.txt"
}

db_file() { echo "$(run_dir)/home/.bitcoin-buddy-dev/bitcoin-buddy.db"; }

cmd_db() {
  [ $# -eq 1 ] || usage
  local out; out=$(sqlite3 -readonly -header "$(db_file)" "$1")
  printf '%s\n' "$out"
  log "sql> $1"; log "$out"
}

cmd_snapshot() {
  local dir; dir=$(run_dir)
  local name="db-$(date +%H%M%S)${1:+-$1}.db"
  sqlite3 -readonly "$(db_file)" ".backup '$dir/evidence/$name'"
  # A plain journal, so the copy opens with `sqlite3 -readonly` and has no -wal or -shm files.
  sqlite3 "$dir/evidence/$name" "pragma journal_mode = delete;" >/dev/null
  rm -f "$dir/evidence/$name-shm" "$dir/evidence/$name-wal"
  log "# snapshot: evidence/$name"
  echo "$dir/evidence/$name"
}

cmd_note() { [ $# -ge 1 ] || usage; log "# $*"; }

# A script line is one of:
#   say <signal-number> <text>   send <text>, the rest of the line, as that number
#   listen <signal-number>
#   expect <text>                the last say's output holds <text>, or the script stops
#   note <text>
# Blank lines and lines starting with # are skipped.
cmd_play() {
  [ $# -eq 1 ] || usage
  [ -f "$1" ] || die "$1: no such script"
  local line verb rest n text out="" lineno=0
  while IFS= read -r line || [ -n "$line" ]; do
    lineno=$((lineno + 1))
    case "$line" in ''|'#'*) continue ;; esac
    verb=${line%% *}; rest=${line#* }
    [ "$rest" != "$line" ] || rest=""
    case "$verb" in
      say)
        n=${rest%% *}; text=${rest#* }
        [ "$text" != "$rest" ] || die "$1:$lineno: say needs a number and text"
        echo ">>> $n: $text"
        out=$(cmd_say "$n" "$text")
        printf '%s\n' "$out"
        ;;
      listen) cmd_listen "$rest" ;;
      expect)
        case "$out" in
          *"$rest"*) ;;
          *) log "!!! $1:$lineno: expected: $rest"; die "$1:$lineno: expected \"$rest\" in the last reply" ;;
        esac
        ;;
      note) cmd_note "$rest" ;;
      *) die "$1:$lineno: unknown verb $verb" ;;
    esac
  done <"$1"
  log "# played $1"
}

cmd_cleanup() {
  [ -L "$CURRENT" ] || { echo "no run to clean up"; return 0; }
  local dir; dir=$(run_dir)
  local f p
  for f in "$dir"/term/*.holder; do [ -e "$f" ] || continue; stop_holder "$f"; done
  for f in "$dir"/term/*.client; do
    [ -e "$f" ] || continue; p=$(cat "$f")
    local i=0; while alive "$p" && [ $i -lt 40 ]; do sleep 0.1; i=$((i + 1)); done
    if alive "$p" && ours "$p"; then kill "$p" 2>/dev/null || true; fi
  done
  p=$(cat "$dir/dev.pid" 2>/dev/null || true)
  if alive "$p" && ours "$p"; then kill "$p"; local i=0; while alive "$p" && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done; fi
  if alive "$p"; then die "dev pid $p did not stop"; fi
  if [ -f "$(db_file)" ]; then cmd_snapshot final >/dev/null; fi
  log "# cleanup"
  rm -rf "$dir/home" "$dir/term" "$dir/dev.pid"
  rm -f "$CURRENT"
  echo "stopped. evidence kept at $dir/evidence"
}

[ $# -ge 1 ] || usage
command="$1"; shift
case "$command" in
  launch) cmd_launch "$@" ;;
  doctor) cmd_doctor "$@" ;;
  restart) cmd_restart "$@" ;;
  say) cmd_say "$@" ;;
  listen) cmd_listen "$@" ;;
  show) cmd_show "$@" ;;
  db) cmd_db "$@" ;;
  snapshot) cmd_snapshot "$@" ;;
  note) cmd_note "$@" ;;
  play) cmd_play "$@" ;;
  cleanup) cmd_cleanup "$@" ;;
  *) usage ;;
esac
