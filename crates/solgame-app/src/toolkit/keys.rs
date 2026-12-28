//! Keys that mean the same in every dialog.
use super::*;

/// Enter, on the main keys or the number pad.
pub fn confirm() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter)
}

use macroquad::miniquad::KeyMods;

/// Snapshot each key's modifiers, not the modifier state at the end of an
/// idle-paced frame. A complete Ctrl+Z or Shift+Tab can arrive in one poll.
/// Keep held-key queries (panning, inspection) physical and browser behavior
/// unchanged. The existing one-command-per-frame policy still applies.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct FrameModifiers {
    presses: Vec<(KeyCode, KeyMods)>,
    controls: [bool; 2],
    right_control: Option<bool>,
}

#[cfg(not(target_arch = "wasm32"))]
impl FrameModifiers {
    fn begin(&mut self) {
        self.presses.clear();
        self.right_control = None;
    }
    fn down(&mut self, key: KeyCode, mods: KeyMods, repeat: bool) {
        self.control_edge(key, true);
        if !repeat && self.press(key).is_none() {
            self.presses.push((key, mods));
        }
    }
    fn control_edge(&mut self, key: KeyCode, down: bool) {
        match key {
            KeyCode::LeftControl => self.controls[0] = down,
            KeyCode::RightControl => self.controls[1] = down,
            _ => {}
        }
    }
    fn press(&self, key: KeyCode) -> Option<KeyMods> {
        self.presses
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, m)| *m)
    }
    fn right_down(&mut self) {
        self.right_control
            .get_or_insert(self.controls.iter().any(|&down| down));
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static FRAME_MODIFIERS: std::cell::RefCell<FrameModifiers> = Default::default();
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn begin_frame() {
    FRAME_MODIFIERS.with_borrow_mut(FrameModifiers::begin);
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn focus_lost() {
    FRAME_MODIFIERS.with_borrow_mut(|m| *m = FrameModifiers::default());
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn key_down(key: KeyCode, mods: KeyMods, repeat: bool) {
    FRAME_MODIFIERS.with_borrow_mut(|m| m.down(key, mods, repeat));
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn key_up(key: KeyCode) {
    FRAME_MODIFIERS.with_borrow_mut(|m| m.control_edge(key, false));
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn right_down() {
    FRAME_MODIFIERS.with_borrow_mut(FrameModifiers::right_down);
}

fn held_control() -> bool {
    is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)
}

pub(crate) fn modifiers(key: KeyCode) -> KeyMods {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(mods) = FRAME_MODIFIERS.with_borrow(|m| m.press(key)) {
        return mods;
    }
    #[cfg(target_arch = "wasm32")]
    let _ = key;
    KeyMods {
        ctrl: held_control(),
        shift: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
        alt: is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt),
        logo: is_key_down(KeyCode::LeftSuper) || is_key_down(KeyCode::RightSuper),
    }
}

pub(crate) fn right_control() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(ctrl) = FRAME_MODIFIERS.with_borrow(|m| m.right_control) {
        return ctrl;
    }
    held_control()
}

pub fn shift() -> bool {
    modifiers(KeyCode::Tab).shift
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn batched_shortcuts_keep_their_own_modifiers_and_right_press_state() {
    let mut m = FrameModifiers::default();
    let ctrl = KeyMods {
        ctrl: true,
        ..Default::default()
    };
    let redo = KeyMods {
        ctrl: true,
        shift: true,
        ..Default::default()
    };
    m.down(KeyCode::LeftControl, KeyMods::default(), false);
    m.down(KeyCode::Z, redo, false);
    m.right_down();
    m.control_edge(KeyCode::LeftControl, false);
    m.down(KeyCode::P, KeyMods::default(), false);
    m.down(KeyCode::Z, KeyMods::default(), true);
    assert_eq!(m.press(KeyCode::Z), Some(redo));
    assert_eq!(m.press(KeyCode::P), Some(KeyMods::default()));
    assert_eq!(m.right_control, Some(true));
    m.begin();
    assert_eq!(m.press(KeyCode::Z), None);
    assert_eq!(m.right_control, None);
    m.down(KeyCode::RightControl, ctrl, false);
    m.begin();
    m.right_down();
    m.control_edge(KeyCode::RightControl, false);
    assert_eq!(m.right_control, Some(true));
    m.begin();
    m.right_down();
    assert_eq!(m.right_control, Some(false));
}

/// The text typed since the last frame.
pub fn typed() -> String {
    std::iter::from_fn(get_char_pressed)
        .filter(|&c| is_text(c))
        .collect()
}

/// Forget what was typed where nothing takes text, or it turns up later.
pub fn discard_typed() {
    while get_char_pressed().is_some() {}
}

/// Some systems report arrows and function keys as characters for private use.
fn is_text(c: char) -> bool {
    !c.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&c)
}

#[test]
fn arrows_and_function_keys_are_not_text() {
    assert!("aÅ7 é–".chars().all(is_text));
    assert!(!['\n', '\u{8}', '\u{f700}', '\u{f704}']
        .into_iter()
        .any(is_text));
}
