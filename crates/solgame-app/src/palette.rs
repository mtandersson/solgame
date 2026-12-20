//! Window colours are independent of the felt and card artwork.
use std::cell::Cell;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Light,
    Classic,
    Dark,
    /// Black and white chrome with a yellow accent; every pair is at least 7:1.
    HighContrast,
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub surface: u32,
    pub bar: u32,
    pub ink: u32,
    pub muted: u32,
    pub border: u32,
    pub accent: u32,
    pub selected: u32,
    pub button: u32,
}
impl Style {
    pub const ALL: [Self; 4] = [Self::Light, Self::Classic, Self::Dark, Self::HighContrast];
    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Classic => "Classic",
            Self::Dark => "Dark",
            Self::HighContrast => "Contrast",
        }
    }
    pub fn change(self, back: bool) -> Self {
        Self::ALL[(self as usize + if back { Self::ALL.len() - 1 } else { 1 }) % Self::ALL.len()]
    }
    pub fn colors(self) -> Palette {
        match self {
            Self::Light => Palette {
                surface: 0xf8fafc,
                bar: 0xe6edf4,
                ink: 0x172637,
                muted: 0x455362,
                border: 0xa3b3c5,
                accent: 0x154886,
                selected: 0xcadff6,
                button: 0x185297,
            },
            Self::Classic => Palette {
                surface: 0xf9f4e4,
                bar: 0xeee7d2,
                ink: 0x19352c,
                muted: 0x475343,
                border: 0xabaf96,
                accent: 0x124b39,
                selected: 0xd9e4c6,
                button: 0x215643,
            },
            Self::Dark => Palette {
                surface: 0x19232e,
                bar: 0x222f3b,
                ink: 0xf2f6fa,
                muted: 0xc0cddb,
                border: 0x687d8b,
                accent: 0xf6d492,
                selected: 0x35485a,
                button: 0x295a83,
            },
            Self::HighContrast => Palette {
                surface: 0x000000,
                bar: 0x2a2a2a,
                ink: 0xffffff,
                muted: 0xe6e6e6,
                border: 0xffffff,
                accent: 0xffe14d,
                selected: 0x1a1a8c,
                button: 0x0b3fbf,
            },
        }
    }
    pub fn publish(self) {
        STYLE.set(self);
    }
}
thread_local! {static STYLE:Cell<Style>=const{Cell::new(Style::Light)};}
const HIGH: Palette = Palette {
    surface: 0xffffff,
    bar: 0xffffff,
    ink: 0,
    muted: 0x404040,
    border: 0,
    accent: 0x002060,
    selected: 0xc2e6ff,
    button: 0x002060,
};
pub fn palette() -> Palette {
    if crate::view_options::current().contrast {
        return HIGH;
    }
    STYLE.get().colors()
}

#[test]
fn high_contrast_text_meets_aaa() {
    let p = Style::HighContrast.colors();
    let lum = |c: u32| {
        let l = |s: u32| {
            let v = f64::from((c >> s) & 255) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * l(16) + 0.7152 * l(8) + 0.0722 * l(0)
    };
    for bg in [p.surface, p.bar, p.selected] {
        for fg in [p.ink, p.muted, p.accent] {
            let (a, b) = (lum(fg), lum(bg));
            assert!(
                (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 7.,
                "{fg:x} on {bg:x}"
            );
        }
    }
}

#[test]
fn text_contrast_meets_aa() {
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
    for ink in [
        0x14692e, 0x1b4fb0, 0xc0262d, 0x89132b, 0x111820, 0xa22d3d, 0x243b3d, 0x1a1a1a,
    ] {
        assert!((luminance(0xfffbef) + 0.05) / (luminance(ink) + 0.05) >= 4.5);
    }
    for (fg, bg) in [
        (0xffffff, 0),
        (0xffc967, 0),
        (0xffff00, 0),
        (HIGH.border, HIGH.surface),
    ] {
        let (a, b) = (luminance(fg), luminance(bg));
        assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 3.);
    }
    for p in Style::ALL.into_iter().map(Style::colors).chain([HIGH]) {
        for (fg, bg) in [p.surface, p.bar, p.selected]
            .into_iter()
            .flat_map(|bg| [p.ink, p.muted, p.accent].map(|fg| (fg, bg)))
            .chain([(0xffffff, p.button)])
        {
            let a = luminance(fg);
            let b = luminance(bg);
            assert!(
                (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                "{fg:x} {bg:x}"
            );
        }
    }
}
