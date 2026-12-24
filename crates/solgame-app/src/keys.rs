//! Keys that mean the same in every dialog.
use macroquad::prelude::*;

/// Enter, on the main keys or the number pad.
pub fn confirm() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter)
}

pub fn shift() -> bool {
    is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)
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
