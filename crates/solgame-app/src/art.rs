//! Original geometric playing-card artwork, drawn with the desktop renderer.
use macroquad::prelude::*;
use solgame_core::{Card, Suit};

pub fn rgb(n: u32) -> Color {
    Color::from_rgba((n >> 16) as u8, (n >> 8) as u8, n as u8, 255)
}
thread_local! {
    static FONTS: std::cell::RefCell<Option<(Font, Font)>> = const { std::cell::RefCell::new(None) };
}

/// Load the bundled typefaces. Call once after the window exists.
/// Falls back to the built-in bitmap font if a face fails to parse.
pub fn load_fonts() {
    let regular = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/DejaVuSans.ttf"));
    let bold = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf"));
    if let (Ok(mut regular), Ok(mut bold)) = (regular, bold) {
        regular.set_filter(FilterMode::Linear);
        bold.set_filter(FilterMode::Linear);
        FONTS.with(|f| *f.borrow_mut() = Some((regular, bold)));
    }
}

fn with_font<R>(bold: bool, f: impl FnOnce(Option<&Font>) -> R) -> R {
    FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        f(fonts.as_ref().map(|(r, b)| if bold { b } else { r }))
    })
}

/// Text width in logical units, using the same face as `words`.
pub fn text_width(text: &str, size: f32) -> f32 {
    with_font(false, |font| {
        measure_text(text, font, size.round().max(1.) as u16, 1.0).width
    })
}

fn text_width_bold(text: &str, size: f32) -> f32 {
    with_font(true, |font| {
        measure_text(text, font, size.round().max(1.) as u16, 1.0).width
    })
}

/// Draw regular text; `y` is the baseline.
pub fn words(text: &str, x: f32, y: f32, size: f32, color: Color) {
    with_font(false, |font| draw_face(text, x, y, size, color, font));
}

/// Draw bold text for card indices, headings and buttons.
pub fn strong(text: &str, x: f32, y: f32, size: f32, color: Color) {
    with_font(true, |font| draw_face(text, x, y, size, color, font));
}

fn draw_face(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let params = TextParams {
        font,
        font_size: size.round().max(1.) as u16,
        color,
        ..Default::default()
    };
    draw_text_ex(text, x, y, params);
}

