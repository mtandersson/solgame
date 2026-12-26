//! What the dialogs need from the graphics library, and the only place where
//! their part of the program names it. Another library or a system of its own
//! has to offer these same names. Text and the shapes of the game are drawn by
//! `art`, and `viewport` places a dialog in the window.
pub use macroquad::prelude::{
    draw_circle, draw_circle_lines, draw_line, draw_rectangle, draw_rectangle_lines, draw_triangle,
    get_char_pressed, get_frame_time, get_keys_pressed, get_time, is_key_down, is_key_pressed,
    is_mouse_button_pressed, mouse_position, mouse_wheel, screen_height, screen_width, vec2, Color,
    KeyCode, MouseButton, Rect, Vec2, BLACK, LIGHTGRAY, WHITE,
};

/// The file dropped on the window, if any. Solgame does not take dropped files
/// on Windows: the player chooses them in the dialog's list.
pub fn dropped_file() -> Option<macroquad::prelude::DroppedFile> {
    if cfg!(windows) {
        return None;
    }
    macroquad::prelude::get_dropped_files().into_iter().next()
}
