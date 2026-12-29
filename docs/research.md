# Research

## Sources

| Project | Licence | Commit | What is taken |
|---|---|---|---|
| [recomp-wii](https://github.com/adriadam10/recomp-wii) | GPL-3.0 | the tag in `Cargo.toml` | The recompiler and what replaces the console, as a dependency. It comes from FaceShip, with code of wiikit and Dolphin: its `docs/research.md` |
| [lo12-recomp](https://github.com/adriadam10/lo12-recomp) | GPL-3.0-or-later | `5d7a745` (28/12/2026) | The program around the game: launcher and menu, set-up, mods, orders to a running game, packages and CI |
| [FaceShip](https://github.com/tangerineturtle1/Faceship) | GPL-3.0 | `3aef365` (21/12/2026) | By way of the two above; here, the hooks for threads and the Wii Remote (`game/app/src/hooks.rs`, `remote.rs`) |
| [recomp-menu](https://github.com/adriadam10/recomp-menu) | MIT | recomp-wii's submodule | The launcher's screens, by way of recomp-wii's `menu`, with Dear ImGui and Nunito: their notices go in the package |
| [mss-decomp](https://github.com/Whodeyy1234/mss-decomp) | CC0-1.0 | `fdd3cb8` (25/04/2026) | Where the game's functions are, and the names of 1,099 of 21,354 |
| [doldecomp/mkw](https://github.com/doldecomp/mkw) | CC0-1.0 | `8b9b5ee` (16/10/2026) | Names of the console's library functions, found here by comparing the two executables |

## Looked at, not used

| Project | Licence | Why not |
|---|---|---|
| [mss-recomp](https://github.com/PotatoCannon11/mss-recomp) | None declared | The same game, for Linux, in C and OpenGL. Ideas only: what it found of how the game reads a swing and a throw |
| [mario-super-sluggers-native](https://github.com/SirWinstonChurchillTheFirst/mario-super-sluggers-native) | GPL-3.0 | The same game: scripts over a fork of wii-recomp, which falls back on a CPU interpreter |
| [Sluggers-Decomp](https://github.com/Hoitemmie-wii/Sluggers-Decomp) | CC0-1.0 | An empty template |

## The game's executable

- USA, `RMBE01`, revision 0. One `main.dol` of 7,434,016 bytes (6.0 MB of code), SHA-1 `08236f3164360f08075459f1f7a76b16e25fe734`.
  The game also came out in Japan (`RMBJ01`), which is not looked at yet.
- **It loads no other code**: no module in the disc, nor in its package, `dt_na.dat`.
- The console's libraries are those of August 2007 to January 2008. KPAD, GX, AX and VI are the same builds as in Mario Kart Wii, which
  names their functions: 2,289 found by their bytes or their neighbours.
- A KPAD record is 0x84 bytes, where later libraries have 0xF0; they start the same. One function reads the controllers, 0x8050B5A4: up to
  eight records of `KPADRead` for each remote, then `WPADRead` and `WPADProbe`.
- Sound: AX, program `347112BA`, one of the two that recomp-wii plays. Music in `.brstm` streams, effects in a `.brsar`, films in THP.
- Every hardware register it touches is touched by the console's libraries.
