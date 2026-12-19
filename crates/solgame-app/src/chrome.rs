//! Window chrome: a toolbar of icon buttons across the top and a status bar at the bottom.
//! Every button is a fixed slot, so hit testing is the same for every game.
use crate::art::{centered, rgb, words};
use macroquad::prelude::*;

const X0: f32 = 14.;
const PITCH: f32 = 74.;
const Y: f32 = 12.;
pub const HEIGHT: f32 = 62.;
const WIDTH: f32 = 70.;
/// Header band height; game boards start below it.
pub const HEADER: f32 = 87.;
pub const STATUS_TOP: f32 = 665.;

const BAR: u32 = 0xeef3f9;
const INK: u32 = 0x1b2430;
const MUTED: u32 = 0x55606e;
const BORDER: u32 = 0xc3cfdd;
const ICON: u32 = 0x2a5ea8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    // Slot order is the declaration order. Buttons every game shows come first,
    // then those only some games offer, so a game never has a gap in its toolbar.
    Games,
    Save,
    Resume,
    Help,
    Look,
    New,
    Replay,
    Undo,
    History,
    Change,
    Auto,
    Finish,
    Draw,
}

impl Tool {
    const fn index(self) -> usize {
        self as usize
    }

    pub const fn rect(self) -> Rect {
        Rect::new(X0 + PITCH * self.index() as f32, Y, WIDTH, HEIGHT)
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Games => "Games",
            Self::Change => "Change",
            Self::New => "New",
            Self::Replay => "Replay",
            Self::Undo => "Undo",
            Self::Finish => "Finish",
            Self::Auto => "Auto",
            Self::Draw => "Draw",
            Self::History => "History",
            Self::Look => "Look",
            Self::Save => "Save",
            Self::Resume => "Continue",
            Self::Help => "Help",
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Games => "F10",
            Self::Change => "F9",
            Self::New => "N",
            Self::Replay => "R",
            Self::Undo => "U",
            Self::Finish => "F8",
            Self::Auto => "F7",
            Self::Draw => "F6",
            Self::History => "F5",
            Self::Look => "A",
            Self::Save => "F11",
            Self::Resume => "F12",
            Self::Help => "F1",
        }
    }
}

/// Paint the header band behind the toolbar.
pub fn header() {
    let v = crate::viewport::visible();
    draw_rectangle(v.x, v.y, v.w, HEADER - v.y, rgb(BAR));
    draw_line(v.x, HEADER, v.x + v.w, HEADER, 1., rgb(BORDER));
}

/// One toolbar button. `label` replaces the default caption (for toggles and
/// confirmations); `hot` marks a pressed or pending state.
pub fn button(tool: Tool, label: Option<&str>, hot: bool, mouse: Vec2) {
    let r = tool.rect();
    let hover = r.contains(mouse);
    if hot || hover {
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if hot {
                Color::new(0.24, 0.47, 0.82, 0.24)
            } else {
                Color::new(0.24, 0.47, 0.82, 0.14)
            },
        );
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., Color::new(0.24, 0.47, 0.82, 0.55));
    }
    glyph(tool, r.x + r.w / 2., r.y + 20.);
    centered(
        label.unwrap_or(tool.label()),
        r.x + r.w / 2.,
        r.y + 43.,
        14.,
        rgb(INK),
    );
    centered(tool.key(), r.x + r.w / 2., r.y + 57., 11., rgb(MUTED));
}

