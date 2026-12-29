#!/usr/bin/env bash
# The game open and taking orders: look at a scene, decide what to press, press it, look again. Between two orders the
# game stands still, and time is counted in its own fields: nothing is ever pressed early or late.
# Why: a run with its presses written beforehand is blind, and each try starts from the title again.
# Usage: tools/live.sh start [GAME ARGUMENTS]    in a gamescope session nobody sees or hears (WINDOW=1: in its window)
#        tools/live.sh do "ORDER;ORDER..."       waits until they are done, and writes and names a picture
#        tools/live.sh run FILE                  the game from the start with the orders of a file, as fast as it goes, until it ends
#        tools/live.sh log                       the end of the log
#        tools/live.sh stop
# Orders: recomp-wii, crates/orders, and `defend` (game-build/app/src/fielding.rs). The same with a real keyboard or gamepad: tools/real.sh. DATA: the folder with its saves and settings (scratchpad/live). GAME: the copy (game).
# CODE: the folder of another library with the game's code (data/code). PROGRAM: another build of the program, to compare; a package's writes in its data folder's logs/, and LOG says where. The game's code is the one `sluggers build` left in data/code.
set -euo pipefail
cd "$(dirname "$0")/.."
data=$(realpath -m "${DATA:-scratchpad/live}")
pipe=$data/ctl log=$data/live.log picture=$data/live.png
[ -z "${LOG:-}" ] || log=$data/$LOG
code=$(realpath -m "${CODE:-data/code}")
# (Where a library that counts what runs writes it: tools/train.sh.)
export LLVM_PROFILE_FILE=$data/%p.profraw

running() { [ -s "$data/pid" ] && kill -0 "$(cat "$data/pid")" 2> /dev/null; }

case ${1:-} in
run)
    # Its saves are those of DATA as they are now, and stay so: the run has a copy.
    orders=$(realpath "$2") run=$(mktemp -d "$(dirname "$data")/run.XXXXXX")
    trap 'rm -rf "$run"' EXIT
    [ ! -e "$data/nand" ] || cp -r "$data/nand" "$run/nand"
    [ ! -e "$data/settings.ini" ] || cp "$data/settings.ini" "$run/"
    ln -s "$code" "$run/code"
    mkdir -p "$data/cache"; ln -s "$data/cache" "$run/cache"
    env SDL_AUDIO_DRIVER=dummy gamescope --backend headless -W 1280 -H 720 -- "${PROGRAM:-target/release/sluggers-game}" --play --data "$run" --disc "${GAME:-game}" --orders "$orders" > "$data/run.log" 2>&1 < /dev/null || true
    rg '^ctl: (failed|alive|read|done)|^\[steps\]|panicked|error' "$data/run.log" ;;
start)
    if running; then echo "already open: tools/live.sh stop"; exit 1; fi
    shift
    { pgrep -ax sluggers-game || true; } | sed -n 's/^\([0-9]*\) .*--data \([^ ]*\).*/also open, and measured with this one: \2 (pid \1)/p'
    mkdir -p "$data"; rm -f "$pipe" "$picture"; mkfifo "$pipe"
    [ -e "$data/code" ] || ln -s "$code" "$data/code"
    around=()
    [ -n "${WINDOW:-}" ] || around=(env SDL_AUDIO_DRIVER=dummy gamescope --backend headless -W 1280 -H 720 --)
    SLUGGERS_CTL=$pipe setsid nohup "${around[@]}" "${PROGRAM:-target/release/sluggers-game}" --play --data "$data" --disc "${GAME:-game}" "$@" > "$log" 2>&1 < /dev/null &
    echo $! > "$data/pid"
    for _ in {1..100}; do rg -q '^ctl: reading' "$log" && { echo "open; log in $log"; exit 0; }; running || break; sleep 0.1; done
    echo "it did not open:"; tail -n 15 "$log"; exit 1 ;;
do)
    running || { echo "not open: tools/live.sh start"; exit 1; }
    before=$(wc -l < "$log"); rm -f "$picture"
    { tr ';' '\n' <<< "$2"; echo "shot $picture"; } > "$pipe"
    until tail -n +$((before + 1)) "$log" | rg -q "^ctl: shot .*$picture.*written|^ctl: shot written.*$picture"; do
        running || { echo "the game ended:"; tail -n 20 "$log"; exit 1; }
        sleep 0.1
    done
    tail -n +$((before + 1)) "$log" | rg '^ctl: (failed|alive|read)|^\[(module|name)\]|panicked|error' || true
    echo "$picture" ;;
log) tail -n "${2:-30}" "$log" ;;
stop)
    running || exit 0
    echo exit > "$pipe"
    # (It is not done at once in the middle of a long order.)
    for _ in {1..50}; do running || exit 0; sleep 0.1; done
    kill "$(cat "$data/pid")"
    for _ in {1..50}; do running || exit 0; sleep 0.1; done
    echo "it does not end: pid $(cat "$data/pid")"; exit 1 ;;
*) sed -n '2,11p' "$0"; exit 2 ;;
esac
