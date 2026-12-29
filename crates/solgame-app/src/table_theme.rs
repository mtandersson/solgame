//! Draw the board before its slots and cards. Coordinates are logical table units.
use crate::art::{glass, plate, rgb};
use macroquad::prelude::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableTheme {
    #[default]
    Felt,
    Midnight,
    Walnut,
    ClassicGreen,
    Burgundy,
    Slate,
    Harbour,
    Meadow,
    Autumn,
    Winter,
    /// The player's own picture; not in `ALL`, since there may be none.
    Picture,
}

thread_local! {
    static CHOSEN: Cell<TableTheme> = const { Cell::new(TableTheme::Felt) };
}
fn now() -> Colors {
    CHOSEN.get().colors(crate::palette::dark())
}
/// Draw an empty place on the table.
pub fn slot(r: Rect) {
    if crate::shared_card_paint::surface(r, solgame_app::card_scene::Surface::Slot) {
        return;
    }
    if CHOSEN.get() == TableTheme::Picture {
        let edge = Color::new(1., 1., 1., 0.4);
        return glass(r, 5., Color::new(0., 0., 0., 0.35), edge);
    }
    let colors = now();
    plate(r, 5., rgb(colors.slot));
    let inside = Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3., r.h - 3.);
    plate(inside, 4., rgb(colors.board));
}
/// The dimmed picture of the card that an empty place takes.
pub fn ghost() -> Color {
    rgb(now().ghost)
}
/// Words written straight on the table.
pub fn caption() -> Color {
    rgb(now().caption)
}

pub fn caption_on(table: TableTheme) -> Color {
    rgb(table.colors(crate::palette::dark()).caption)
}

struct Colors {
    /// Around the board.
    margin: u32,
    board: u32,
    /// Threads or wood grain.
    grain: u32,
    /// Outlines of empty places.
    slot: u32,
    ghost: u32,
    caption: u32,
}

impl TableTheme {
    pub const ALL: [Self; 10] = [
        Self::Felt,
        Self::Midnight,
        Self::Walnut,
        Self::ClassicGreen,
        Self::Burgundy,
        Self::Slate,
        Self::Harbour,
        Self::Meadow,
        Self::Autumn,
        Self::Winter,
    ];