pub fn centered(text: &str, x: f32, y: f32, size: f32, color: Color) {
    words(text, x - text_width(text, size) / 2., y, size, color);
}
fn tri(x: f32, y: f32, s: f32, pts: [(f32, f32); 3], color: Color) {
    let [a, b, c] = pts.map(|(dx, dy)| vec2(x + dx * s, y + dy * s));
    draw_triangle(a, b, c, color);
}
pub fn pip(suit: Suit, x: f32, y: f32, s: f32, ink: Color) {
    match suit {
        Suit::Diamonds => {
            tri(x, y, s, [(-0.77, 0.), (0., -1.), (0.77, 0.)], ink);
            tri(x, y, s, [(-0.77, 0.), (0.77, 0.), (0., 1.)], ink);
        }
        Suit::Hearts => {
            draw_circle(x - 0.39 * s, y - 0.31 * s, s * 0.52, ink);
            draw_circle(x + 0.39 * s, y - 0.31 * s, s * 0.52, ink);
            tri(x, y, s, [(-0.87, -0.13), (0.87, -0.13), (0., 1.)], ink);
        }
        Suit::Clubs => {
            draw_circle(x, y - 0.48 * s, 0.49 * s, ink);
            draw_circle(x - 0.48 * s, y + 0.04 * s, 0.49 * s, ink);
            draw_circle(x + 0.48 * s, y + 0.04 * s, 0.49 * s, ink);
            tri(x, y, s, [(0., -0.12), (-0.36, 0.93), (0.36, 0.93)], ink);
        }
        Suit::Spades => {
            tri(x, y, s, [(0., -1.), (-0.77, -0.01), (0.77, -0.01)], ink);
            draw_circle(x - 0.35 * s, y + 0.11 * s, 0.49 * s, ink);
            draw_circle(x + 0.35 * s, y + 0.11 * s, 0.49 * s, ink);
            tri(x, y, s, [(0., 0.07), (-0.36, 1.), (0.36, 1.)], ink);
        }
    }
}
pub fn plate(r: Rect, rad: f32, color: Color) {
    draw_rectangle(r.x + rad, r.y, r.w - 2. * rad, r.h, color);
    draw_rectangle(r.x, r.y + rad, r.w, r.h - 2. * rad, color);
    for x in [r.x + rad, r.x + r.w - rad] {
        for y in [r.y + rad, r.y + r.h - rad] {
            draw_circle(x, y, rad, color);
        }
    }
}
pub fn frame(r: Rect, color: Color) {
    draw_rectangle_lines(r.x - 3., r.y - 3., r.w + 6., r.h + 6., 3., color);
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaceTheme {
    #[default]
    Classic,
    LargeIndex,
}
impl FaceTheme {
    pub fn next(self) -> Self {
        match self {
            Self::Classic => Self::LargeIndex,
            Self::LargeIndex => Self::Classic,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackTheme {
    #[default]
    Lattice,
    Beacon,
}
impl BackTheme {
    pub fn next(self) -> Self {
        match self {
            Self::Lattice => Self::Beacon,
            Self::Beacon => Self::Lattice,
        }
    }
}

pub fn card_back_themed(r: Rect, theme: BackTheme) {
    let u = r.w.min(r.h) / 100.;
    if u <= 0. {
        return;
    }
    let (field, thread) = match theme {
        BackTheme::Lattice => (0x184b45, 0x99ccac),
        BackTheme::Beacon => (0x1c3455, 0xe7b57d),
    };
    plate(r, 6. * u, rgb(0xece7d3));
    plate(
        Rect::new(r.x + 2. * u, r.y + 2. * u, r.w - 4. * u, r.h - 4. * u),
        4. * u,
        rgb(field),
    );
    let px = |f: f32| r.x + r.w * f;
    let py = |f: f32| r.y + r.h * f;
    draw_rectangle_lines(
        px(0.06),
        py(0.05),
        r.w * 0.88,
        r.h * 0.90,
        u * 1.6,
        rgb(thread),
    );
    match theme {
        BackTheme::Lattice => {
            for j in 0..5 {
                for i in 0..3 {
                    let x = px(0.22 + 0.28 * i as f32);
                    let y = py(0.18 + 0.16 * j as f32);
                    let w = 0.125 * r.w;
                    let h = 0.069 * r.h;
                    for (ax, ay, bx, by) in [
                        (0., -h, w, 0.),
                        (w, 0., 0., h),
                        (0., h, -w, 0.),
                        (-w, 0., 0., -h),
                    ] {
                        draw_line(x + ax, y + ay, x + bx, y + by, u * 1.45, rgb(thread));
                    }
                }
            }
        }
        BackTheme::Beacon => {
            for (x, y) in [(0.19, 0.15), (0.81, 0.85), (0.81, 0.15), (0.19, 0.85)] {
                draw_circle(px(x), py(y), 2. * u, rgb(thread));
            }
            for n in [0.20, 0.24] {
                draw_circle_lines(px(0.5), py(0.5), n * r.w, 1.8 * u, rgb(thread));
            }
            for i in 0..8 {
                let angle = std::f32::consts::FRAC_PI_4 * i as f32;
                let axis = vec2(angle.cos(), angle.sin());
                let normal = vec2(-axis.y, axis.x);
                let center = vec2(px(0.5), py(0.5));
                draw_triangle(
                    center + axis * (if i % 2 == 0 { 16. } else { 10. }) * u,
                    center + normal * 3. * u,
                    center - normal * 3. * u,
                    rgb(thread),
                );
            }
        }
    }
}
const PIPS: [&[(i8, i8)]; 10] = [
    &[(0, 0)],
    &[(0, -2), (0, 2)],
    &[(0, -2), (0, 0), (0, 2)],
    &[(-1, -2), (1, -2), (-1, 2), (1, 2)],
    &[(-1, -2), (1, -2), (0, 0), (-1, 2), (1, 2)],
    &[(-1, -2), (1, -2), (-1, 0), (1, 0), (-1, 2), (1, 2)],
    &[(-1, -2), (1, -2), (0, -1), (-1, 0), (1, 0), (-1, 2), (1, 2)],
    &[
        (-1, -2),
        (1, -2),
        (0, -1),
        (-1, 0),
        (1, 0),
        (0, 1),
        (-1, 2),
        (1, 2),
    ],
    &[
        (-1, -3),
        (1, -3),
        (-1, -1),
        (1, -1),
        (0, 0),
        (-1, 1),
        (1, 1),
        (-1, 3),
        (1, 3),
    ],
    &[
        (-1, -3),
        (1, -3),
        (0, -2),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
        (0, 2),
        (-1, 3),
        (1, 3),
    ],
];
fn face_ink(suit: Suit, large: bool) -> Color {
    rgb(
        match (matches!(suit, Suit::Diamonds | Suit::Hearts), large) {
            (true, true) => 0x89132b,
            (false, true) => 0x111820,
            (true, false) => 0xa22d3d,
            (false, false) => 0x243b3d,
        },
    )
}

fn rank_label(rank: u8) -> &'static str {
    match rank {
        1 => "A",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        6 => "6",
        7 => "7",
        8 => "8",
        9 => "9",
        10 => "10",
        11 => "J",
        12 => "Q",
        _ => "K",
    }
}

fn band_metrics(height: f32, large: bool) -> (f32, f32, f32) {
    let font = (height * if large { 0.96 } else { 0.87 }).floor();
    let baseline = height * 0.81;
    let pip_radius = height * 0.26;
    (font, baseline, pip_radius)
}

/// Render only the part of a face-up tableau card which is still exposed.
pub fn face_band(r: Rect, card: Card, theme: FaceTheme) {
    let large = theme == FaceTheme::LargeIndex;
    let (font, baseline, radius) = band_metrics(r.h, large);
    if font < 1. {
        return;
    }
    plate(r, 4., rgb(if large { 0x343b3c } else { 0x9b998d }));
    plate(
        Rect::new(r.x + 1.2, r.y + 1.2, r.w - 2.4, r.h - 1.2),
        2.8,
        rgb(if large { 0xffffff } else { 0xfffbef }),
    );
    let ink = face_ink(card.suit, large);
    let label = rank_label(card.rank.value());
    let x = r.x + 6.;
    strong(label, x, r.y + baseline, font, ink);
    let width = text_width_bold(label, font);
    pip(
        card.suit,
        x + width + radius + 3.,
        r.y + r.h * 0.54,
        radius,
        ink,
    );
}

pub fn face_themed(r: Rect, c: Card, theme: FaceTheme) {
    let u = r.w.min(r.h) / 100.;
    if u <= 0. {
        return;
    }
    let large = theme == FaceTheme::LargeIndex;
    plate(
        Rect::new(r.x, r.y + 2. * u, r.w, r.h),
        6. * u,
        rgb(0x142824),
    );
    plate(r, 6. * u, rgb(if large { 0x343b3c } else { 0x9b998d }));
    plate(
        Rect::new(r.x + 1.6 * u, r.y + 1.6 * u, r.w - 3.2 * u, r.h - 3.2 * u),
        4.4 * u,
        rgb(if large { 0xffffff } else { 0xfffbef }),
    );
    let ink = face_ink(c.suit, large);
    let rank = c.rank.value();
    let label = rank_label(rank);
    // Keep rank and suit on the same scan line for a fanned tableau.
    let index_size = if large { 32. } else { 25. } * u;
    let index_x = r.x + 5.5 * u;
    let baseline = r.y + if large { 24. } else { 20. } * u;
    strong(label, index_x, baseline, index_size, ink);
    let extent = text_width_bold(label, index_size);
    pip(
        c.suit,
        index_x + extent + 9. * u,
        baseline - 7. * u,
        if large { 7.3 } else { 6.2 } * u,
        ink,
    );
    let x = r.x + r.w / 2.;
    let y = r.y + r.h * 0.59;
    if rank <= 10 {
        if large {
            centered(label, x, y, index_size * 1.6, ink);
            pip(c.suit, x, y + r.h * 0.15, 10. * u, ink);
        } else {
            for &(col, row) in PIPS[usize::from(rank - 1)] {
                pip(
                    c.suit,
                    x + f32::from(col) * r.w * 0.19,
                    y + f32::from(row) * r.h * 0.091,
                    if rank == 1 { 17. } else { 7.3 } * u,
                    ink,
                );
            }
        }
    } else {
        // Original court emblems: a pennant, a flower and a three-point crown.
        let gold = rgb(if large { 0x72531b } else { 0xac8035 });
        match rank {
            11 => {
                draw_line(
                    x - 10. * u,
                    y - 19. * u,
                    x - 10. * u,
                    y + 10. * u,
                    3. * u,
                    ink,
                );
                tri(x, y, u, [(-9., -19.), (15., -13.), (-9., -5.)], gold);
            }
            12 => {
                for (dx, dy) in [(0., -11.), (-8., -3.), (8., -3.), (0., 5.)] {
                    draw_circle(x + dx * u, y + dy * u, 6.5 * u, ink);
                }
                draw_circle(x, y - 3. * u, 3.8 * u, gold);
            }
            _ => {
                for (left, tip, right) in [(-17., -17., -5.), (-9., 0., 9.), (5., 17., 17.)] {
                    tri(x, y, u, [(left, 4.), (tip, -15.), (right, 4.)], ink);
                }
                draw_rectangle(x - 16. * u, y + 3. * u, 32. * u, 4. * u, gold);
            }
        }
        pip(c.suit, x, y + 21. * u, 6.5 * u, ink);
    }
}

/// Board-pass card drawing: reports the card to the shared glide queue and
/// skips it here when it is gliding (it is drawn on top by `draw_flights`).
pub fn board_face(r: Rect, c: Card, theme: FaceTheme) {
    if !crate::card_flight::with(|f| f.observe(c, r, false)) {
        face_themed(r, c, theme);
    }
}

pub fn board_band(r: Rect, c: Card, theme: FaceTheme) {
    if !crate::card_flight::with(|f| f.observe(c, r, true)) {
        face_band(r, c, theme);
    }
}

pub fn draw_flights(theme: FaceTheme) {
    for (card, rect) in crate::card_flight::with(|f| f.finish()) {
        face_themed(rect, card, theme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn condensed_indices_fit_exposed_bands_at_nominal_and_narrow_scales() {
        for count in [7, 13] {
            let band = (175_f32 / (count - 1) as f32).min(25.);
            for scale in [1., 0.72] {
                for large in [false, true] {
                    let (font, baseline, radius) = band_metrics(band, large);
                    assert!(font * scale >= 8.);
                    assert!(baseline < band);
                    let center = 0.54 * band;
                    assert!(center - radius > 0. && center + radius < band);
                    assert!(6. + font * 2. + radius * 2. + 3. < 117.);
                }
            }
        }
        assert_eq!(rank_label(10), "10");
    }

    #[test]
    fn pip_counts_are_correct() {
        for (i, pips) in PIPS.iter().enumerate() {
            assert_eq!(pips.len(), i + 1);
        }
    }
    #[test]
    fn themes_cycle_independently() {
        assert_eq!(FaceTheme::default().next().next(), FaceTheme::Classic);
        assert_eq!(BackTheme::default().next().next(), BackTheme::Lattice);
    }
}
