#!/usr/bin/env bash
# Plays a file of orders in the game tools/live.sh has open with real keys and mouse, or a real gamepad: whether each press reaches it.
# Why: an order presses the Wii Remote by itself, and says nothing of the keys, the gamepad or the window. The work is recomp-wii's tools/real.py,
# of the version Cargo.toml takes; what is of this game is in real.toml.
# Usage: tools/live.sh start; tools/real.sh keyboard|gamepad FILE [ORDER...]; tools/live.sh stop
#        FILE may be - for none. DATA: as for live.sh. REAL: another real.py.
set -euo pipefail
cd "$(dirname "$0")/.."
real=${REAL:-$(cargo metadata --format-version 1 --locked | jq -r '.packages[] | select(.name == "wii-orders").manifest_path | sub("/crates/.*"; "/tools/real.py")')}
DATA=$(realpath -m "${DATA:-scratchpad/live}") exec uv run -q "$real" tools/real.toml "$@"
