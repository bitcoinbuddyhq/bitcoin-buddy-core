#!/usr/bin/env bash
# Checks that BB acts on a digit only on the screen its sender was shown. SKILL.md explains each
# part. Everything it writes goes to var/verify-shown-screen/, which git ignores.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
work=$repo/var/verify-shown-screen
model=$here/model

tlc_version=1.7.4
tlc_sha256=936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88
jar=$work/tools/tla2tools-$tlc_version.jar

# One break in the model for each part of the code the rules depend on, and the rule it breaks.
breaks=(
    "BB skips nothing|DigitActsOnTheShownScreen"
    "any accepted send shows the screen|DigitActsOnTheShownScreen"
    "a rejected send shows the screen|DigitActsOnTheShownScreen"
    "outbound reuses an id|DigitActsOnTheShownScreen"
    "a kept send holds back no other|DigitActsOnTheShownScreen"
    "the screen has its own write|AScreenActsOnce"
    "a sale that ends leaves a pay screen queued|NoPayScreenOfAnEndedSale"
    "an expired sale leaves a pay screen queued|NoPayScreenOfAnEndedSale"
)

usage() {
    cat <<'EOF'
usage: check.sh [all | drift | replay | model | breaks | lag | deep]
  all     every part below but deep, in this order (the default)
  drift   what changed in the two covered files replay does not run, since the sync commit in SKILL.md
  replay  random runs of the model, stepped through the real Bb. Must match
  model   every order of steps in the model, within its bounds. Must pass
  breaks  the model with one part of the code broken at a time. Each must break its rule
  lag     the model with a slow network, the open finding in ISSUE.md 24. Breaks a rule today
  deep    as model, with larger bounds
EOF
}

fail() {
    echo "FAIL  $*" >&2
    exit 1
}

need_tlc() {
    command -v java >/dev/null || fail "java is not on PATH. TLC needs Java 11 or later."
    [ -f "$jar" ] && return
    mkdir -p "$work/tools"
    echo "Downloading TLC $tlc_version, once, to ${jar#"$repo"/}"
    curl -fsSL -o "$jar.part" \
        "https://github.com/tlaplus/tlaplus/releases/download/v$tlc_version/tla2tools.jar"
    local got
    got=$( (shasum -a 256 "$jar.part" 2>/dev/null || sha256sum "$jar.part") | cut -d' ' -f1)
    [ "$got" = "$tlc_sha256" ] || fail "the TLC download has SHA-256 $got, not $tlc_sha256"
    mv "$jar.part" "$jar"
}

# tlc <name> <config> <module> [TLC options]: its output goes to var/verify-shown-screen/<name>.txt.
# Returns TLC's exit code, which is not 0 when a rule breaks.
tlc() {
    local name=$1 config=$2 module=$3 code=0
    shift 3
    rm -rf "$work/states"
    mkdir -p "$work/states"
    (cd "$model" && java -XX:+UseParallelGC -cp "$jar" tlc2.TLC "$@" \
        -metadir "$work/states" -config "$config" "$module") >"$work/$name.txt" 2>&1 || code=$?
    rm -rf "$work/states"
    return "$code"
}

passed() { grep -q 'Model checking completed. No error has been found.' "$work/$1.txt"; }

broken_rule() { sed -n 's/^Error: Invariant \(.*\) is violated.*/\1/p' "$work/$1.txt" | head -1; }

# The steps of a counterexample, by action name.
steps() {
    sed -nE 's/^State ([0-9]+): <([A-Za-z0-9]+).*/  \1 \2/p' "$work/$1.txt"
}

# The covered files that replay does not run, so only a reader can compare them with the model.
drift() {
    local sync files=(src/bot.rs src/adapters/signal_cli.rs)
    sync=$(sed -n 's/^Sync commit: `\([0-9a-f]*\)`.*/\1/p' "$here/SKILL.md")
    [ -n "$sync" ] || fail "SKILL.md names no sync commit"
    git -C "$repo" cat-file -e "$sync^{commit}" 2>/dev/null ||
        fail "the sync commit $sync is not in this clone. Fetch main, then run this again."
    for file in "${files[@]}"; do
        [ -f "$repo/$file" ] || fail "the covered file $file is gone. Find where its code went."
    done
    if git -C "$repo" diff --quiet "$sync" -- "${files[@]}"; then
        echo "ok    drift: ${files[*]} did not change since $sync"
    else
        echo "READ  drift: changed since $sync. Follow \"When covered code changed\" in SKILL.md:"
        # Each changed file, with the functions its changed lines are in.
        echo '*.rs diff=rust' >"$work/attributes"
        git -C "$repo" -c core.attributesFile="$work/attributes" diff -U0 "$sync" -- "${files[@]}" |
            sed -nE 's/^\+\+\+ (b\/)?(.*)/      \2/p; s/^@@ [^@]* @@ ?(.*)/        \1/p' | uniq
    fi
}

