//! Macroquad's built-in widgets, which the game does not use, put an empty text
//! on the clipboard in every frame while Ctrl+C or Ctrl+X is down. Put back what
//! was there. On Linux `native` serves the text itself and needs none of this.
use macroquad::prelude::{is_key_down, is_key_pressed, KeyCode};
use solgame_app::platform;
use std::sync::Mutex;

/// The text the clipboard should still hold while Ctrl stays down.
static KEPT: Mutex<Keeper> = Mutex::new(Keeper(None));

struct Keeper(Option<String>);

/// The keys this frame, as Macroquad's widgets see them.
#[derive(Clone, Copy, Default)]
struct Keys {
    ctrl_pressed: bool,
    ctrl: bool,
    copy_or_cut: bool,
}

impl Keys {
    fn now() -> Self {
        use KeyCode::{LeftControl, RightControl, C, X};
        Self {
            ctrl_pressed: is_key_pressed(LeftControl) || is_key_pressed(RightControl),
            ctrl: is_key_down(LeftControl) || is_key_down(RightControl),
            copy_or_cut: [C, X].iter().any(|&k| is_key_down(k) || is_key_pressed(k)),
        }
    }
}

impl Keeper {
    /// The text to put back this frame, if the clipboard was just emptied.
    fn frame(&mut self, keys: Keys, read: impl FnOnce() -> Option<String>) -> Option<&str> {
        if !keys.ctrl {
            self.0 = None;
        } else if keys.copy_or_cut {
            if self.0.is_some() && read().is_none_or(|text| text.is_empty()) {
                return self.0.as_deref();
            }
        } else if keys.ctrl_pressed && READS_OTHERS {
            self.0 = read().filter(|text| !text.is_empty());
        }
        None
    }
}

/// macOS may ask the player for permission when a program reads what another
/// one copied, so there only the game's own copies are put back.
const READS_OTHERS: bool = !cfg!(target_os = "macos");

/// Keep a text the game has just copied.
pub fn remember(text: &str) {
    if let Ok(mut kept) = KEPT.lock() {
        kept.0 = Some(text.to_owned());
    }
}

/// Call once a frame, before the game reads its keys.
pub fn restore() {
    if let Ok(mut kept) = KEPT.lock() {
        let read = macroquad::miniquad::window::clipboard_get;
        if let Some(text) = kept.frame(Keys::now(), read) {
            platform::copy(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: Keys = Keys {
        ctrl_pressed: false,
        ctrl: true,
        copy_or_cut: false,
    };
    const CHORD: Keys = Keys {
        copy_or_cut: true,
        ..CTRL
    };

    fn holds(text: &str) -> impl FnOnce() -> Option<String> + '_ {
        move || Some(text.to_owned())
    }

    #[test]
    fn a_copy_is_put_back_for_as_long_as_the_keys_are_held() {
        let mut kept = Keeper(Some("deal".into()));
        for _ in 0..3 {
            assert_eq!(kept.frame(CHORD, holds("")), Some("deal"));
        }
        assert_eq!(kept.frame(CHORD, || None), Some("deal"));
        assert_eq!(kept.frame(Keys::default(), holds("")), None);
        assert_eq!(kept.frame(CHORD, holds("")), None, "let go of");
    }

    #[test]
    fn a_text_from_another_program_is_left_alone() {
        let mut kept = Keeper(Some("deal".into()));
        assert_eq!(kept.frame(CHORD, holds("newer")), None);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_shortcut_that_copies_nothing_keeps_what_was_there() {
        let mut kept = Keeper(None);
        let pressed = Keys {
            ctrl_pressed: true,
            ..CTRL
        };
        assert_eq!(kept.frame(pressed, holds("letter")), None);
        assert_eq!(kept.frame(CTRL, || panic!("read once")), None);
        assert_eq!(kept.frame(CHORD, holds("")), Some("letter"));
    }
}
