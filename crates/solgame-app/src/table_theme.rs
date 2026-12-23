//! Draw the board before its slots and cards. Coordinates are logical table units.
use crate::art::rgb;
use macroquad::prelude::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableTheme {
    #[default]
    Felt,
    Midnight,
    Walnut,
    ClassicGreen,
}

thread_local! {
    static CHOSEN: Cell<TableTheme> = const { Cell::new(TableTheme::Felt) };
}
fn now() -> Colors {
    CHOSEN.get().colors(crate::palette::dark())
}
/// The outline and the inside of an empty place on the table.
pub fn slot() -> (Color, Color) {
    let colors = now();
    (rgb(colors.slot), rgb(colors.board))
}
/// The dimmed picture of the card that an empty place takes.
pub fn ghost() -> Color {
    rgb(now().ghost)
}
/// Words written straight on the table.
pub fn caption() -> Color {
    rgb(now().caption)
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
    pub fn next(self) -> Self {
        match self {
            Self::Felt => Self::Midnight,
            Self::Midnight => Self::Walnut,
            Self::Walnut => Self::ClassicGreen,
            Self::ClassicGreen => Self::Felt,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Felt => "Classic felt",
            Self::Midnight => "Quiet midnight",
            Self::Walnut => "Walnut",
            Self::ClassicGreen => "Classic green",
        }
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
        let colors = self.colors(crate::palette::dark());
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgb(colors.board));
        match self {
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycles_four_distinct_tables() {
        let a = TableTheme::default();
        let b = a.next();
        let c = b.next();
        let d = c.next();
        for (x, y) in [(a, b), (a, c), (a, d), (b, c), (b, d), (c, d)] {
            assert_ne!(x.label(), y.label());
        }
        assert_eq!(a, d.next());
    }

    /// 3:1 is the guideline for graphics, 4.5:1 for text.
    #[test]
    fn everything_on_the_table_is_readable_in_both_versions() {
        fn luminance(c: u32) -> f64 {
            let linear = |shift: u32| {
                let v = f64::from((c >> shift) & 255) / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
        }
        let ratio = |a: u32, b: u32| (luminance(a) + 0.05) / (luminance(b) + 0.05);
        let mut theme = TableTheme::default();
        for _ in 0..4 {
            let [light, dark] = [false, true].map(|dark| theme.colors(dark));
            for colors in [&light, &dark] {
                assert!(ratio(colors.caption, colors.board) >= 4.5, "{theme:?}");
                assert!(ratio(colors.ghost, colors.board) >= 3., "{theme:?}");
            }
            assert!(ratio(light.board, dark.board) > 1.3, "{theme:?}");
            theme = theme.next();
        }
    }
}