# every_rule_holds <model | deep> <config>
every_rule_holds() {
    need_tlc
    tlc "$1" "$2" ShownScreen.tla -workers auto || true
    if ! passed "$1"; then
        local rule
        rule=$(broken_rule "$1")
        [ -n "$rule" ] || fail "TLC did not finish. Read ${work#"$repo"/}/$1.txt"
        steps "$1"
        fail "$1: $rule breaks in these steps. Full states: ${work#"$repo"/}/$1.txt"
    fi
    echo "ok    $1: every rule holds in $(sed -nE 's/^.* generated, ([0-9]+) distinct.*/\1/p' \
        "$work/$1.txt" | tail -1) states"
}

check_model() { every_rule_holds model ShownScreen.cfg; }

check_deep() {
    sed -e 's/MaxMessages = .*/MaxMessages = 3/' -e 's/MaxStops = .*/MaxStops = 2/' \
        -e 's/MaxEnds = .*/MaxEnds = 0/' "$model/ShownScreen.cfg" >"$work/deep.cfg"
    every_rule_holds deep "$work/deep.cfg"
}

check_breaks() {
    need_tlc
    local entry name rule got
    for entry in "${breaks[@]}"; do
        name=${entry%|*} rule=${entry#*|}
        sed "s/Broken = \"nothing\"/Broken = \"$name\"/" "$model/ShownScreen.cfg" >"$work/break.cfg"
        tlc break "$work/break.cfg" ShownScreen.tla -workers auto || true
        got=$(broken_rule break)
        [ "$got" = "$rule" ] ||
            fail "breaks: with \"$name\", $rule should break, and ${got:-nothing} did"
        echo "ok    breaks: \"$name\" breaks $rule"
    done
}

check_lag() {
    need_tlc
    sed 's/Lag = FALSE/Lag = TRUE/' "$model/ShownScreen.cfg" >"$work/lag.cfg"
    tlc lag "$work/lag.cfg" ShownScreen.tla -workers auto || true
    local rule
    rule=$(broken_rule lag)
    if [ "$rule" = DigitActsOnTheShownScreen ]; then
        echo "KNOWN lag: $rule breaks when Signal is slow (ISSUE.md 24). Steps: ${work#"$repo"/}/lag.txt"
    elif [ -n "$rule" ]; then
        steps lag
        fail "lag: $rule breaks, which ISSUE.md 24 does not cover. Full states: ${work#"$repo"/}/lag.txt"
    elif passed lag; then
        fail "lag: the rules now hold when Signal is slow. If ISSUE.md 24 is settled, make this part a check that must pass, and update SKILL.md."
    else
        fail "TLC did not finish. Read ${work#"$repo"/}/lag.txt"
    fi
}

check_replay() {
    need_tlc
    local cargo rule runs=${RUNS:-500} finished=yes
    cargo=$(command -v cargo || echo "$HOME/.cargo/bin/cargo")
    tlc traces Traces.cfg Traces.tla -workers 1 -seed "${SEED:-1}" \
        -simulate "num=$runs" -depth 160 || finished=no
    rule=$(broken_rule traces)
    [ -z "$rule" ] || fail "replay: $rule breaks in a random run. Read ${work#"$repo"/}/traces.txt"
    [ "$finished" = yes ] && [ "$(grep -c '^"TRACE' "$work/traces.txt")" = "$runs" ] ||
        fail "replay: TLC did not finish $runs runs. Read ${work#"$repo"/}/traces.txt"
    cp "$repo/Cargo.lock" "$here/replay/Cargo.lock"
    (cd "$repo" && CARGO_TARGET_DIR=$repo/target "$cargo" build -q \
        --manifest-path "$here/replay/Cargo.toml") || fail "replay: the code or replay/ does not build"
    local code=0
    "$repo/target/debug/shown-screen-replay" <"$work/traces.txt" >"$work/replay.txt" 2>&1 || code=$?
    [ "$code" = 0 ] || cat "$work/replay.txt"
    case $code in
        0) ;;
        1) fail "replay: the real Bb and the model differ. SKILL.md says how to tell which is wrong." ;;
        *) fail "replay: the replay program stopped on a step it expects to work. Read the panic above." ;;
    esac
    echo "ok    replay: the real Bb matches the model. $(cat "$work/replay.txt")"
}

# The parts share files in $work, so one check runs at a time in a checkout. TLC outlives a
# check.sh that is killed with -9, and still writes to them.
one_at_a_time() {
    mkdir -p "$work"
    mkdir "$work/running" 2>/dev/null ||
        fail "another check.sh, or a program it started, runs in this checkout. If
      pgrep -fl 'check\.sh|tla2tools|shown-screen-replay'
      lists nothing, delete ${work#"$repo"/}/running"
    trap 'rmdir "$work/running"' EXIT
}

part=${1:-all}
case $part in
    help)
        usage
        exit 0
        ;;
    all | drift | replay | model | breaks | lag | deep) one_at_a_time ;;
    *)
        usage >&2
        exit 2
        ;;
esac
case $part in
    all)
        drift
        check_replay
        check_model
        check_breaks
        check_lag
        ;;
    drift) drift ;;
    *) "check_$part" ;;
esac