    /// The word in the settings file and the name on screen.
    const fn metadata(self) -> (&'static str, &'static str) {
        match self {
            Self::Felt => ("felt", "Classic felt"),
            Self::Midnight => ("midnight", "Quiet midnight"),
            Self::Walnut => ("walnut", "Walnut"),
            Self::ClassicGreen => ("classic-green", "Classic green"),
            Self::Burgundy => ("burgundy", "Burgundy"),
            Self::Slate => ("slate", "Slate"),
            Self::Harbour => ("harbour", "Harbour"),
            Self::Meadow => ("meadow", "Spring meadow"),
            Self::Autumn => ("autumn", "Autumn leaves"),
            Self::Winter => ("winter", "Winter snow"),
            Self::Picture => ("own-picture", "Your picture"),
        }
    }
    pub const fn key(self) -> &'static str {
        self.metadata().0
    }
    pub const fn label(self) -> &'static str {
        self.metadata().1
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .chain([Self::Picture])
            .find(|theme| theme.key() == key)
    }
    pub const fn index(self) -> usize {
        self as usize
    }
    pub fn next(self) -> Self {
        *Self::ALL.get(self.index() + 1).unwrap_or(&Self::ALL[0])
    }

    pub fn publish(self) {
        CHOSEN.set(self);
    }

    /// Cards are pale and the hints are light, so no light version is pale either.
    fn colors(self, dark: bool) -> Colors {
        let [margin, board, grain, slot, ghost, caption] = match (self, dark) {
            (Self::Felt, false) => [0x173b33, 0x214c41, 0x285247, 0x35685c, 0x7fa593, 0xc3d4c2],
            (Self::Felt, true) => [0x0c1f1b, 0x122c26, 0x17332c, 0x2c5349, 0x648677, 0xb4c7b5],
            (Self::Midnight, false) => [0x24394f, 0x304a65, 0x304a65, 0x4d6985, 0x8fabc8, 0xccd9e7],
            (Self::Midnight, true) => [0x141c26, 0x202c38, 0x202c38, 0x3f5163, 0x74899e, 0xbccad8],
            (Self::Walnut, false) => [0x4b382d, 0x64493a, 0x6b4f3f, 0x866858, 0xc0a28f, 0xe6d9cc],
            (Self::Walnut, true) => [0x241b17, 0x322621, 0x372a24, 0x584840, 0x8f7767, 0xd3c5b8],
            (Self::ClassicGreen, false) => {
                [0x0f5a2b, 0x1b7a3e, 0x1b7a3e, 0x3d9a60, 0xa3dbb6, 0xeaf6ec]
            }
            (Self::ClassicGreen, true) => {
                [0x08301a, 0x0e4524, 0x0e4524, 0x2f6a45, 0x72a584, 0xc0d9c5]
            }
            (Self::Burgundy, false) => [0x4a1722, 0x6b2433, 0x742c3b, 0x934a5a, 0xcf95a2, 0xf0d9de],
            (Self::Burgundy, true) => [0x240b11, 0x37121b, 0x3d1721, 0x5f3440, 0x9b6b76, 0xd8bfc5],
            (Self::Slate, false) => [0x353c42, 0x48515a, 0x505a63, 0x68737d, 0xa9b4be, 0xdde3e8],
            (Self::Slate, true) => [0x16191c, 0x22272b, 0x282d32, 0x454c53, 0x7d868f, 0xc2c9cf],
            (Self::Harbour, false) => [0x0f4452, 0x175a6b, 0x1e6475, 0x3d8193, 0x8fc3d0, 0xdcf0f4],
            (Self::Harbour, true) => [0x081f27, 0x0e3039, 0x133842, 0x2f5662, 0x688f9b, 0xb5d0d7],
            (Self::Meadow, false) => [0x3c5a22, 0x4d7030, 0x567a38, 0x759a54, 0xbad79c, 0xf0f7e6],
            (Self::Meadow, true) => [0x18260f, 0x253817, 0x2b401c, 0x4a6138, 0x82996d, 0xc9d6bb],
            (Self::Autumn, false) => [0x5a3216, 0x774520, 0x814d27, 0x9f6a42, 0xdcb08a, 0xf7e6d6],
            (Self::Autumn, true) => [0x29160a, 0x3c2210, 0x432816, 0x654630, 0x9f7f66, 0xdcc8b7],
            (Self::Winter, false) => [0x2c4f68, 0x3b6583, 0x46708e, 0x5f8aa7, 0xb2d4e8, 0xe6f2f9],
            (Self::Winter, true) => [0x101f2b, 0x182d3d, 0x1f3546, 0x3c566a, 0x7a97ab, 0xc3d5e1],
            // On a shaded picture, whatever the mode.
            (Self::Picture, _) => [0x16191c, 0x22272b, 0x282d32, 0x7d868f, 0xd3dae0, 0xf4f6f8],
        };
        Colors {
            margin,
            board,
            grain,
            slot,
            ghost,
            caption,
        }
    }

    pub fn margin(self) -> Color {
        rgb(self.colors(crate::palette::dark()).margin)
    }

    pub fn draw(self, rect: Rect) {
        if crate::shared_card_paint::enabled() {
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                crate::shared_card_paint::color(solgame_app::card_scene::PILOT.background),
            );
            return;
        }
        let missing = self == Self::Picture && {
            let color = self.margin();
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
            !crate::own_picture::draw_table(rect)
        };
        if missing {
            return Self::default().draw(rect);
        }
        let colors = self.colors(crate::palette::dark());
        if self != Self::Picture {
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgb(colors.board));
        }
        self.pattern(rect, colors);
    }

    /// The table over the whole window, of which `rect` is what can be seen. Clearing
    /// costs far less than a rectangle where the processor draws, as in a terminal.
    pub fn fill_window(self, rect: Rect) {
        if self == Self::Picture || crate::shared_card_paint::enabled() {
            clear_background(self.margin());
            return self.draw(rect);
        }
        let colors = self.colors(crate::palette::dark());
        clear_background(rgb(colors.board));
        self.pattern(rect, colors);
    }

    fn pattern(self, rect: Rect, colors: Colors) {
        match self {
            Self::Picture => {}
            Self::Midnight | Self::ClassicGreen => {} // Intentionally texture-free.
            Self::Felt => {
                // Very faint, offset threads; normalized positions remain within the board.
                for row in 0..15 {
                    for col in 0..23 {
                        let x = rect.x + (col as f32 + 0.3 + 0.4 * (row % 2) as f32) * rect.w / 23.;
                        let y = rect.y + (row as f32 + 0.5) * rect.h / 15.;
                        draw_line(
                            x,
                            y,
                            x + rect.w * 0.003,
                            y - rect.h * 0.002,
                            1.,
                            rgb(colors.grain),
                        );
                    }
                }
            }
            Self::Burgundy => quilt(rect, rgb(colors.grain)),
            Self::Slate => {
                for (at, size, turn) in scattered(rect, 14) {
                    let along = Vec2::from_angle(0.5 + 0.5 * turn.sin()) * size * 1.6;
                    stroke(at - along, at + along, size * 0.12, rgb(colors.grain));
                }
            }
            Self::Harbour => ripples(rect, rgb(colors.grain)),
            Self::Meadow => {
                for (at, size, turn) in scattered(rect, 11) {
                    for petal in 0..5 {
                        let angle = turn + std::f32::consts::TAU * petal as f32 / 5.;
                        let middle = at + Vec2::from_angle(angle) * size * 0.55;
                        draw_poly(middle.x, middle.y, 8, size * 0.38, 0., rgb(colors.grain));
                    }
                }
            }
            Self::Autumn => {
                for (at, size, turn) in scattered(rect, 11) {
                    let along = Vec2::from_angle(turn) * size * 1.3;
                    let across = along.perp() * 0.5;
                    let color = rgb(colors.grain);
                    draw_triangle(at - along, at + across, at - across, color);
                    draw_triangle(at + along, at + across, at - across, color);
                    stroke(at - along * 1.5, at - along, size * 0.16, color);
                }
            }
            Self::Winter => {
                for (at, size, turn) in scattered(rect, 11) {
                    for arm in 0..3 {
                        let along =
                            Vec2::from_angle(turn + std::f32::consts::FRAC_PI_3 * arm as f32);
                        let along = along * size;
                        stroke(at - along, at + along, size * 0.16, rgb(colors.grain));
                    }
                }
            }
            Self::Walnut => {
                // Broad, quiet woodgrain. Avoid fine stripes that shimmer under scaling.
                for i in 0..12 {
                    let mut y0 = 0.0;
                    for j in 0..=24 {
                        let t = j as f32 / 24.;
                        let y = rect.y
                            + rect.h
                                * ((i as f32 + 0.5) / 12.
                                    + 0.006 * (t * 6. + i as f32 * 1.7).sin());
                        if j > 0 {
                            draw_line(
                                rect.x + rect.w * (j - 1) as f32 / 24.,
                                y0,
                                rect.x + rect.w * t,
                                y,
                                1.,
                                rgb(colors.grain),
                            );
                        }
                        y0 = y;
                    }
                }
            }
        }
    }
}

