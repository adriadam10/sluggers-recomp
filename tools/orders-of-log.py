#!/usr/bin/env python3
"""The orders of a run that was played by hand with tools/live.sh, as a file for `live.sh run` that plays it again.

Why: finding the way through a part of the game takes many looks; written again by hand, a field more or less changes what the game
draws by lot. What only looks (a picture, `where`, `peek`) becomes the fields it took, so everything after it comes at the same one.
Usage: tools/orders-of-log.py scratchpad/live/live.log > tools/orders/NAME.txt
"""

import re
import sys

LOOKS = {"shot", "draws", "peek", "where", "needs", "controls", "sum", "memory"}


def orders(log):
    done = []
    before = inside = 0

    def run(fields):
        if fields <= 0:
            return
        if done and done[-1].startswith("run "):
            fields += int(done.pop()[4:])
        done.append(f"run {fields}")

    for i, line in enumerate(log):
        if (said := re.fullmatch(r"ctl: done (.*) \(field (\d+)\)", line)) is None:
            continue
        order, field = said[1], int(said[2])
        took, before = field - before, field
        # (What a loop did is in the log too.)
        if inside:
            inside -= 1
        elif order.split()[0] in LOOKS:
            run(took)
        elif order.startswith("run "):
            run(int(order[4:]))
        else:
            done.append(order)
            if order.startswith("loop "):
                times = next((int(told[1]) for told in (re.match(r"ctl: looped (\d+) times", later) for later in log[i:]) if told), 0)
                inside = times * (order.count(",") + 1)
    return done


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    with open(sys.argv[1], errors="replace") as file:
        print("\n".join(orders(file.read().splitlines())))
