//! The port's settings menu (F10, and the launcher): the display (the framework's rows:
//! fullscreen, resolution, vsync, frame rate limit, anti-aliasing, textures, frame rate
//! display) and Advanced (display pace). Saved in the game's registry key.

use win32::platform::options::{self, Page};

pub fn pages() -> Vec<Page> {
    vec![
        Page {
            title: "Display",
            rows: vec![
                options::fullscreen(),
                options::window_size(),
                options::vsync(),
                options::max_fps(),
                options::anti_aliasing(),
                options::textures(),
                options::frame_rate_display(),
            ],
        },
        Page {
            title: "Advanced",
            rows: vec![options::display_pace()],
        },
    ]
}
