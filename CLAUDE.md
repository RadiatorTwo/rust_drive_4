# CLAUDE.md — Test Drive 4 in Rust

Hand-over for future sessions. What is done and what is open: **PLAN.md** (keep it current).

## Goal

A native port of Test Drive 4 (1997, the 3Dfx version 3.EXE) with recomp_kit: the player's own EXE recompiled to native
code (Cranelift), Windows and DirectX in Rust (`win32` crate), playable on Windows and Linux.
Only code is shared; players supply their own game files. **Never commit anything derived
from the EXE** (translated code, extracted data). `game_files/` is git-ignored. Function
boundaries (`data/functions.json`) and our notes by address (`data/symbols.txt`) are fine.

## Rules

- Confirm before anything outward-facing or destructive (pushing, deleting).
- Clean Rust first, performance later.
- The GPU is never the limit with this old game: a low frame rate is CPU side (game code,
  our code, draw calls, driver). Measure (recomp_kit GUIDE 8a).
- Better than the original: glitches are fixed whether or not the original has them.
- **No environment variables, ever** (also not for scripted tests). They stay set until
  deleted by hand and every shell writes them differently. Temporary things (file paths,
  screenshots, scripted input, debug and comparison switches) are command-line arguments of
  the EXE. Permanent settings that do not come from the game belong in the port's own menu
  (registry). Cheat keys: Cargo feature `cheats`, never in a release. Never add an `env()`
  switch and never tell anyone to set an environment variable (recomp_kit GUIDE section 0).
- **Do not be lazy. Finish what was reported.** Done means every part of the report is fixed
  and checked (screenshot or test), not the first cause found. Example: "the vehicle is
  blurry and flickers in motion" is not done when the wheels are fixed and the body is
  ignored. What turns up along the way and belongs to the problem is investigated now, not
  mentioned in passing (unrelated finds go into PLAN.md). If something stays open, say so
  plainly with the reason. Never call a partial fix done.
- Replay recordings with exactly the settings they were made with.

## How it works

- The framework, copied from recomp_kit into `crates/` (`recomp`: discovery, lifter, JIT,
  runtime; `win32`: the Windows layer; `tools`: `rtools`). This project's own copy: change it
  freely, with a test for the lifter (`crates/recomp/tests/`). recomp_kit's docs/GUIDE.md is
  the way through a new port, docs/LESSONS.md the known traps. A fix that other games need
  too: also into recomp_kit (ask the user).
- `src/lib.rs`: `Identity` (names, paths, registry key, CD) and `impl Game` (functions,
  self-modifying code, hooks, extensions), `GAME`; `src/main.rs` runs it.
- `launcher/`: the launcher (recomp_kit's `crates/launcher`, a workspace of its own:
  `cargo build --release --manifest-path launcher/Cargo.toml`); `launcher/src/look.rs` its
  look, in the style of the game's menus (GUIDE 8g).
- `src/hooks.rs`: game functions replaced by Rust (`call_original` runs the game's own).
- `data/symbols.txt`: what we know about the game's functions and data, by address.
- Switches are command-line options of the EXE (`recomp::config::env` reads `--name=value`,
  or `--name` alone for 1; no environment variable is read): `--trace-api` every import call,
  `--trace-msg` window messages, `--watch` where the game is every 2 s,
  `--shot=shots/a{t}.png` screenshots, `--input="14000:Enter 17000:Enter"` scripted input,
  `--record=file.txt`, `--no-video`, `--window=1280x960`, `--count=file`, `--dd-log`,
  `--background`. The EXE's path, if given, is the first argument that is not an option.

## Known facts about the game

- Watcom EXE (sections AUTO/DGROUP, .reloc), 1209 functions found, no Ghidra export yet.
- Front end in DirectDraw 640x480x8 (palette), race in Glide 2 (YIQ/NCC track textures).
- No CD check; music from the CD's audio tracks (MCI cdaudio).
- Scripted way into a race (default choices): `--input="14000:Enter 17000:Enter 20000:Enter
  23000:Enter 26000:Enter 29000:Enter 32000:Enter"`, the race runs from ~33 s; Up accelerates.
- More in PLAN.md, Learned.

## Next steps

See PLAN.md.
