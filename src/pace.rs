//! The game's pace: its pictures, its main loop and its waits for the vertical retrace.
//!
//! - Pictures: the game opens Glide at 60 Hz (grSstWinOpen's refresh 0) and swaps with
//!   grBufferSwap(1), which waits for a retrace: on a Voodoo it never drew more than 60
//!   pictures a second. Each picture waits for its turn here (`picture`, from
//!   `GlideExt::before_shown`), within the port's own vsync and frame limit.
//! - The main loop (WinMain, 0x43f0c3) runs a pass of the game (`GAME_PASS`) whenever no window
//!   message waits. In the race a pass is a picture; on the title screens and in the menus it
//!   only looks at the clock and comes straight back: a core busy all the time (~470 000 passes
//!   in 10 s). A pass starts at most once a millisecond (the game's clock, timeGetTime, counts
//!   whole milliseconds).
//! - Retraces: two waits poll grSstVRetraceOn (0x4142e4 waits 64 of them on the title screens,
//!   0x41d135 one), ~100 000 calls in the first 15 s. Each waits for the retrace to end, then
//!   for the next to start. Its thunk (`VRETRACE`, called from these waits only) sleeps through
//!   the second part instead of saying "not yet".

use recomp::rt::{Cpu, EAX, ESP, call_original};
use recomp::ver::Us;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use win32::platform::{frame_limit, tween, without_turn};

/// The shortest time between two pictures: one retrace of the game's 60 Hz screen.
const RETRACE: Duration = Duration::from_nanos(16_666_667);
/// How long a retrace lasts (grSstVRetraceOn says 1 for that long).
const IN_RETRACE: Duration = Duration::from_millis(1);
/// The shortest time between the starts of two passes of the main loop.
const SHORTEST_PASS: Duration = Duration::from_millis(1);

/// A pass of the game: the front end's screen or a race picture.
pub const GAME_PASS: Us = Us(0x43d20e);
/// The game's thunk of grSstVRetraceOn.
pub const VRETRACE: Us = Us(0x4525be);
/// Where the waits ask for a retrace's start (`while (!grSstVRetraceOn())`).
const WAIT_FOR_START: [Us; 2] = [Us(0x414318), Us(0x41d15c)];

static PICTURES: tween::Pacer = tween::Pacer::new();

/// A Glide picture is done: wait for its turn.
pub fn picture() {
    without_turn(|| frame_limit::pace(&PICTURES, RETRACE));
}

pub fn game_pass(c: &mut Cpu) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let last = *LAST.lock().unwrap();
    if let Some(due) = last.map(|t| t + SHORTEST_PASS) {
        if Instant::now() < due {
            without_turn(|| tween::sleep_until(due));
        }
    }
    *LAST.lock().unwrap() = Some(Instant::now());
    call_original(c, GAME_PASS.at());
}

/// grSstVRetraceOn, as the waits use it: whether a retrace is on (a 60 Hz clock of our own,
/// the first millisecond of each period). A wait for a retrace's start sleeps until it comes.
pub fn vretrace(c: &mut Cpu) {
    static START: OnceLock<Instant> = OnceLock::new();
    let start = *START.get_or_init(Instant::now);
    let since = start.elapsed();
    let into = Duration::from_nanos((since.as_nanos() % RETRACE.as_nanos()) as u64);
    let ret = win32::platform::mem().rd32(c.r[ESP]);
    let on = if into < IN_RETRACE {
        true
    } else if WAIT_FOR_START.iter().any(|a| a.at() == ret) {
        let next = start + since - into + RETRACE;
        without_turn(|| tween::sleep_until(next));
        true
    } else {
        false
    };
    c.r[EAX] = on as u32;
    c.r[ESP] += 4;
}
