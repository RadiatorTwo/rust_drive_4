# Test Drive 4 in Rust

Test Drive 4 (YEAR) recompiled to native code: your own copy of the game's EXE is translated to
the machine code of your computer when the program starts, and Windows and DirectX are
replaced by Rust code (OpenGL, winit, cpal, gilrs). Runs on 64-bit Windows and Linux.

Built with [recomp_kit](https://github.com/RadiatorTwo/recomp_kit).

## Playing

You need the PC version of the game. Download the release, unpack it, and put your CD image
(.iso or .bin) next to `rust_drive_4.exe` or copy the CD into `game_files` (see
`game_files/README.txt`). Start `rust_drive_4-launcher.exe`
(settings, backups, Play) or `rust_drive_4.exe`.

## Building

```text
cargo build --release
cargo build --release --manifest-path launcher/Cargo.toml
```

## License

MIT (the code here). The game and its files belong to their owners and are not part of this
project.
