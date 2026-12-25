//! The shared look of non-game screens (#459): one panel, button, rule and
//! focus ring, all drawn from the window palette so every style and high
//! contrast apply. Layout and input stay with each dialog.
use crate::toolkit::*;
use crate::{
    art::{centered, plate, rgb},
    palette::{palette, Palette},
    screen_reader::scene,
};

/// Dims the table behind a modal dialog. A hint of a dark table's pattern must
/// still show through (#1109).
pub const SCRIM: Color = Color::new(0.03, 0.06, 0.04, 0.4);

/// A bordered panel.
pub fn panel(r: Rect) {
    scene::cover();
    plate(r, 6., rgb(palette().border));
    plate(
        Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 2.),
        5.,
        rgb(palette().surface),
    );
}

/// A thin horizontal divider.
pub fn rule(x: f32, y: f32, w: f32) {
    draw_line(x, y, x + w, y, 1., rgb(palette().border));
}

/// Which control the keyboard acts on, drawn just outside it.
pub fn focus_ring(r: Rect) {
    scene::button(r, true);
    outline(r);
}

/// The ring by itself, where a larger part has the focus.
pub fn outline(r: Rect) {
    draw_rectangle_lines(
        r.x - 3.,
        r.y - 3.,
        r.w + 6.,
        r.h + 6.,
        2.,
        rgb(palette().accent),
    );
}

/// A push button. `primary` marks the dialog's main action.
pub fn button(r: Rect, label: &str, size: f32, primary: bool, focused: bool, mouse: Vec2) {
    let hover = r.contains(mouse);
    if focused {
        focus_ring(r);
    }
    scene::button(r, false);
    let filled = primary || hover;
    plate(
        r,
        4.,
        rgb(if filled {
            palette().button
        } else {
            palette().bar
        }),
    );
    if primary && hover {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., rgb(palette().selected));
    }
    centered(
        label,
        r.center().x,
        (r.center().y + size / 3.).floor(),
        size,
        if filled { WHITE } else { rgb(palette().ink) },
    );
}

/// Red for warnings and red suits, readable on this palette's surface.
pub fn red(p: Palette) -> u32 {
    let light = (p.surface >> 8) & 255 > 127;
    if light {
        0xa22d3d
    } else {
        0xff9c94
    }
}

#[test]
fn red_and_button_text_are_readable_in_every_style() {
    use crate::palette::{contrast, Style, HIGH_CONTRAST};
    for p in Style::ALL
        .into_iter()
        .flat_map(|style| [false, true].map(|dark| style.colors(dark)))
        .chain([HIGH_CONTRAST])
    {
        assert!(contrast(red(p), p.surface) >= 4.5);
        assert!(contrast(0xffffff, p.button) >= 4.5);
        assert!(contrast(p.ink, p.bar) >= 4.5);
    }
}
