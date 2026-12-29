//! What the browser does differently from a desktop: clocks, identity, copying
//! and sound output. The browser functions are supplied by `web/index.html`.
use std::time::SystemTime;

/// What closing the page now means for the player. `web/index.html` reads the
/// numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    LosesNothing = 0,
    /// Nothing is lost as long as the browser stores files.
    Kept = 1,
    Loses = 2,
}

/// Bound the private framebuffer without constraining the ordinary desktop.
pub const PRIVATE_GUI_MAX_WIDTH: u16 = 3840;
pub const PRIVATE_GUI_MAX_HEIGHT: u16 = 2160;

/// Its exit code when the player must start Solgame again, as after an import.
pub const PRIVATE_GUI_RESTART: i32 = 75;

/// Whether this is the hidden window whose pictures a terminal shows. The program
/// in the terminal starts it on a private display, with the player's own files.
pub fn offscreen_child() -> bool {
    #[cfg(target_os = "linux")]
    return std::env::var_os("SOLGAME_PRIVATE_GUI_CHILD").is_some_and(|v| v == "1");
    #[cfg(not(target_os = "linux"))]
    false
}

fn moved(time: SystemTime, seconds: i64) -> SystemTime {
    let by = std::time::Duration::from_secs(seconds.unsigned_abs());
    let moved = if seconds < 0 {
        time.checked_sub(by)
    } else {
        time.checked_add(by)
    };
    moved.unwrap_or(time)
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    pub type SystemAudio = crate::audio::NativeAudio;
    pub(crate) fn storage() -> std::sync::Arc<dyn crate::files::Storage> {
        std::sync::Arc::new(crate::files::FileStorage)
    }
    pub const CAN_EXIT: bool = true;
    pub const CAN_DROP_FILES: bool = !cfg!(windows);
    pub const LICENSE_LINES: [&str; 3] = [
        "See LICENSE or share/doc/solgame in the Nix package",
        "Card art: crates/solgame-app/assets/cards/README.md",
        "Fonts: crates/solgame-app/assets/fonts/LICENSE-DejaVu.txt",
    ];
    #[cfg(feature = "window")]
    pub const TAB_KEYS: (macroquad::input::KeyCode, macroquad::input::KeyCode) = {
        use macroquad::input::KeyCode::*;
        (T, W)
    };

    use super::SystemTime;
    pub use std::time::Instant;

    pub fn wall_clock() -> SystemTime {
        SystemTime::now()
    }

    /// `time` moved by the offset of the player's time zone at that time, so that
    /// reading it as UTC gives the local date and time. Only for showing it.
    pub fn local_time(time: SystemTime) -> SystemTime {
        time_in_zone(time, &jiff::tz::TimeZone::system())
    }

    fn time_in_zone(time: SystemTime, zone: &jiff::tz::TimeZone) -> SystemTime {
        let Ok(instant) = jiff::Timestamp::try_from(time) else {
            return time;
        };
        super::moved(time, zone.to_offset(instant).seconds().into())
    }

    #[test]
    fn local_time_uses_the_offset_at_the_deal_start() {
        use std::time::Duration;

        // A fixed rule avoids depending on the test machine's time zone database.
        let zone = jiff::tz::TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap();
        let spring = SystemTime::UNIX_EPOCH + Duration::from_secs(1_710_054_000);
        let before = spring - Duration::from_millis(1);
        assert_eq!(
            time_in_zone(before, &zone),
            before - Duration::from_secs(5 * 3600)
        );
        assert_eq!(
            time_in_zone(spring, &zone),
            spring - Duration::from_secs(4 * 3600)
        );
    }

    /// Tells attempts apart that start at the same time in two running copies.
    pub fn process_id() -> u32 {
        std::process::id()
    }

    pub fn random() -> u64 {
        use std::hash::{BuildHasher as _, Hasher as _};
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    }

    #[cfg(feature = "window")]
    pub fn copy(text: &str) {
        macroquad::miniquad::window::clipboard_set(text);
    }

    #[cfg(feature = "window")]
    pub fn copied() -> Option<bool> {
        Some(true)
    }

    /// Ask for the text on the clipboard; [`pasted`] gives it.
    #[cfg(feature = "window")]
    pub fn paste() {}

    /// The answer to [`paste`], or `None` while it is on its way. Without an
    /// answer inside, there is no text or it could not be read.
    #[cfg(feature = "window")]
    pub fn pasted() -> Option<Option<String>> {
        Some(macroquad::miniquad::window::clipboard_get())
    }

    /// Whether files written now are there at the next start.
    pub fn keeps_files() -> bool {
        true
    }

    pub fn open_wikipedia(
        page: &'static str,
        failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) {
        if super::offscreen_child() {
            failed.store(true, std::sync::atomic::Ordering::Relaxed);
            return;
        }
        let broken = failed.clone();
        let open = move || {
            if !open_page(&format!("https://en.wikipedia.org/wiki/{page}")) {
                failed.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        };
        if std::thread::Builder::new().spawn(open).is_err() {
            broken.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Open `address` in the default browser. May wait until that is closed.
    pub fn open_page(address: &str) -> bool {
        let opener = if cfg!(windows) {
            "rundll32.exe"
        } else if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let mut command = std::process::Command::new(opener);
        if cfg!(windows) {
            command.arg("url.dll,FileProtocolHandler");
        }
        // Ctrl+C in our terminal must not close the browser too.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let result = command.arg(address).status();
        result.is_ok_and(|status| status.success())
    }

    /// Start Solgame again as it was started. Call last, once all is saved.
    pub fn restart() {
        // The program in the terminal says it instead: a window started from
        // here would have no terminal.
        if super::offscreen_child() {
            std::process::exit(super::PRIVATE_GUI_RESTART);
        }
        let again = std::env::current_exe().and_then(|program| {
            std::process::Command::new(program)
                .args(std::env::args_os().skip(1))
                .spawn()
        });
        if let Err(error) = again {
            eprintln!("Could not start Solgame again: {error}");
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    pub type SystemAudio = crate::audio::BrowserAudio;
    pub(crate) fn storage() -> std::sync::Arc<dyn crate::files::Storage> {
        crate::files::browser_storage()
    }
    pub const CAN_EXIT: bool = false;
    pub const CAN_DROP_FILES: bool = true;
    pub const LICENSE_LINES: [&str; 3] = [
        "Source and licences: add licenses/ to the page address",
        "They cover Solgame, card art, fonts and libraries.",
        "",
    ];
    #[cfg(feature = "window")]
    pub const TAB_KEYS: (macroquad::input::KeyCode, macroquad::input::KeyCode) = {
        use macroquad::input::KeyCode::*;
        (A, V)
    };

    use super::SystemTime;
    use std::{
        ops::{Add, Sub},
        sync::OnceLock,
        time::{Duration, UNIX_EPOCH},
    };

    #[link(wasm_import_module = "env")]
    // SAFETY: web/index.html supplies these exact imports. Scalar-only calls
    // have no memory preconditions. Pointer imports remain unsafe and private.
    #[expect(unsafe_code)]
    unsafe extern "C" {
        safe fn solgame_monotonic_ms() -> f64;
        safe fn solgame_wall_ms() -> f64;
        /// Seconds that local time is ahead of UTC at a time in milliseconds.
        safe fn solgame_utc_offset(ms: f64) -> f64;
        safe fn solgame_random() -> u32;
        fn solgame_announce(text: *const u8, len: usize);
        fn solgame_copy(text: *const u8, len: usize);
        /// 0 while the browser decides, 1 when copied, 2 when refused.
        safe fn solgame_copied() -> u32;
        safe fn solgame_paste();
        /// The size of the text, -1 while the browser decides, -2 when refused.
        safe fn solgame_pasted_len() -> f64;
        fn solgame_pasted_read(text: *mut u8, len: usize);
        /// Whether painted text can be read back as it was painted.
        safe fn solgame_paints_text() -> u32;
        /// Below zero for a text that runs from right to left.
        fn solgame_text_width(text: *const u8, len: usize, bold: u32, size: f32) -> f32;
        fn solgame_paint_text(
            text: *const u8,
            len: usize,
            bold: u32,
            size: f32,
            scale: f32,
            x: f32,
            y: f32,
            width: u32,
            rgba: *mut u8,
            rgba_len: usize,
        );
        fn solgame_play(pcm: *const u8, len: usize, rate: u32);
        safe fn solgame_fullscreen() -> u32;
        safe fn solgame_prefers_dark() -> u32;
        safe fn solgame_closing(loses: u32);
        // Files the page read from browser storage before it started the program.
        safe fn solgame_saved_count() -> usize;
        safe fn solgame_saved_path_len(index: usize) -> usize;
        safe fn solgame_saved_len(index: usize) -> usize;
        /// Fill both buffers and return the time of the last change.
        fn solgame_saved_read(
            index: usize,
            path: *mut u8,
            bytes: *mut u8,
            path_len: usize,
            len: usize,
        ) -> f64;
        fn solgame_keep(
            path: *const u8,
            path_len: usize,
            bytes: *const u8,
            len: usize,
            ms: f64,
            exclusive: u32,
        );
        fn solgame_forget(path: *const u8, path_len: usize);
        safe fn solgame_keeps_files() -> u32;
        safe fn solgame_restart();
        fn solgame_wikipedia(page: *const u8, len: usize) -> u32;
        fn solgame_download(name: *const u8, name_len: usize, bytes: *const u8, len: usize);
        fn solgame_pick(accept: *const u8, len: usize);
        /// Byte count or a negative picker status. Reading consumes the result.
        safe fn solgame_picked_len() -> f64;
        fn solgame_picked_read(bytes: *mut u8, len: usize);
    }

    /// `std::time::Instant` panics here because the target has no clock.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Instant(Duration);

    impl Instant {
        pub fn now() -> Self {
            Self(millis(solgame_monotonic_ms()))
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
        UNIX_EPOCH + millis(solgame_wall_ms())
    }

    /// As on a desktop, in the time zone of the browser.
    pub fn local_time(time: SystemTime) -> SystemTime {
        let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
        super::moved(time, solgame_utc_offset(since.as_secs_f64() * 1000.) as i64)
    }

    /// There are no processes, so each page load draws a random number.
    pub fn process_id() -> u32 {
        static ID: OnceLock<u32> = OnceLock::new();
        *ID.get_or_init(|| solgame_random())
    }

    /// `RandomState` is the same on every visit here.
    pub fn random() -> u64 {
        let half = || u64::from(solgame_random());
        half() << 32 | half()
    }

    #[expect(unsafe_code)]
    pub fn copy(text: &str) {
        // SAFETY: the page decodes this live slice before starting clipboard work.
        unsafe { solgame_copy(text.as_ptr(), text.len()) };
    }

    /// Whether the last copy worked; `None` until the browser has answered.
    pub fn copied() -> Option<bool> {
        match solgame_copied() {
            0 => None,
            answer => Some(answer == 1),
        }
    }

    /// Ask for the text on the clipboard; [`pasted`] gives it.
    pub fn paste() {
        solgame_paste();
    }

    /// The answer to [`paste`], or `None` while the browser asks the player.
    /// Without an answer inside, the text could not be read.
    #[expect(unsafe_code)]
    pub fn pasted() -> Option<Option<String>> {
        let len = solgame_pasted_len();
        if len == -1. {
            return None;
        }
        Some((len >= 0.).then(|| {
            let mut text = vec![0; len as usize];
            // SAFETY: the page checks the exclusive buffer length before copying synchronously.
            unsafe { solgame_pasted_read(text.as_mut_ptr(), text.len()) };
            String::from_utf8_lossy(&text).into_owned()
        }))
    }

    pub fn paints_text() -> bool {
        solgame_paints_text() != 0
    }

    /// The width of the text, and where the caret after its last character stands.
    #[expect(unsafe_code)]
    pub fn text_width(text: &str, bold: bool, size: f32) -> (f32, f32) {
        // SAFETY: the page decodes the text during the borrow.
        let width = unsafe { solgame_text_width(text.as_ptr(), text.len(), bold.into(), size) };
        (width.abs(), width.max(0.))
    }

    /// White text of the size, enlarged by `scale`. It begins at `start` on its
    /// baseline, on a transparent picture.
    #[expect(unsafe_code)]
    pub fn paint_text(
        text: &str,
        bold: bool,
        size: f32,
        scale: f32,
        (width, height): (u16, u16),
        start: crate::geometry::Vec2,
    ) -> Vec<u8> {
        let mut rgba = vec![0; usize::from(width) * usize::from(height) * 4];
        // SAFETY: the page decodes the live text, and checks the length of the
        // exclusive buffer before copying the pixels synchronously.
        unsafe {
            solgame_paint_text(
                text.as_ptr(),
                text.len(),
                bold.into(),
                size,
                scale,
                start.x,
                start.y,
                width.into(),
                rgba.as_mut_ptr(),
                rgba.len(),
            );
        }
        rgba
    }

    /// Play signed 16-bit little-endian mono samples.
    #[expect(unsafe_code)]
    pub fn play(pcm: &[u8], rate: u32) {
        // SAFETY: the page reads the slice into its own audio buffer before returning.
        unsafe { solgame_play(pcm.as_ptr(), pcm.len(), rate) };
    }

    /// Escape leaves fullscreen without telling the program.
    pub fn fullscreen() -> bool {
        solgame_fullscreen() != 0
    }

    pub fn prefers_dark() -> bool {
        solgame_prefers_dark() != 0
    }

    /// Every file kept by an earlier visit: path, content and time of change.
    #[expect(unsafe_code)]
    pub fn saved_files() -> Vec<(String, Vec<u8>, SystemTime)> {
        (0..solgame_saved_count())
            .filter_map(|index| {
                let mut path = vec![0; solgame_saved_path_len(index)];
                let mut bytes = vec![0; solgame_saved_len(index)];
                // SAFETY: both buffers are exclusively borrowed and the page checks their lengths before writing.
                let ms = unsafe {
                    solgame_saved_read(
                        index,
                        path.as_mut_ptr(),
                        bytes.as_mut_ptr(),
                        path.len(),
                        bytes.len(),
                    )
                };
                Some((
                    String::from_utf8(path).ok()?,
                    bytes,
                    UNIX_EPOCH + millis(ms),
                ))
            })
            .collect()
    }

    /// Keep a file for later visits. The page stores everything that changed in
    /// one frame together.
    #[expect(unsafe_code)]
    pub fn keep_file(path: &str, bytes: &[u8], modified: SystemTime, exclusive: bool) {
        let ms = modified
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64()
            * 1000.;
        // SAFETY: the page decodes the path and copies the bytes before storing them.
        unsafe {
            solgame_keep(
                path.as_ptr(),
                path.len(),
                bytes.as_ptr(),
                bytes.len(),
                ms,
                exclusive.into(),
            );
        }
    }

    #[expect(unsafe_code)]
    pub fn forget_file(path: &str) {
        // SAFETY: the page decodes the path during the borrow.
        unsafe { solgame_forget(path.as_ptr(), path.len()) };
    }

    /// Whether files written now are there at the next visit.
    pub fn keeps_files() -> bool {
        solgame_keeps_files() != 0
    }

    #[expect(unsafe_code)]
    pub fn open_wikipedia(
        page: &'static str,
        failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) {
        // SAFETY: the page decodes the static title using its byte length.
        if unsafe { solgame_wikipedia(page.as_ptr(), page.len()) } == 0 {
            failed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Load the page again once every changed file is stored.
    pub fn restart() {
        solgame_restart();
    }

    #[expect(unsafe_code)]
    pub fn download(name: &str, bytes: &[u8]) {
        // SAFETY: the page decodes the name and copies the file before returning.
        unsafe { solgame_download(name.as_ptr(), name.len(), bytes.as_ptr(), bytes.len()) };
    }

    /// Let the player choose a file; `picked` returns it once.
    #[expect(unsafe_code)]
    pub fn pick(accept: &str) {
        // SAFETY: the page decodes the filter before starting the file picker.
        unsafe { solgame_pick(accept.as_ptr(), accept.len()) };
    }

    pub enum Picked {
        File(Vec<u8>),
        Cancelled,
        Unreadable,
        TooLarge,
    }

    #[expect(unsafe_code)]
    pub fn picked() -> Option<Picked> {
        let len = solgame_picked_len();
        match len {
            -1. => None,
            -2. => Some(Picked::Cancelled),
            -3. => Some(Picked::TooLarge),
            n if (0.0..=crate::backup::MAX_BYTES as f64).contains(&n) => {
                let mut bytes = vec![0; n as usize];
                // SAFETY: the page checks the exclusive buffer length before copying synchronously.
                unsafe { solgame_picked_read(bytes.as_mut_ptr(), bytes.len()) };
                Some(Picked::File(bytes))
            }
            _ => Some(Picked::Unreadable),
        }
    }

    #[expect(unsafe_code)]
    pub fn announce(text: &str) {
        // SAFETY: the page decodes this UTF-8 slice synchronously and retains no pointer.
        unsafe { solgame_announce(text.as_ptr(), text.len()) };
    }

    /// Let the page ask before closing when something would be lost.
    pub fn closing(closing: super::Closing) {
        solgame_closing(closing as u32);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;
#[cfg(target_arch = "wasm32")]
pub use web::*;
