# PLAN — Test Drive 4

The way through: recomp_kit's docs/GUIDE.md. Tick off what is done, note what was learned.
Framework in `crates/`: copied from recomp_kit a0e78b5 2026-12-05, the same as its b55fe76 (2026-12-06).

## 1. Start

- [x] EXE's SHA-256 in `VERSIONS`, `Identity` filled in (3.EXE, the 3Dfx version; no registry
  key of its own)
- [x] functions found (`rtools missing`: 1209 without a Ghidra export; Watcom EXE with .reloc)
- [x] every instruction supported (0 unsupported)
- [x] imports listed; the 16 missing implemented (see Learned)

## 2. Window and menu

- [x] the game opens its window
- [x] the main menu shows (`--shot=shots/a{t}.png`)
- [x] the menu answers to keys (`--input="14000:Enter ..."`: language, main menu, race menu,
  track, car, gears, race)

## 3. Playing

- [x] the first level starts and plays: textures (NCC) are right, the car drives, the chase
  camera is right (horizon, sky, the car behind; checked over 30 s holding Up). It looked far
  too steep because the track's far vertices were never divided by their depth: the near
  plane is written into code with `fstp dword [code]`, which the kit's SMC finder missed
  (fixed in the kit, see Learned)
- [x] the skid marks (and the dark boxes under the wheels at the start) were opaque black
  bands and boxes: their texture is a grey YIQ_422 without alpha. Now see-through
  (`src/glide.rs`: alpha from darkness, drawn once per pixel). The car's own shadow (an
  ARGB4444 texture) was already right
- [x] gauge needles and the map's dots had red and blue swapped: the game opens Glide in
  ABGR (fixed in glide.rs for every colour value)
- [ ] the chase camera sometimes sits right above the car after a crash at the start (seen in
  2 of 8 scripted runs; timing differs between runs): check whether the original does it too
- [ ] the first 8 s of the start are black (Glide screens before the language menu?): check
- [ ] ~830 000 timeGetTime and ~150 000 grSstVRetraceOn calls in a short race: the game
  spins on the clock (pacing, GUIDE 8a/8b)
- [ ] sound, music, videos
- [ ] saving and loading
- [ ] the whole game played through

## 4. Port

- [ ] setup from the CD or a CD image (`required`, `video_marker`)
- [ ] high resolution, widescreen, settings
- [ ] launcher in the game's look (`launcher/src/look.rs`)
- [ ] gamepad
- [ ] release (tag `v*`)

## Next session (handover 2026-12-06)

1. Skid marks see-through, ABGR colours (2026-12-06). Kit changes in `crates/win32` not yet
   in recomp_kit (ask): Glide colour format, `GlideExt::once` with a stencil (depth buffers
   are DEPTH32F_STENCIL8 now), `recolour` also on a palette/NCC conversion.
2. Black first ~8 s (Glide screens before the language menu?).
3. Busy spinning on timeGetTime / grSstVRetraceOn (pacing).
4. Kit fixes are in recomp_kit (commits 09de928 and b55fe76, 2026-12-06, pushed);
   `crates/` is the same as the kit's then (`Identity::env_prefix` removed).
5. Discovery makes a function at 0x4461a2: the target of the SMC write `mov [4461a2h], eax`
   (the immediate of `imul edi, 77665544h` at 0x4461a0, inside a text drawing function that
   starts at 0x446194). `rtools smc` warns "not an operand of `inc esp`". Nothing calls it so
   far; discovery should not take the target of a store into code as an entry.

Test loop: `cargo build --release`, then
`./target/release/rust_drive_4.exe --background --shot=shots/a{t}.png --input="14000:Enter
17000:Enter 20000:Enter 23000:Enter 26000:Enter 29000:Enter 32000:Enter 36000:Up*15000"`
(timeout ~55 s), then `python tools/sheet.py shots shots/sheet.png 20` and look at the sheet.
Repository: github.com/RadiatorTwo/rust_drive_4, branch `main` (first push 2026-12-06).

## Learned

- The CD (Spanish/multi-language release) holds the game only in DATA1.CAB (InstallShield 5):
  groups "Pc Files" (TD4.EXE loader, 2.EXE software/DirectDraw version), "3Dfx Files"
  (TD4_3DFX.EXE loader, 3.EXE Glide 2 version), "Common Files" (1.EXE intro player for
  common\mpeg	d4full.mpg, data). The loaders only run 1.EXE then 2.EXE / 3.EXE. The port
  runs 3.EXE; setup installs every group but "Pc Files" (`cab_left_out`). CD audio tracks 2-12
  are the music (`game_files/Music`).
- Watcom's stack check printed "Stack Overflow!" at once: VirtualQuery of an address on the
  stack must give the stack's low end as allocation base (now from the TIB's limits).
- Front end: DirectDraw 640x480x8 with a palette; it draws into an offscreen surface made
  without a pixel format, which must take the display mode's 8 bits (was 16: the picture
  came out twice, half height).
- DirectSound is made with CoCreateInstance(CLSID_DirectSound) and Initialize.
- Race: Glide 2. Track textures are YIQ_422 (format 1) with an NCC table downloaded (type 0)
  before nearly every texture (~58 000 a short race); car and HUD 565/1555/4444. NCC tables'
  I and Q values are 9-bit signed (0x1fd is -3).
- The track (0x445978) divides x and y by z only where z >= the near plane; the near plane
  (128.0) is stored into the immediates of two compares with `fstp dword [code]` (0x445dbc).
  Missed, every far vertex stayed undivided: sky and landscape far above the screen, the
  picture black above the road. Found by logging the projected vertices by depth (screen
  offset grew with z), then the writer of those vertices (a hook on every function, the
  innermost that changed them).
- 0x4142e4 waits 64 vertical retraces (grSstVRetraceOn off, then on): a 60 Hz clock of our
  own in glide.rs.
- Glide's colour format: grSstWinOpen(..., cFormat 1 = ABGR, ...). Constant, clear, fog and
  chroma key colours are given in it (gauge needles 0xff141480 = dark red).
- Skid marks: one grey YIQ_422 texture (64x32, downloaded before its NCC table, so black at
  download: `recolour` must run again at the NCC conversion). Drawn with alpha = texture
  alpha, i.e. opaque on a real Voodoo too; the port gives it alpha (better than the original).
  Its pieces overlap (saw-tooth): a stencil keeps each pixel darkened once.
- Finding what draws a thing: tint every textured draw by its TMU address
  (constant colour, `cc = [1,0,1,2,0]`), take a shot, look the colour up in the log.
- Imports added in win32: mmio (read and write, `platform/mmio.rs`), acmMetrics,
  joyGetNumDevs, Dos/FileTime conversion, WriteProfileStringA, grSstVRetraceOn,
  grErrorSetCallback, grTexNCCTable.
- Switches are command-line options now (`recomp::config::env` reads `--name=value` or
  `--name`; `--trace-api`, `--shot=...`, `--input=...`, `--dd-log`, `--background`). No
  environment variable is read. The EXE's path is the first argument that is not an option.
