#!/usr/bin/env bash
# Makes again crates/code/game.profdata.xz: which functions of the game run, for the player's compiler to put them together.
# Why: two thirds of what a match takes of the processor is the game's own code, spread over thousands of functions.
# Usage: tools/train.sh build         makes the library that counts (some minutes) in scratchpad/train
#        tools/train.sh play FILE...  plays files of orders with it, all at once, each from a save with nothing played (NAND):
#                                     as much of the game as can be, for what never runs is made small, not fast
#        tools/train.sh finish        writes the profile
# After a change of the recompiler, a function that is another loses its counts and nothing else: train again now and then.
# It needs llvm-profdata, of the LLVM of the Rust compiler or newer. Linux only. From lo12-recomp's (GPL-3.0).
set -euo pipefail
cd "$(dirname "$0")/.."
train=scratchpad/train
case ${1:-} in
build)
    mkdir -p "$train"; rm -f "$train"/*/*.profraw
    cargo run --release -p sluggers -- build game "$train/code" count
    cargo build --release -p sluggers-game ;;
play)
    for orders in "${@:2}"; do
        data=$train/$(basename "$orders" .txt)
        mkdir -p "$data"; rm -rf "$data/nand"; [ -z "${NAND:-}" ] || cp -r "$NAND" "$data/nand"
        DATA=$data CODE=$train/code tools/live.sh run "$orders" > "$data/said.log" &
    done
    wait; ls -l "$train"/*/*.profraw ;;
finish)
    llvm-profdata merge --sparse -o "$train/game.profdata" "$train"/*/*.profraw
    xz -9 -c "$train/game.profdata" > crates/code/game.profdata.xz
    llvm-profdata show "$train/game.profdata"; ls -l crates/code/game.profdata.xz ;;
*) sed -n '2,10p' "$0"; exit 2 ;;
esac
