# tools

| Tool | What it does |
|---|---|
| [sluggers](sluggers) | Makes the library with the game's code, in `data/code` (`cargo run --release -p sluggers -- build`) |
| [live.sh](live.sh) | Opens the game and gives it orders, between which it stands still: press, point, type, wait for a screen, take a picture. Or runs a file of them from the start, the same every time |
| [real.sh](real.sh) | Plays a file of orders in the open game with real keys and mouse, or a real gamepad (a virtual one of the kernel's), step by step: whether each press reaches the game, and a match played as a player does |
| [orders-of-log.py](orders-of-log.py) | Makes a file of orders out of the log of a run played by hand with `live.sh`, to play it again |
| [train.sh](train.sh) | Makes the profile of what the game runs, with which its code is compiled |
| [orders](orders) | Files of orders for `live.sh run`. Those by the menus count on a save with nothing played: the menu greets the player only once |
| [git/pre-commit](git/pre-commit) | Refuses anything of the game in a commit |
