//! What the dialogs need from the graphics library, and the only place where
//! their part of the program names it. Another library or a system of its own
//! has to offer these same names. Text and the shapes of the game are drawn by
//! `art`, and `viewport` places a dialog in the window.
pub use macroquad::prelude::{
    draw_circle, draw_circle_lines, draw_line, draw_rectangle, draw_rectangle_lines, draw_triangle,
    get_char_pressed, get_dropped_files, get_frame_time, get_keys_pressed, get_time, is_key_down,
    is_key_pressed, is_mouse_button_pressed, mouse_position, mouse_wheel, screen_height,
    screen_width, vec2, Color, KeyCode, MouseButton, Rect, Vec2, BLACK, LIGHTGRAY, WHITE,
};
