//! What the browser does differently from a desktop: clocks, identity, copying
//! and sound output. The browser functions are supplied by `web/index.html`.
use std::time::SystemTime;

/// Whether this build can keep files between launches. The browser version
/// cannot yet, so it must not offer to save or resume.
pub const PERSISTENT: bool = !cfg!(target_arch = "wasm32");

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::SystemTime;
    pub use std::time::Instant;

    pub fn wall_clock() -> SystemTime {
        SystemTime::now()
    }

    /// Tells attempts apart that start at the same time in two running copies.
    pub fn process_id() -> u32 {
        std::process::id()
    }

    pub fn copy(text: &str) {
        macroquad::miniquad::window::clipboard_set(text);
    }

    pub fn copied() -> Option<bool> {
        Some(true)
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::SystemTime;
    use std::{
        ops::{Add, Sub},
        sync::OnceLock,
        time::{Duration, UNIX_EPOCH},
    };

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn solgame_monotonic_ms() -> f64;
        fn solgame_wall_ms() -> f64;
        fn solgame_random() -> u32;
        fn solgame_copy(text: *const u8, len: usize);
        /// 0 while the browser decides, 1 when copied, 2 when refused.
        fn solgame_copied() -> u32;
        fn solgame_play(pcm: *const u8, len: usize, rate: u32);
        fn solgame_fullscreen() -> u32;
        fn solgame_in_progress(active: u32);
    }

    // SAFETY (every call below): the page defines these functions before it
    // starts the program, and reads passed memory only during the call.

    /// `std::time::Instant` panics here because the target has no clock.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Instant(Duration);

    impl Instant {
        pub fn now() -> Self {
            Self(millis(unsafe { solgame_monotonic_ms() }))
        }
        pub fn elapsed(self) -> Duration {
            Self::now().saturating_duration_since(self)
        }
        pub fn saturating_duration_since(self, earlier: Self) -> Duration {
            self.0.saturating_sub(earlier.0)
        }
    }
    impl Add<Duration> for Instant {
        type Output = Self;
        fn add(self, by: Duration) -> Self {
            Self(self.0 + by)
        }
    }
    impl Sub<Duration> for Instant {
        type Output = Self;
        fn sub(self, by: Duration) -> Self {
            Self(self.0 - by)
        }
    }

    fn millis(ms: f64) -> Duration {
        Duration::try_from_secs_f64(ms / 1000.).unwrap_or_default()
    }

    pub fn wall_clock() -> SystemTime {
        UNIX_EPOCH + millis(unsafe { solgame_wall_ms() })
    }

    /// There are no processes, so each page load draws a random number.
    pub fn process_id() -> u32 {
        static ID: OnceLock<u32> = OnceLock::new();
        *ID.get_or_init(|| unsafe { solgame_random() })
    }

    pub fn copy(text: &str) {
        unsafe { solgame_copy(text.as_ptr(), text.len()) };
    }

    /// Whether the last copy worked; `None` until the browser has answered.
    pub fn copied() -> Option<bool> {
        match unsafe { solgame_copied() } {
            0 => None,
            answer => Some(answer == 1),
        }
    }

    /// Play signed 16-bit little-endian mono samples.
    pub fn play(pcm: &[u8], rate: u32) {
        unsafe { solgame_play(pcm.as_ptr(), pcm.len(), rate) };
    }

    /// Escape leaves fullscreen without telling the program.
    pub fn fullscreen() -> bool {
        unsafe { solgame_fullscreen() != 0 }
    }

    /// Let the page ask before closing while a deal would be lost.
    pub fn in_progress(active: bool) {
        unsafe { solgame_in_progress(active.into()) };
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;
#[cfg(target_arch = "wasm32")]
pub use web::*;
