//! Test Drive 4 recompiled to native code with recomp_kit.
//!
//! ```text
//! rust_drive_4 [path to the EXE]     the game (default: game_files next to the program)
//! ```

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    win32::run(&rust_drive_4::GAME)
}
