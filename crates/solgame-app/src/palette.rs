//! Window colours are independent of the felt and card artwork.
use std::cell::Cell;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Modern,
    Classic,
}

/// Whether window and table use their light or their dark version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// As the operating system or the browser asks, and light if it does not say.
    #[default]
    System,
    Light,
    Dark,
}
impl Mode {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
    pub fn change(self, back: bool) -> Self {
        Self::ALL[(self as usize + if back { Self::ALL.len() - 1 } else { 1 }) % Self::ALL.len()]
    }
    fn is_dark(self, system: impl FnOnce() -> Option<bool>) -> bool {
        match self {
            Self::System => system().unwrap_or(false),
            Self::Light => false,
            Self::Dark => true,
        }
    }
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
    pub const ALL: [Self; 2] = [Self::Modern, Self::Classic];
    pub fn name(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::Classic => "Classic",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.name() == name)
    }
    pub fn change(self, back: bool) -> Self {
        Self::ALL[(self as usize + if back { Self::ALL.len() - 1 } else { 1 }) % Self::ALL.len()]
    }
    pub fn colors(self, dark: bool) -> Palette {
        match (self, dark) {
            (Self::Modern, false) => Palette {
                surface: 0xf8fafc,
                bar: 0xe6edf4,
                ink: 0x172637,
                muted: 0x455362,
                border: 0xa3b3c5,
                accent: 0x154886,
                selected: 0xcadff6,
                button: 0x185297,
            },
            (Self::Modern, true) => Palette {
                surface: 0x19232e,
                bar: 0x222f3b,
                ink: 0xf2f6fa,
                muted: 0xc0cddb,
                border: 0x687d8b,
                accent: 0xf6d492,
                selected: 0x35485a,
                button: 0x295a83,
            },
            (Self::Classic, false) => Palette {
                surface: 0xf9f4e4,
                bar: 0xeee7d2,
                ink: 0x19352c,
                muted: 0x475343,
                border: 0xabaf96,
                accent: 0x124b39,
                selected: 0xd9e4c6,
                button: 0x215643,
            },
            (Self::Classic, true) => Palette {
                surface: 0x1d2620,
                bar: 0x28332b,
                ink: 0xf6f2e3,
                muted: 0xcccfb9,
                border: 0x74826f,
                accent: 0xf0d08a,
                selected: 0x3b4e3e,
                button: 0x2b6a50,
            },
        }
    }
}
thread_local! {
    static CHOSEN: Cell<(Style, Mode)> = const { Cell::new((Style::Modern, Mode::System)) };
}
pub fn publish(style: Style, mode: Mode) {
    CHOSEN.set((style, mode));
}
/// Whether the window and the table are dark now. The system may change its mind
/// at any time, so ask again for every frame.
pub fn dark() -> bool {
    CHOSEN.get().1.is_dark(crate::system_theme::dark)
}
/// Black and white chrome with a yellow accent, used whenever the high contrast
/// setting is on; every text pair is at least 7:1.
pub const HIGH_CONTRAST: Palette = Palette {
    surface: 0x000000,
    bar: 0x2a2a2a,
    ink: 0xffffff,
    muted: 0xe6e6e6,
    border: 0xffffff,
    accent: 0xffe14d,
    selected: 0x1a1a8c,
    button: 0x0b3fbf,
};
pub fn palette() -> Palette {
    if crate::view_options::current().contrast {
        return HIGH_CONTRAST;
    }
    CHOSEN.get().0.colors(dark())
}

#[test]
fn only_system_mode_asks_the_system() {
    for answer in [None, Some(false), Some(true)] {
        assert_eq!(Mode::System.is_dark(|| answer), answer == Some(true));
        assert!(!Mode::Light.is_dark(|| answer));
        assert!(Mode::Dark.is_dark(|| answer));
    }
}

#[test]
fn high_contrast_text_meets_aaa() {
    let p = HIGH_CONTRAST;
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
        (HIGH_CONTRAST.border, HIGH_CONTRAST.surface),
    ] {
        let (a, b) = (luminance(fg), luminance(bg));
        assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 3.);
    }
    for p in Style::ALL
        .into_iter()
        .flat_map(|style| [false, true].map(|dark| style.colors(dark)))
        .chain([HIGH_CONTRAST])
    {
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
