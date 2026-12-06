//! The race camera's moves by logic time, not by picture.
//!
//! The race's logic runs at fixed steps (about 35 a second, `0x43d8f9` counts them out of the
//! clock), several or none in a picture; the camera (`RACE_CAMERA`) runs once a picture. Some
//! of its views move by a fixed amount at each call: the start's fly-around turns the camera
//! round the car (+0x400, +0x1000) and the last part of it pulls the camera in (distance -0x3700:
//! from view 11's 3800 to the chase view's 1600 in the part's 40 logic steps). Made for one call
//! a logic step, at 60 pictures a second the distance went down to almost nothing: after the
//! start the chase camera sat right above the car and stayed there (more or fewer pictures in
//! those 1.1 s: a little behind, right above, or in front). Each move is scaled here by the
//! logic time since the last picture (whole steps plus the fraction the game interpolates by),
//! so the fly-around ends where it was made to at any frame rate.

use recomp::rt::{Cpu, call_original};
use recomp::ver::Us;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use win32::platform::mem;

/// The start's countdown and fly-around, run once each logic step.
pub const LOGIC_STEP: Us = Us(0x41f056);
/// The race camera of a picture: the view's moves, then the camera's place and matrix.
pub const RACE_CAMERA: Us = Us(0x40840a);

/// The camera's turn round the car and its distance behind it (fixed point, 8 bits fraction).
const TURN: Us = Us(0x46edfc);
const DISTANCE: Us = Us(0x46edd0);
/// The view (0..6 the player's, 8..11 the start's fly-around).
const VIEW: Us = Us(0x46eddc);
/// The countdown of the fly-around's parts (-1 when the race runs).
const COUNTDOWN: Us = Us(0x76b754);
/// The fraction of the next logic step (float 0..1), the pictures' interpolation.
const ALPHA: Us = Us(0x45accc);
const REPLAY: Us = Us(0x45bc28);
const REPLAY_VIEW: Us = Us(0x46ee04);
const FINISH: Us = Us(0x76b740);
const MODE: Us = Us(0x45bc24);

/// Logic steps run so far.
static STEPS: AtomicU32 = AtomicU32::new(0);
/// The logic time (in steps) at the last picture's camera.
static LAST: Mutex<Option<f64>> = Mutex::new(None);

pub fn logic_step(c: &mut Cpu) {
    STEPS.fetch_add(1, Ordering::Relaxed);
    call_original(c, LOGIC_STEP.at());
}

pub fn race_camera(c: &mut Cpu) {
    let m = mem();
    let alpha = f32::from_bits(m.rd32(ALPHA.at())).clamp(0.0, 1.0) as f64;
    let now = STEPS.load(Ordering::Relaxed) as f64 + alpha;
    // at most the game's own limit of steps in a picture
    let elapsed = LAST
        .lock()
        .unwrap()
        .replace(now)
        .map_or(1.0, |last| (now - last).clamp(0.0, 16.0));
    if let Some((var, step)) = move_of_view() {
        // the game adds `step` itself: set it up so that the sum is the scaled move
        let a = var.at();
        let scaled = (step as f64 * elapsed).round() as i32;
        m.wr32(a, (m.rd32(a) as i32).wrapping_add(scaled - step) as u32);
    }
    call_original(c, RACE_CAMERA.at());
}

/// What `RACE_CAMERA` moves by a fixed amount in its current view: the variable and the
/// amount (as the game decides it, 0x40840a).
fn move_of_view() -> Option<(Us, i32)> {
    let m = mem();
    let rd = |a: Us| m.rd32(a.at());
    if rd(REPLAY) == 1 {
        return (rd(REPLAY_VIEW) == 1).then_some((TURN, 0x400));
    }
    if rd(FINISH) != u32::MAX {
        return Some((TURN, 0x400));
    }
    if rd(COUNTDOWN) == u32::MAX || rd(MODE) == 0xc {
        return None;
    }
    match rd(VIEW).wrapping_sub(8) {
        0 => Some((TURN, 0x400)),
        1 | 2 => Some((TURN, 0x1000)),
        3 => Some((DISTANCE, -0x3700)),
        _ => None,
    }
}