fn glyph(tool: Tool, cx: f32, cy: f32) {
    let c = rgb(ICON);
    let line =
        |ax: f32, ay: f32, bx: f32, by: f32| draw_line(cx + ax, cy + ay, cx + bx, cy + by, 2., c);
    match tool {
        Tool::New => {
            line(-6., 0., 6., 0.);
            line(0., -6., 0., 6.);
        }
        Tool::Replay => {
            draw_circle_lines(cx, cy, 7., 2., c);
            draw_triangle(
                vec2(cx - 11., cy - 6.),
                vec2(cx - 3., cy - 6.),
                vec2(cx - 7., cy + 1.),
                c,
            );
        }
        Tool::Undo => {
            line(-8., 0., 8., 0.);
            line(-8., 0., -2., -6.);
            line(-8., 0., -2., 6.);
        }
        Tool::Finish | Tool::Auto => {
            draw_triangle(
                vec2(cx - 8., cy - 7.),
                vec2(cx - 8., cy + 7.),
                vec2(cx, cy),
                c,
            );
            draw_triangle(vec2(cx, cy - 7.), vec2(cx, cy + 7.), vec2(cx + 8., cy), c);
        }
        Tool::Draw => {
            draw_rectangle_lines(cx - 7., cy - 9., 11., 15., 2., c);
            draw_rectangle_lines(cx - 3., cy - 5., 11., 15., 2., c);
        }
        Tool::Games | Tool::Change => {
            for (dx, dy) in [(-8., -8.), (1., -8.), (-8., 1.), (1., 1.)] {
                draw_rectangle_lines(cx + dx, cy + dy, 7., 7., 2., c);
            }
        }
        Tool::History => {
            line(-8., 8., 8., 8.);
            for (x, h) in [(-6., 8.), (-1., 16.), (4., 11.)] {
                draw_rectangle(cx + x, cy + 8. - h, 4., h, c);
            }
        }
        Tool::Look => {
            line(-8., -4., 8., -4.);
            line(-8., 4., 8., 4.);
            draw_circle(cx - 3., cy - 4., 3., c);
            draw_circle(cx + 3., cy + 4., 3., c);
        }
        Tool::Save => {
            draw_rectangle_lines(cx - 8., cy - 8., 16., 16., 2., c);
            draw_rectangle(cx - 4., cy - 8., 8., 5., c);
        }
        Tool::Resume => {
            draw_rectangle_lines(cx - 8., cy - 8., 16., 16., 2., c);
            draw_triangle(
                vec2(cx - 3., cy - 5.),
                vec2(cx - 3., cy + 5.),
                vec2(cx + 5., cy),
                c,
            );
        }
        Tool::Help => {
            draw_circle_lines(cx, cy, 9., 2., c);
            centered("?", cx, cy + 5., 15., c);
        }
    }
}

/// Bottom status bar: the game and deal on the left, a pointer to help on the right.
pub fn status(lead: &str) {
    let v = crate::viewport::visible();
    draw_rectangle(v.x, STATUS_TOP, v.w, v.y + v.h - STATUS_TOP, rgb(BAR));
    draw_line(v.x, STATUS_TOP, v.x + v.w, STATUS_TOP, 1., rgb(BORDER));
    words(lead, v.x + 14., STATUS_TOP + 14., 14., rgb(INK));
    let hint = "F1 Shortcuts";
    words(
        hint,
        v.x + v.w - 14. - crate::art::text_width(hint, 14.),
        STATUS_TOP + 14.,
        14.,
        rgb(MUTED),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Tool; 13] = [
        Tool::Games,
        Tool::Change,
        Tool::New,
        Tool::Replay,
        Tool::Undo,
        Tool::Finish,
        Tool::Auto,
        Tool::Draw,
        Tool::History,
        Tool::Look,
        Tool::Save,
        Tool::Resume,
        Tool::Help,
    ];

    #[test]
    fn each_game_toolbar_is_contiguous() {
        use Tool::*;
        let sets: [&[Tool]; 5] = [
            &[Games, Save, Resume, Help, Look, New, Replay, Undo],
            &[Games, Save, Resume, Help, Look, New, Replay, Undo, History],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, History, Change,
            ],
            &[
                Games, Save, Resume, Help, Look, New, Replay, Undo, History, Change, Auto,
            ],
            &ALL,
        ];
        for set in sets {
            let mut slots: Vec<usize> = set.iter().map(|t| t.index()).collect();
            slots.sort_unstable();
            assert_eq!(slots, (0..set.len()).collect::<Vec<_>>());
        }
    }

    #[test]
    fn slots_fit_the_header_and_never_overlap() {
        for (i, a) in ALL.iter().enumerate() {
            let r = a.rect();
            assert!(r.x >= 0. && r.x + r.w <= 1000.);
            assert!(r.y >= 0. && r.y + r.h < HEADER);
            for b in &ALL[i + 1..] {
                assert!(!r.overlaps(&b.rect()));
            }
        }
    }
}
