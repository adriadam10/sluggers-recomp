<p align="center"><img src="packaging/icon.svg" width="128" alt="sluggers-recomp logo"></p>

<h1 align="center">sluggers-recomp</h1>

<p align="center"><b><i>Mario Super Sluggers</i> (Wii) recompiled to run natively.</b></p>

<p align="center">
  <b><a href="https://github.com/adriadam10/sluggers-recomp/releases">Releases</a></b> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://github.com/adriadam10/sluggers-recomp/issues">Issues</a> ·
  <a href="docs/">Docs</a>
</p>

You need your own copy of the game, dumped from your own console: nothing of the game is in this repository or its
releases. Not affiliated with or endorsed by the game's publisher.

**It is a recompilation, not an emulator.** The game's PowerPC code is translated to Rust ahead of time and compiled for your
CPU; there is no interpreter or JIT.

## Status

An exhibition match can be played from the menus to its final score. So can the three minigames there are at first, the first practices of
pitching, batting and running, the four of fielding, and Challenge mode's first mission and first match against Bowser Jr. It has been
tried with scripts more than by people, and never with two players: expect problems, and please
[report them](https://github.com/adriadam10/sluggers-recomp/issues/new/choose).

- **Windows 10 or 11, or Linux**, with an x86-64 processor from 2013 or newer (AVX2) and a graphics card that has Vulkan 1.3.
- **Your copy of the game, the USA version** (`RMBE01`), in English, French or Spanish.

## Playing

Your copy can be an `.rvz`, `.wia`, `.wbfs`, `.iso` or `.ciso`. The last three are encrypted, and need the Wii's common key, which is
not here: put it in `common-key.bin`, in the data folder. An `.rvz` or a `.wia` needs none.

The first time, the program compiles the game's code on your PC. It uses the Rust compiler you have, if it is 1.100 or newer;
if you have none, it downloads one just for that and removes it afterwards. You install nothing. It takes some minutes, and is done
again only when an update changes how the code is made.

**Easy Setup**: install it from [RecompLauncher](https://recomplauncher.com/game/sluggers-recomp), pick your copy and press Play.
The launcher brings the updates and keeps your saves.

**On its own**: download the file for your system from the [releases](https://github.com/adriadam10/sluggers-recomp/releases) and open
it: the AppImage on Linux (allow it to run as a program first), or `sluggers-game.exe` in the unpacked `.zip` on Windows. Choose your
copy or drop it on the window; when the game is ready, press Play. When a new version is out it tells you, and updates itself if you
accept. That is all it asks the internet, and the settings turn it off.

Everything it writes goes to `~/.local/share/sluggers-recomp`, or `%LOCALAPPDATA%\sluggers-recomp` on Windows: the game, your saves
(`nand/`) and the logs (`logs/`). `--data DIR` moves it all.

## Controls

A match is played with buttons, as the game itself lets you do with the Wii Remote held sideways: there is nothing to swing.
The menus are pointed at. A minigame starts from the same buttons, and says what each does (Controls); press A on your card there to
play it by pointing and shaking instead.

| Wii Remote | In a match | Keyboard and mouse | Gamepad |
|---|---|---|---|
| Pointer | | Mouse | Right stick; a gamepad with motion sensors, pointed |
| D-pad | Move, curve the ball, choose a base: right the first, up the second, left the third, down home | W A S D, arrows | Left stick, d-pad |
| A | Pitch, bat, catch, throw, jump for a ball; held, with more strength; and held with the ball in play, the runners go back | Space, left click | South, right shoulder |
| B | Run; held with the ball in play, the runners go on to the next base; held before the pitch, with the direction of a base, a runner steals it; held as A is pressed, the star swing or pitch, and in the field, knocking away what is thrown at you | Left Shift, right click | East, west |
| 2 | The pitcher throws to a base | Q, 2 | North |
| Shake | | E | Left shoulder |
| 1, −, + | +: time out | 1, Tab, Escape | +: Start |

The game's pictures show the buttons of what you play with, and change with it; "Buttons shown", in the settings, keeps one kind. One
that a gamepad does not have, as −, is shown as the Wii Remote's.

A second gamepad is the second player's.

## Mods

A folder for each one in `mods/`, there too, laid out as Riivolution has it on its SD card (`mods/NAME/riivolution/*.xml` and
the files it names). What a mod changes in the game's code is not applied.

## Layout

| Folder | What is in it |
|---|---|
| [crates/](crates/) | What of the disc is translated, and what is this game's own of the launcher and menu |
| [game-build/](game-build/) | The recompiler's configuration, the program and, once translated, the source of the game's code |
| [tools/](tools/) | Translating, building and testing |
| [packaging/](packaging/) | The packages of a release |
| [tests/](tests/) | Tests that need no game |
| [docs/](docs/) | Research and sources |

The recompiler and what replaces the console are [recomp-wii](https://github.com/adriadam10/recomp-wii), which comes from
[FaceShip](https://github.com/tangerineturtle1/Faceship); cargo fetches it.

After cloning: `git config core.hooksPath tools/git`.

## Building from source

It needs Rust 1.100 or newer, a C++20 compiler, CMake and SDL 3. With your extracted copy in `game/` (the folder with `sys/` and
`files/`):

```sh
cargo run --release -p sluggers -- build           # the library with the game's code, in data/code
cargo run --release -p sluggers-game -- --disc game
```

## Licence

[GPL-3.0-or-later](LICENSE), as its base. Sources: [docs/research.md](docs/research.md).
