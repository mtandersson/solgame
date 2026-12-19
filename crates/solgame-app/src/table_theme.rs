//! Draw the board before its slots and cards. Coordinates are logical table units.
use crate::art::rgb;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableTheme {
    #[default]
    Felt,
    Midnight,
    Walnut,
    ClassicGreen,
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

    pub fn margin(self) -> Color {
        rgb(match self {
            Self::Felt => 0x173b33,
            Self::Midnight => 0x141c26,
            Self::Walnut => 0x352923,
            Self::ClassicGreen => 0x0f5a2b,
        })
    }

    pub fn draw(self, rect: Rect) {
        let color = match self {
            Self::Felt => 0x214c41,
            Self::Midnight => 0x202c38,
            Self::Walnut => 0x47372f,
            Self::ClassicGreen => 0x1b7a3e,
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgb(color));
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
                            rgb(0x285247),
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
                                rgb(0x4c3b32),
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
}
