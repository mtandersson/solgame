//! One result per command across AT-SPI, VoiceOver and the browser.
pub mod scene;

#[cfg(all(screen_reader, target_os = "linux"))]
mod linux;
#[cfg(all(screen_reader, target_os = "linux"))]
pub use linux::Reader;

#[cfg(all(screen_reader, target_os = "macos"))]
mod macos;

pub const ENABLED: bool = cfg!(screen_reader);
#[derive(PartialEq, Eq)]
pub enum View {
    Board(String),
    Dialog(&'static str),
}

#[cfg(screen_reader)]
#[derive(Default)]
struct Output {
    previous: Option<View>,
    suffix: bool,
}

#[cfg(screen_reader)]
impl Output {
    fn changed(&mut self, current: View, repeat: bool) -> Option<(&View, bool)> {
        if self.previous.as_ref() == Some(&current) {
            if !repeat || !matches!(current, View::Board(_)) {
                return None;
            }
            // Alternate an unspoken word joiner for consecutive identical results.
            self.suffix = !self.suffix;
        } else {
            self.suffix = false;
        }
        Some((self.previous.insert(current), self.suffix))
    }
}

#[cfg(all(screen_reader, not(target_os = "linux")))]
pub struct Reader(Output);

#[cfg(all(screen_reader, not(target_os = "linux")))]
impl Reader {
    pub fn new() -> Self {
        Self(Output::default())
    }

    pub fn update(&mut self, focused: bool, repeat: bool, view: impl FnOnce() -> View) {
        if !focused {
            return;
        }
        #[cfg(target_os = "macos")]
        let Some(window) = macos::voiceover_window() else {
            self.0 = Output::default();
            return;
        };
        let Some((current, _suffix)) = self.0.changed(view(), repeat) else {
            return;
        };
        let text = match current {
            View::Board(text) => text.as_str(),
            View::Dialog(title) => title,
        };
        #[cfg(target_os = "macos")]
        macos::announce(&window, text);
        #[cfg(target_arch = "wasm32")]
        if _suffix {
            solgame_app::platform::announce(&format!("{text}\u{2060}"));
        } else {
            solgame_app::platform::announce(text);
        }
    }
}

#[cfg(not(screen_reader))]
pub use disabled::Reader;

#[cfg(not(screen_reader))]
mod disabled {
    use super::View;
    pub struct Reader;
    impl Reader {
        pub fn new() -> Self {
            Self
        }
        pub fn update(&mut self, _focused: bool, _repeat: bool, _view: impl FnOnce() -> View) {}
    }
    #[test]
    fn disabled_reader_never_builds_a_view() {
        Reader::new().update(true, true, || panic!("unexpected announcement"));
    }
}