fn stroke(a: Vec2, b: Vec2, width: f32, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, width.max(1.), color);
}

/// Uneven but fixed places over the table, each with a size and a turn.
fn scattered(rect: Rect, across: usize) -> impl Iterator<Item = (Vec2, f32, f32)> {
    let cell = rect.w / across as f32;
    let down = (rect.h / cell).round().max(1.) as usize;
    let cell = vec2(cell, rect.h / down as f32);
    (0..across * down).map(move |i| {
        let place = vec2((i % across) as f32, (i / across) as f32);
        let noise = |seed: f32| ((i as f32 + 1.) * seed).sin() * 0.5 + 0.5;
        let nudge = vec2(noise(12.9), noise(78.2)) * 0.6 + 0.2;
        (
            rect.point() + (place + nudge) * cell,
            cell.x * (0.11 + 0.08 * noise(37.7)),
            noise(4.1) * std::f32::consts::TAU,
        )
    })
}

/// Wide crossing diagonals that end at the edge of the table.
fn quilt(rect: Rect, color: Color) {
    let step = rect.w / 12.;
    let mut at = step / 2. - rect.h;
    while at < rect.w {
        let [from, to] = [at.max(0.), (at + rect.h).min(rect.w)];
        let [top, bottom] = [from - at, to - at].map(|y| rect.y + y);
        let width = rect.w * 0.0016;
        stroke(
            vec2(rect.x + from, top),
            vec2(rect.x + to, bottom),
            width,
            color,
        );
        let mirrored = |x: f32| rect.right() - x;
        stroke(
            vec2(mirrored(from), top),
            vec2(mirrored(to), bottom),
            width,
            color,
        );
        at += step;
    }
}

fn ripples(rect: Rect, color: Color) {
    const STEPS: usize = 32;
    for row in 0..11 {
        let point = |i: usize| {
            let t = i as f32 / STEPS as f32;
            let swell = (t * 26. + row as f32 * 2.1).sin();
            vec2(
                rect.x + rect.w * t,
                rect.y + rect.h * ((row as f32 + 0.5) / 11. + 0.011 * swell),
            )
        };
        for i in 0..STEPS {
            stroke(point(i), point(i + 1), rect.w * 0.0016, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_table_has_its_own_key_and_name_in_order() {
        for (i, theme) in TableTheme::ALL.into_iter().enumerate() {
            assert_eq!(theme.index(), i);
            assert_eq!(TableTheme::from_key(theme.key()), Some(theme));
            for other in &TableTheme::ALL[..i] {
                assert_ne!(theme.label(), other.label());
            }
        }
        assert_eq!(TableTheme::Winter.next(), TableTheme::default());
    }

    /// 3:1 is the guideline for graphics, 4.5:1 for text.
    #[test]
    fn everything_on_the_table_is_readable_in_both_versions() {
        use crate::palette::luminance;
        let ratio = |a: u32, b: u32| (luminance(a) + 0.05) / (luminance(b) + 0.05);
        for theme in TableTheme::ALL {
            let [light, dark] = [false, true].map(|dark| theme.colors(dark));
            for colors in [&light, &dark] {
                assert!(ratio(colors.caption, colors.board) >= 4.5, "{theme:?}");
                assert!(ratio(colors.ghost, colors.board) >= 3., "{theme:?}");
            }
            assert!(ratio(light.board, dark.board) > 1.3, "{theme:?}");
        }
    }
}
