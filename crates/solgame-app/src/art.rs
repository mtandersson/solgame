//! Original geometric playing-card artwork, drawn with the desktop renderer.
use crate::screen_reader::scene;
use macroquad::prelude::*;
use solgame_core::{Card, Suit};

mod backs;
mod illustrated;
#[cfg_attr(
    not(any(feature = "system-text", target_arch = "wasm32")),
    path = "art/letters_bundled.rs"
)]
mod letters;
mod patterns;
mod svg;
pub(crate) use svg::{begin_frame as begin_card_frame, see_turn};

pub fn rgb(n: u32) -> Color {
    Color::from_rgba((n >> 16) as u8, (n >> 8) as u8, n as u8, 255)
}
// The fonts are never dropped: their atlas textures would call glDeleteTextures at
// thread exit, after the window's GL context is gone, which segfaults on Linux.
thread_local! {
    static FONTS: std::cell::RefCell<Option<std::mem::ManuallyDrop<(Font, Font)>>> = const { std::cell::RefCell::new(None) };
}

/// Regular and bold.
pub const TYPEFACES: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/DejaVuSans.ttf"),
    include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf"),
];

/// Load the bundled typefaces. Call once after the window exists.
/// Falls back to the built-in bitmap font if a face fails to parse.
pub fn load_fonts() {
    let regular = load_ttf_font_from_bytes(TYPEFACES[0]);
    let bold = load_ttf_font_from_bytes(TYPEFACES[1]);
    if let (Ok(mut regular), Ok(mut bold)) = (regular, bold) {
        // Grow the regular atlas before the first frame. Resizing it while
        // drawing Options can invalidate queued glyphs on software GL.
        let ascii: Vec<_> = (' '..='~').collect();
        for size in [14, 16, 18, 20, 22, 24, 26, 28, 30] {
            regular.populate_font_cache(&ascii, size);
        }
        regular.set_filter(FilterMode::Linear);
        bold.set_filter(FilterMode::Linear);
        FONTS.with(|f| *f.borrow_mut() = Some(std::mem::ManuallyDrop::new((regular, bold))));
    }
}

fn with_font<R>(bold: bool, f: impl FnOnce(Option<&Font>) -> R) -> R {
    FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        f(fonts
            .as_ref()
            .map(|pair| if bold { &pair.1 } else { &pair.0 }))
    })
}

/// The glyphs that each face has been asked for.
#[derive(Default)]
struct Glyphs {
    seen: std::collections::HashSet<(char, u16)>,
    /// Some were added since the last text was drawn with this face.
    added: bool,
}

impl Glyphs {
    fn note(&mut self, text: &str, size: u16) {
        for character in text.chars() {
            self.added |= self.seen.insert((character, size));
        }
    }
}

thread_local! {
    static GLYPHS: std::cell::RefCell<[Glyphs; 2]> = std::cell::RefCell::default();
}

fn font_size(size: f32) -> u16 {
    size.round().max(1.) as u16
}

fn width(text: &str, size: f32, bold: bool) -> f32 {
    let size = font_size(size);
    // Macroquad draws a larger glyph where the display is scaled.
    let scaled = (f32::from(size) * macroquad::miniquad::window::dpi_scale()).ceil() as u16;
    GLYPHS.with(|glyphs| glyphs.borrow_mut()[usize::from(bold)].note(text, scaled));
    with_font(bold, |font| measure_text(text, font, size, 1.0).width)
}

/// Draw what is queued before a new glyph makes Macroquad replace the texture
/// that holds the face, and leave another texture bound.
///
/// Miniquad remembers a deleted texture as bound. When the driver gives the
/// larger texture the same name, Miniquad skips binding it, the glyphs are never
/// uploaded, and all text is black blocks from then on (#861).
fn before_text(text: &str, size: f32, bold: bool) {
    width(text, size, bold);
    let added =
        GLYPHS.with(|glyphs| std::mem::take(&mut glyphs.borrow_mut()[usize::from(bold)].added));
    if added {
        crate::render_gl::prepare_upload();
    }
}

/// Text width in logical units, using the same face as `words`.
pub fn text_width(text: &str, size: f32) -> f32 {
    if let Some(width) = letters::width(text, size, false) {
        return width;
    }
    width(text, size, false)
}

/// How far from the start of a text the caret after its last character stands:
/// to the right of it, or to the left where the text runs from right to left.
pub fn text_end(text: &str, size: f32) -> f32 {
    if let Some(end) = letters::end(text, size) {
        return end;
    }
    text_width(text, size)
}

/// The width of a card index.
pub fn index_width(text: &str, size: f32) -> f32 {
    width(text, size, true)
}

/// The whole size at which the text is at most `max` wide, `size` where it fits.
pub fn fitted(text: &str, size: f32, max: f32) -> f32 {
    fitted_to(text_width(text, size), size, max)
}

fn fitted_to(width: f32, size: f32, max: f32) -> f32 {
    if width <= max {
        return size;
    }
    (size * max / width).floor().max(1.)
}

/// Like `fitted`, but text is drawn at the nearest size, which can be a hair
/// wider than `max`. For labels with some room around them.
pub fn nearly_fitted(text: &str, size: f32, max: f32) -> f32 {
    (size * max / text_width(text, size).max(1.)).min(size)
}

/// Where the longest start of the text that `fits` ends, tried in few steps
/// since measuring takes time.
pub fn longest(text: &str, fits: impl Fn(&str) -> bool) -> usize {
    let mut ends: Vec<_> = text.char_indices().map(|(at, _)| at).skip(1).collect();
    ends.push(text.len());
    let count = ends.partition_point(|&end| fits(&text[..end]));
    count.checked_sub(1).map_or(0, |last| ends[last])
}

/// The text, cut with an ellipsis where it would be wider than `max`.
pub fn shortened(text: &str, size: f32, max: f32) -> std::borrow::Cow<'_, str> {
    if text_width(text, size) <= max {
        return text.into();
    }
    let room = max - text_width("…", size);
    let end = longest(text, |start| text_width(start, size) <= room);
    format!("{}…", &text[..end]).into()
}

/// Draw regular text; `y` is the baseline.
pub fn words(text: &str, x: f32, y: f32, size: f32, color: Color) {
    scene::text(text, x, y, size);
    if letters::draw(text, vec2(x, y), size, color, false) {
        return;
    }
    bundled(text, x, y, size, color, false);
}

/// Draw bold text for headings and buttons.
pub fn strong(text: &str, x: f32, y: f32, size: f32, color: Color) {
    scene::text(text, x, y, size);
    if letters::draw(text, vec2(x, y), size, color, true) {
        return;
    }
    bundled(text, x, y, size, color, true);
}

/// Draw a card index. Cards look the same on every system.
pub fn index(text: &str, x: f32, y: f32, size: f32, color: Color) {
    bundled(text, x, y, size, color, true);
}

fn bundled(text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool) {
    before_text(text, size, bold);
    with_font(bold, |font| draw_face(text, x, y, size, color, font));
}

fn draw_face(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let params = TextParams {
        font,
        font_size: font_size(size),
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
    pip_dir(suit, x, y, s, ink, false);
}
/// A suit pip; `flip` turns it upside down (lower half of a card).
pub fn pip_dir(suit: Suit, x: f32, y: f32, s: f32, ink: Color, flip: bool) {
    let f = if flip { -1. } else { 1. };
    let t = |x: f32, y: f32, pts: [(f32, f32); 3], color: Color| {
        tri(x, y, s, pts.map(|(dx, dy)| (dx, dy * f)), color)
    };
    match suit {
        Suit::Diamonds => {
            t(x, y, [(-0.77, 0.), (0., -1.), (0.77, 0.)], ink);
            t(x, y, [(-0.77, 0.), (0.77, 0.), (0., 1.)], ink);
        }
        Suit::Hearts => {
            draw_circle(x - 0.39 * s, y - 0.31 * s * f, s * 0.52, ink);
            draw_circle(x + 0.39 * s, y - 0.31 * s * f, s * 0.52, ink);
            t(x, y, [(-0.87, -0.13), (0.87, -0.13), (0., 1.)], ink);
        }
        Suit::Clubs => {
            draw_circle(x, y - 0.48 * s * f, 0.49 * s, ink);
            draw_circle(x - 0.48 * s, y + 0.04 * s * f, 0.49 * s, ink);
            draw_circle(x + 0.48 * s, y + 0.04 * s * f, 0.49 * s, ink);
            t(x, y, [(0., -0.12), (-0.36, 0.93), (0.36, 0.93)], ink);
        }
        Suit::Spades => {
            t(x, y, [(0., -1.), (-0.77, -0.01), (0.77, -0.01)], ink);
            draw_circle(x - 0.35 * s, y + 0.11 * s * f, 0.49 * s, ink);
            draw_circle(x + 0.35 * s, y + 0.11 * s * f, 0.49 * s, ink);
            t(x, y, [(0., 0.07), (-0.36, 1.), (0.36, 1.)], ink);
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
/// A see-through plate with an edge. `plate` would show its overlapping parts.
pub fn glass(r: Rect, rad: f32, fill: Color, edge: Color) {
    const TURN: usize = 6;
    let corners = [
        (r.right() - rad, r.bottom() - rad),
        (r.x + rad, r.bottom() - rad),
        (r.x + rad, r.y + rad),
        (r.right() - rad, r.y + rad),
    ];
    let outline: Vec<Vec2> = (0..4 * (TURN + 1))
        .map(|i| {
            let (corner, step) = (i / (TURN + 1), i % (TURN + 1));
            let quarters = corner as f32 + step as f32 / TURN as f32;
            let center: Vec2 = corners[corner].into();
            center + Vec2::from_angle(quarters * std::f32::consts::FRAC_PI_2) * rad
        })
        .collect();
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        draw_triangle(r.center(), a, b, fill);
        draw_line(a.x, a.y, b.x, b.y, 1.5, edge);
    }
}
pub fn frame(r: Rect, color: Color) {
    draw_rectangle_lines(r.x - 3., r.y - 3., r.w + 6., r.h + 6., 3., color);
}
/// An inset solid edge remains visible inside the dashed focus marker.
pub fn selection_frame(r: Rect) {
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 8., BLACK);
    draw_rectangle_lines(r.x + 1., r.y + 1., r.w - 2., r.h - 2., 5., rgb(0xffc967));
}

/// The keyboard focus marker: a dashed frame on a dark underlay. Selection and
/// drop targets use solid frames, so focus differs by shape, not only by colour.
pub fn focus_frame(r: Rect, color: Color) {
    let color = if crate::view_options::current().contrast {
        WHITE
    } else {
        color
    };
    const DASH: f32 = 10.;
    const GAP: f32 = 6.;
    let (x0, y0, x1, y1) = (r.x - 3., r.y - 3., r.x + r.w + 3., r.y + r.h + 3.);
    draw_rectangle_lines(
        x0 - 1.,
        y0 - 1.,
        x1 - x0 + 2.,
        y1 - y0 + 2.,
        6.,
        Color::new(0.05, 0.08, 0.1, 0.9),
    );
    let mut t = x0;
    while t < x1 {
        let end = (t + DASH).min(x1);
        draw_line(t, y0, end, y0, 3., color);
        draw_line(t, y1, end, y1, 3., color);
        t += DASH + GAP;
    }
    let mut t = y0;
    while t < y1 {
        let end = (t + DASH).min(y1);
        draw_line(x0, t, x0, end, 3., color);
        draw_line(x1, t, x1, end, 3., color);
        t += DASH + GAP;
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaceTheme {
    #[default]
    Classic,
    LargeIndex,
    /// White card, grey edge, black and red ink.
    Traditional,
    Illustrated,
    Woodcut,
    Ornamental,
    RetroPixel,
    Cartoon,
    English,
    /// A set that the player added, by its place; not in `ALL`, since there may
    /// be none.
    Own(u8),
}
impl FaceTheme {
    pub const ALL: [Self; 9] = [
        Self::Classic,
        Self::LargeIndex,
        Self::Traditional,
        Self::Illustrated,
        Self::Woodcut,
        Self::Ornamental,
        Self::RetroPixel,
        Self::Cartoon,
        Self::English,
    ];

    const fn metadata(self) -> (&'static str, &'static str) {
        match self {
            Self::Classic => ("classic", "Classic"),
            Self::LargeIndex => ("large-index", "Large index"),
            Self::Traditional => ("traditional", "Traditional"),
            Self::Illustrated => ("illustrated", "Illustrated"),
            Self::Woodcut => ("woodcut", "Woodcut"),
            Self::Ornamental => ("ornamental", "Ornamental"),
            Self::RetroPixel => ("retro-pixel", "Retro Pixel"),
            Self::English => ("english-pattern", "English Pattern"),
            Self::Cartoon => ("cartoon", "Cartoon"),
            Self::Own(0) => ("own-1", "Your cards 1"),
            Self::Own(1) => ("own-2", "Your cards 2"),
            Self::Own(2) => ("own-3", "Your cards 3"),
            Self::Own(_) => ("own-4", "Your cards 4"),
        }
    }

    pub const fn key(self) -> &'static str {
        self.metadata().0
    }
    pub const fn label(self) -> &'static str {
        self.metadata().1
    }

    pub fn from_key(key: &str) -> Option<Self> {
        let own = (0..crate::own_faces::PLACES as u8).map(Self::Own);
        Self::ALL
            .into_iter()
            .chain(own)
            .find(|theme| theme.key() == key)
    }

    /// The built-in faces, then the sets that the player added.
    pub fn choices() -> Vec<Self> {
        let own = crate::own_faces::places().into_iter().map(Self::Own);
        Self::ALL.into_iter().chain(own).collect()
    }

    /// What it is called on screen.
    pub fn name(self) -> String {
        match self {
            Self::Own(place) => crate::own_faces::name(place),
            _ => self.label().to_owned(),
        }
    }

    pub fn next(self) -> Self {
        let choices = Self::choices();
        let now = choices.iter().position(|&theme| theme == self);
        choices[now.map_or(0, |now| (now + 1) % choices.len())]
    }

    /// (edge, paper) colours of the procedural plate and condensed fan band.
    fn plate(self) -> (u32, u32) {
        match self {
            Self::Classic => (0x9b998d, 0xfffbef),
            Self::LargeIndex => (0x343b3c, 0xffffff),
            Self::Traditional | Self::Own(_) => (0x8c8c8c, 0xffffff),
            // Sampled from the pictures, so a covered card matches its neighbours.
            Self::Illustrated => (0x8d8d8d, 0xfefefe),
            Self::Woodcut => (0xc0af8d, 0xf6f3ec),
            Self::Ornamental => (0xa8ab8e, 0xecf1d1),
            Self::RetroPixel => (0x323840, 0xffffff),
            Self::English => (0x000000, 0xffffff),
            Self::Cartoon => (0xb4b5b6, 0xf3f4f5),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackTheme {
    #[default]
    Lattice,
    Beacon,
    BlueDiagonal,
    RedDiagonal,
    GreenDots,
    VioletPlaid,
    Waves,
    NightSky,
    Argyle,
    Honeycomb,
    Chevron,
    Compass,
    Blossom,
    Sunburst,
    Leaves,
    Snowflakes,
    RoyalBlue,
    RoyalRed,
    RoyalPurple,
    RoyalGold,
    BlueFrame,
    FourSuits,
    /// The back of Palace, drawn by the shared card library.
    Crown,
    /// The player's own picture; not in `ALL`, since there may be none.
    Picture,
}
impl BackTheme {
    pub const ALL: [Self; 23] = [
        Self::Lattice,
        Self::Beacon,
        Self::BlueDiagonal,
        Self::RedDiagonal,
        Self::GreenDots,
        Self::VioletPlaid,
        Self::Waves,
        Self::NightSky,
        Self::Argyle,
        Self::Honeycomb,
        Self::Chevron,
        Self::Compass,
        Self::Blossom,
        Self::Sunburst,
        Self::Leaves,
        Self::Snowflakes,
        Self::RoyalBlue,
        Self::RoyalRed,
        Self::RoyalPurple,
        Self::RoyalGold,
        Self::BlueFrame,
        Self::FourSuits,
        Self::Crown,
    ];

    /// The word in the settings file and the name on screen.
    const fn metadata(self) -> (&'static str, &'static str) {
        match self {
            Self::Lattice => ("lattice", "Lattice"),
            Self::Beacon => ("beacon", "Beacon"),
            Self::BlueDiagonal => ("blue-diagonal", "Blue diagonal"),
            Self::RedDiagonal => ("red-diagonal", "Red diagonal"),
            Self::GreenDots => ("green-dots", "Green dots"),
            Self::VioletPlaid => ("violet-plaid", "Violet plaid"),
            Self::Waves => ("waves", "Waves"),
            Self::NightSky => ("night-sky", "Night sky"),
            Self::Argyle => ("argyle", "Argyle"),
            Self::Honeycomb => ("honeycomb", "Honeycomb"),
            Self::Chevron => ("chevron", "Chevron"),
            Self::Compass => ("compass", "Compass"),
            Self::Blossom => ("blossom", "Blossom"),
            Self::Sunburst => ("sunburst", "Sunburst"),
            Self::Leaves => ("leaves", "Leaves"),
            Self::RoyalBlue => ("royal-blue", "Royal blue"),
            Self::RoyalRed => ("royal-red", "Royal red"),
            Self::RoyalPurple => ("royal-purple", "Royal purple"),
            Self::RoyalGold => ("royal-gold", "Royal gold"),
            Self::BlueFrame => ("blue-frame", "Blue frame"),
            Self::FourSuits => ("four-suits", "Four suits"),
            Self::Crown => ("crown", "Palace crown"),
            Self::Snowflakes => ("snowflakes", "Snowflakes"),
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

    /// Drawn with threads on a plain card rather than as polygons.
    const fn is_threads(self) -> bool {
        matches!(
            self,
            Self::BlueDiagonal | Self::RedDiagonal | Self::GreenDots | Self::VioletPlaid
        )
    }
}

pub fn card_back_themed(r: Rect, theme: BackTheme) {
    let u = r.w.min(r.h) / 100.;
    if u <= 0. {
        return;
    }
    svg::see_card(r);
    if crate::view_options::current().contrast {
        plate(r, 6. * u, WHITE);
        plate(
            Rect::new(r.x + 3. * u, r.y + 3. * u, r.w - 6. * u, r.h - 6. * u),
            4. * u,
            BLACK,
        );
        draw_line(
            r.x + 9. * u,
            r.y + 9. * u,
            r.right() - 9. * u,
            r.bottom() - 9. * u,
            3. * u,
            WHITE,
        );
        draw_line(
            r.right() - 9. * u,
            r.y + 9. * u,
            r.x + 9. * u,
            r.bottom() - 9. * u,
            3. * u,
            WHITE,
        );
        return;
    }
    if theme == BackTheme::Picture {
        if !crate::own_picture::draw_back(r) {
            backs::draw(r, BackTheme::default());
        }
        return;
    }
    if crate::shared_card_art::back(r, theme) {
        return;
    }
    if !theme.is_threads() {
        return backs::draw(r, theme);
    }
    let (field, thread) = match theme {
        BackTheme::BlueDiagonal => (0x1f3f8f, 0x2b55b5),
        BackTheme::RedDiagonal => (0x9b1c22, 0xb8323a),
        BackTheme::GreenDots => (0x1d5e36, 0x4aa36a),
        BackTheme::VioletPlaid => (0x5a3d8a, 0x7d63ad),
        _ => unreachable!("polygon backs return above"),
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
    let inner = Rect::new(r.x + 2. * u, r.y + 2. * u, r.w - 4. * u, r.h - 4. * u);
    match theme {
        BackTheme::BlueDiagonal | BackTheme::RedDiagonal => {
            // Diagonal stripes clipped to the inner field by sampling lines per edge.
            let step = 9. * u;
            let mut k = -inner.h;
            while k < inner.w {
                let (x0, y0, x1, y1) = clip_diagonal(inner, k, theme == BackTheme::RedDiagonal);
                if x1 > x0 || y1 != y0 {
                    draw_line(x0, y0, x1, y1, 3. * u, rgb(thread));
                }
                k += step;
            }
        }
        BackTheme::GreenDots => {
            let step = 8. * u;
            let mut y = inner.y + step / 2.;
            while y < inner.y + inner.h {
                let mut x = inner.x + step / 2.;
                while x < inner.x + inner.w {
                    draw_circle(x, y, 1.6 * u, rgb(thread));
                    x += step;
                }
                y += step;
            }
        }
        BackTheme::VioletPlaid => {
            let step = 9. * u;
            let mut x = inner.x + step;
            while x < inner.x + inner.w {
                draw_line(
                    x,
                    inner.y,
                    x,
                    inner.y + inner.h,
                    2. * u,
                    Color::new(1., 1., 1., 0.16),
                );
                x += step;
            }
            let mut y = inner.y + step;
            while y < inner.y + inner.h {
                draw_line(
                    inner.x,
                    y,
                    inner.x + inner.w,
                    y,
                    2. * u,
                    Color::new(1., 1., 1., 0.16),
                );
                y += step;
            }
        }
        _ => unreachable!("polygon backs return above"),
    }
}
/// Endpoints of a 45 degree line `x - y = k` (relative to the rect origin),
/// or its mirror, clipped to the rect.
fn clip_diagonal(r: Rect, k: f32, mirror: bool) -> (f32, f32, f32, f32) {
    // Line: y = x - k, for x in [max(0,k), min(w, h + k)].
    let x0 = k.max(0.);
    let x1 = r.w.min(r.h + k);
    let (ya, yb) = (x0 - k, x1 - k);
    if mirror {
        (r.x + r.w - x0, r.y + ya, r.x + r.w - x1, r.y + yb)
    } else {
        (r.x + x0, r.y + ya, r.x + x1, r.y + yb)
    }
}
/// Pip positions as (column, row): column 0/1/2 is left/centre/right, row is the
/// fraction (0..=1) down the pip field. Rows past the middle are drawn inverted.
const PIPS: [&[(u8, f32)]; 10] = [
    &[(1, 0.5)],
    &[(1, 0.), (1, 1.)],
    &[(1, 0.), (1, 0.5), (1, 1.)],
    &[(0, 0.), (2, 0.), (0, 1.), (2, 1.)],
    &[(0, 0.), (2, 0.), (1, 0.5), (0, 1.), (2, 1.)],
    &[(0, 0.), (2, 0.), (0, 0.5), (2, 0.5), (0, 1.), (2, 1.)],
    &[
        (0, 0.),
        (2, 0.),
        (1, 0.25),
        (0, 0.5),
        (2, 0.5),
        (0, 1.),
        (2, 1.),
    ],
    &[
        (0, 0.),
        (2, 0.),
        (1, 0.25),
        (0, 0.5),
        (2, 0.5),
        (1, 0.75),
        (0, 1.),
        (2, 1.),
    ],
    &[
        (0, 0.),
        (2, 0.),
        (0, 0.333),
        (2, 0.333),
        (1, 0.5),
        (0, 0.667),
        (2, 0.667),
        (0, 1.),
        (2, 1.),
    ],
    &[
        (0, 0.),
        (2, 0.),
        (1, 0.167),
        (0, 0.333),
        (2, 0.333),
        (0, 0.667),
        (2, 0.667),
        (1, 0.833),
        (0, 1.),
        (2, 1.),
    ],
];
/// Ink for text and symbols drawn by us. The bright reds of some decks are hard
/// to read as text, so picture decks get a darker one here.
pub(crate) fn face_ink(suit: Suit, theme: FaceTheme) -> Color {
    let theme = if illustrated::has(theme) {
        FaceTheme::Traditional
    } else {
        theme
    };
    suit_ink(suit, theme, crate::appearance::four_colour_suits())
}

/// Whether picture decks get our corner index instead of their printed one.
fn own_index(theme: FaceTheme) -> bool {
    crate::view_options::current().contrast
        || (crate::appearance::four_colour_suits() && !illustrated::tints_corners(theme))
}

/// The deck's own ink, or the four suit colours.
pub(crate) fn suit_ink(suit: Suit, theme: FaceTheme, four: bool) -> Color {
    if four {
        // Hue as well as shape: green clubs and blue diamonds, dark enough to stay readable.
        match suit {
            Suit::Clubs => return rgb(0x14692e),
            Suit::Diamonds => return rgb(0x1b4fb0),
            _ => {}
        }
    }
    let red = matches!(suit, Suit::Diamonds | Suit::Hearts);
    rgb(match (red, theme) {
        (true, FaceTheme::LargeIndex) => 0x89132b,
        (false, FaceTheme::LargeIndex) => 0x111820,
        (true, FaceTheme::Classic) => 0xa22d3d,
        (false, FaceTheme::Classic) => 0x243b3d,
        (true, FaceTheme::Traditional | FaceTheme::Own(_)) => 0xc0262d,
        (false, FaceTheme::Traditional | FaceTheme::Own(_)) => 0x1a1a1a,
        (true, FaceTheme::Illustrated) => 0xff3333,
        (false, FaceTheme::Illustrated) => 0x333333,
        (true, FaceTheme::Woodcut) => 0xa62b22,
        (false, FaceTheme::Woodcut) => 0x23262b,
        (true, FaceTheme::RetroPixel) => 0xb32029,
        (false, FaceTheme::RetroPixel) => 0x111f1f,
        (true, FaceTheme::English) => 0xff5555,
        (true, FaceTheme::Ornamental | FaceTheme::Cartoon) => 0xff0000,
        (false, FaceTheme::English | FaceTheme::Ornamental | FaceTheme::Cartoon) => 0x000000,
    })
}

/// What a joker shows in its corners and on the strip of it that a column leaves.
const JOKER: &str = "Joker";

pub(crate) fn rank_label(rank: u8) -> &'static str {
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
        13 => "K",
        _ => JOKER,
    }
}

fn band_metrics(height: f32, large: bool) -> (f32, f32, f32) {
    let font = (height * if large { 0.96 } else { 0.87 }).round();
    let baseline = height * 0.81;
    let pip_radius = height * 0.26;
    (font, baseline, pip_radius)
}

/// Render only the part of a face-up tableau card which is still exposed.
pub fn face_band(r: Rect, card: Card, theme: FaceTheme) {
    svg::see_card(r);
    let large = theme == FaceTheme::LargeIndex;
    let (font, baseline, radius) = band_metrics(r.h, large);
    if font < 1. {
        return;
    }
    plate(r, 4., rgb(theme.plate().0));
    plate(
        Rect::new(r.x + 1.2, r.y + 1.2, r.w - 2.4, r.h - 1.2),
        2.8,
        rgb(theme.plate().1),
    );
    let ink = if own_index(theme) || card.is_joker() {
        face_ink(card.suit, theme)
    } else if illustrated::label(r, card, theme) {
        return;
    } else {
        suit_ink(card.suit, theme, false)
    };
    let label = rank_label(card.rank.value());
    let x = r.x + 6.;
    // A Ten is too wide for the narrowest cards at full size.
    let room = r.w - 9.;
    let radius = if card.is_joker() { 0. } else { radius };
    let wanted = index_width(label, font) + 2. * radius + 3.;
    let shrink = (room / wanted).min(1.);
    let (font, radius) = ((font * shrink).floor().max(1.), radius * shrink);
    index(label, x, r.y + baseline, font, ink);
    if card.is_joker() {
        return;
    }
    let width = index_width(label, font);
    pip(
        card.suit,
        x + width + radius + 3.,
        r.y + r.h * 0.54,
        radius,
        ink,
    );
}

/// Where the corner suit of the usual drawn faces ends, as a share of the card.
pub(crate) const DRAWN_CORNER: f32 = 32.4 / 134.;

/// How much of a card's height shows its corner rank and suit, with a little
/// paper below them.
pub fn index_share(theme: FaceTheme) -> f32 {
    const MARGIN: f32 = 0.02;
    let drawn = if theme == FaceTheme::LargeIndex {
        38.2 / 134.
    } else {
        DRAWN_CORNER
    };
    let printed = illustrated::corner_share(theme);
    // Our own index is painted over the deck's, which may reach further down.
    let share = printed.map_or(drawn, |printed| {
        if own_index(theme) {
            printed.max(drawn)
        } else {
            printed
        }
    });
    share + MARGIN
}

/// A face-up card of which only the strip above the next card shows: its own
/// face if the strip holds the corner rank and suit, otherwise a label.
pub fn covered_face(r: Rect, shown: f32, card: Card, theme: FaceTheme) {
    if solgame_app::board::index_strip(r.size()).is_some_and(|needed| shown >= needed - 0.1) {
        face_themed(r, card, theme);
    } else {
        face_band(Rect::new(r.x, r.y, r.w, shown), card, theme);
    }
}

/// Draw face-up cards that travel together: one that lies partly under the next
/// looks as it does in a column.
pub fn stacked_faces(cards: &[(Card, Rect)], theme: FaceTheme) {
    for (i, &(card, r)) in cards.iter().enumerate() {
        match cards.get(i + 1).and_then(|&(_, next)| strip_above(r, next)) {
            Some(shown) => covered_face(r, shown, card, theme),
            None => face_themed(r, card, theme),
        }
    }
}

/// How much of a card shows above the next one, if that lies straight below it.
fn strip_above(r: Rect, next: Rect) -> Option<f32> {
    let down = next.y - r.y;
    ((next.x - r.x).abs() < 1. && down > 0. && down < r.h).then_some(down)
}

/// Draw text rotated half a turn about its baseline origin `(x, y)`.
fn strong_upside_down(text: &str, x: f32, y: f32, size: f32, color: Color) {
    before_text(text, size, true);
    with_font(true, |font| {
        let params = TextParams {
            font,
            font_size: font_size(size),
            color,
            rotation: std::f32::consts::PI,
            ..Default::default()
        };
        draw_text_ex(text, x, y, params);
    });
}

/// The face of a card on a table with very many columns: the label its covered
/// neighbours show, at the same place and size, above one large pip. Only for the
/// themes drawn in code; the others show their pictures at every size.
fn narrow_face(r: Rect, card: Card, theme: FaceTheme) {
    const LABEL: f32 = 22.;
    plate(Rect::new(r.x, r.y + 1., r.w, r.h), 4., rgb(theme.plate().0));
    plate(r, 4., rgb(theme.plate().1));
    let label = LABEL.min(r.h * 0.4);
    face_band(Rect::new(r.x, r.y, r.w, label), card, theme);
    let ink = face_ink(card.suit, theme);
    let y = r.y + label + (r.h - label) * 0.46;
    if card.is_joker() {
        return jester(vec2(r.center().x, y), r.w * 0.3, ink);
    }
    pip(card.suit, r.center().x, y, r.w * 0.24, ink);
}

pub fn face_themed(r: Rect, c: Card, theme: FaceTheme) {
    if r.w <= 0. || r.h <= 0. {
        return;
    }
    svg::see_card(r);
    let contrast = crate::view_options::current().contrast;
    if contrast {
        draw_rectangle_lines(r.x - 1., r.y - 1., r.w + 2., r.h + 2., 5., WHITE);
    }
    if c.is_joker() {
        return joker(r, c, theme);
    }
    // A picture deck keeps its pictures, so that the whole table looks alike,
    // unless the player asked for a clearer index than it has.
    if solgame_app::board::is_narrow_card(r.w) && (own_index(theme) || !illustrated::has(theme)) {
        return narrow_face(r, c, theme);
    }
    if crate::shared_card_art::face(r, c, theme) {
        return;
    }
    let illustrated = illustrated::draw(r, c, theme);
    if illustrated && !own_index(theme) {
        return;
    }
    // Everything is laid out on a 96 x 134 reference card and scaled to `r`.
    let u = r.w / 96.;
    let v = r.h / 134.;
    let large = theme == FaceTheme::LargeIndex;
    // The pips of English Pattern stand closer to the edge than our index is wide.
    let tight = illustrated && theme == FaceTheme::English;
    let room = if tight { 14.5 } else { 20. };
    if illustrated {
        // Keep the original centre illustration and replace both baked-in indices.
        let mut cover = Rect::new(u, v, room * u, 35. * v);
        if let Some(area) = illustrated::index_area(theme) {
            let printed = Rect::new(area.x * r.w, area.y * r.h, area.w * r.w, area.h * r.h);
            cover = cover.combine_with(printed);
        }
        for (x, y) in [
            (r.x + cover.x, r.y + cover.y),
            (r.right() - cover.right(), r.bottom() - cover.bottom()),
        ] {
            let paper = rgb(theme.plate().1);
            plate(Rect::new(x, y, cover.w, cover.h), 3. * u, paper);
        }
    } else {
        plate(
            Rect::new(r.x, r.y + 1.5 * u, r.w, r.h),
            7. * u,
            rgb(0x142824),
        );
        plate(r, 7. * u, rgb(theme.plate().0));
        plate(
            Rect::new(r.x + u, r.y + u, r.w - 2. * u, r.h - 2. * u),
            6. * u,
            rgb(theme.plate().1),
        );
    }
    let ink = face_ink(c.suit, theme);
    let rank = c.rank.value();
    let label = rank_label(rank);

    // Corner index: rank over suit at the top left, repeated turned at the bottom right.
    let size = (if large { 19. } else { 16. }) * u * if rank == 10 { 0.86 } else { 1. };
    // The index column's centre, from the edge.
    let col = if tight {
        8.2
    } else if large {
        11.5
    } else {
        10.
    } * u;
    let mut width = index_width(label, size);
    let mut size = size;
    let most = (room - 2.) * u;
    if tight && width > most {
        size *= most / width;
        width = most;
    }
    let rank_y = r.y + (if large { 5. + 19. } else { 5. + 15. }) * v;
    let suit_y = r.y + (if large { 5. + 19. + 9. } else { 5. + 15. + 8. }) * v;
    let pip_s = (if large { 5.2 } else { 4.4 }) * u;
    index(label, r.x + col - width / 2., rank_y, size, ink);
    pip(c.suit, r.x + col, suit_y, pip_s, ink);
    strong_upside_down(
        label,
        r.x + r.w - col + width / 2.,
        r.y + r.h - (rank_y - r.y),
        size,
        ink,
    );
    pip_dir(
        c.suit,
        r.x + r.w - col,
        r.y + r.h - (suit_y - r.y),
        pip_s,
        ink,
        true,
    );

    if illustrated {
        return;
    }
    let cx = r.x + r.w / 2.;
    if rank <= 10 {
        if rank == 1 {
            pip(c.suit, cx, r.y + r.h / 2., 22. * u, ink);
            return;
        }
        let cols = [33., 48., 63.];
        for &(col, row) in PIPS[usize::from(rank - 1)] {
            pip_dir(
                c.suit,
                r.x + cols[usize::from(col)] * u,
                r.y + (26. + 82. * row) * v,
                7.6 * u,
                ink,
                row > 0.5,
            );
        }
    } else {
        court(r, rank, c.suit, ink, large);
    }
}

/// Our own joker on the paper of the chosen cards, which have none themselves.
fn joker(r: Rect, card: Card, theme: FaceTheme) {
    if solgame_app::board::is_narrow_card(r.w) {
        return narrow_face(r, card, theme);
    }
    let u = r.w / 96.;
    let v = r.h / 134.;
    plate(
        Rect::new(r.x, r.y + 1.5 * u, r.w, r.h),
        7. * u,
        rgb(0x142824),
    );
    plate(r, 7. * u, rgb(theme.plate().0));
    plate(
        Rect::new(r.x + u, r.y + u, r.w - 2. * u, r.h - 2. * u),
        6. * u,
        rgb(theme.plate().1),
    );
    let ink = face_ink(card.suit, theme);
    let size = 17. * u;
    let (left, base) = (r.x + 6. * u, r.y + 19. * v);
    index(JOKER, left, base, size, ink);
    strong_upside_down(
        JOKER,
        r.right() - 6. * u,
        r.bottom() - (base - r.y),
        size,
        ink,
    );
    jester(r.center(), 27. * u.min(v), ink);
}

/// The dimmed picture of a joker on an empty pile, in one ink.
pub(crate) fn joker_mark(slot: Rect, ink: Color) {
    let size = 17. * slot.w / 96.;
    let x = slot.center().x - index_width(JOKER, size) / 2.;
    index(JOKER, x, slot.y + slot.h * 0.86, size, ink);
    jester_cap(slot.center(), 27. * slot.w / 96., ink, ink);
}

/// A jester's head in a cap with three bells, `s` from its middle to its side.
fn jester(at: Vec2, s: f32, ink: Color) {
    let p = |x: f32, y: f32| at + vec2(x, y) * s;
    let disc = |x: f32, y: f32, radius: f32, color: Color| {
        let q = p(x, y);
        draw_circle(q.x, q.y, radius * s, color);
    };
    let gold = rgb(0xc49a3a);
    for x in [-0.6, -0.2, 0.2, 0.6] {
        draw_triangle(p(x - 0.24, 0.72), p(x + 0.24, 0.72), p(x * 1.2, 1.16), ink);
        disc(x * 1.2, 1.16, 0.08, gold);
    }
    disc(0., 0.34, 0.47, rgb(0xf3d9b8));
    jester_cap(at, s, ink, gold);
    for (x, y) in BELLS {
        disc(x, y, 0.05, ink);
    }
    for x in [-0.17, 0.17] {
        disc(x, 0.36, 0.055, ink);
    }
    let smile = [(-0.2, 0.52), (-0.08, 0.61), (0.08, 0.61), (0.2, 0.52)];
    for pair in smile.windows(2) {
        let (a, b) = (p(pair[0].0, pair[0].1), p(pair[1].0, pair[1].1));
        draw_line(a.x, a.y, b.x, b.y, 0.06 * s, ink);
    }
}

const BELLS: [(f32, f32); 3] = [(-1., 0.08), (1., 0.08), (0., -0.98)];

/// The cap alone: two horns that hang down and one that stands up.
fn jester_cap(at: Vec2, s: f32, ink: Color, trim: Color) {
    let p = |x: f32, y: f32| at + vec2(x, y) * s;
    for side in [-1., 1.] {
        let tip = p(side * 0.62, -0.62);
        draw_triangle(p(side * 0.5, 0.2), p(-side * 0.02, 0.2), tip, ink);
        draw_triangle(p(side * 0.5, 0.2), tip, p(side, 0.02), ink);
    }
    draw_triangle(p(-0.36, 0.1), p(0.36, 0.1), p(0., -0.95), trim);
    let (a, b) = (p(-0.52, 0.17), p(0.52, 0.17));
    draw_line(a.x, a.y, b.x, b.y, 0.14 * s, trim);
    for (x, y) in BELLS {
        let q = p(x, y);
        draw_circle(q.x, q.y, 0.13 * s, trim);
    }
}

/// A framed court panel with an original double-ended bust, in suit colours.
fn court(r: Rect, rank: u8, suit: Suit, ink: Color, large: bool) {
    let u = r.w / 96.;
    let v = r.h / 134.;
    let k = u.min(v); // uniform scale for the figure so it never leaves its panel
    let red = matches!(suit, Suit::Diamonds | Suit::Hearts);
    let panel = Rect::new(r.x + 22. * u, r.y + 20. * v, 52. * u, 94. * v);
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        rgb(if red { 0xfbeedd } else { 0xeef1f6 }),
    );
    draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 1.5 * u, ink);
    let gold = rgb(if large { 0x8a6420 } else { 0xc49a3a });
    let skin = rgb(0xf3d9b8);
    let cx = panel.x + panel.w / 2.;
    let cy = panel.y + panel.h / 2.;
    for dir in [-1., 1.] {
        // Local coordinates: dx right, dy away from the centre line towards the panel edge.
        let p = |dx: f32, dy: f32| vec2(cx + dx * k, cy + dir * dy * k);
        let t = |a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color| {
            draw_triangle(p(a.0, a.1), p(b.0, b.1), p(c.0, c.1), col)
        };
        let quad = |a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32), col: Color| {
            t(a, b, c, col);
            t(a, c, d, col);
        };
        let disc = |dx: f32, dy: f32, rad: f32, col: Color| {
            let q = p(dx, dy);
            draw_circle(q.x, q.y, rad * k, col);
        };
        // Robe with a gold hem and a pale collar.
        quad((-19., 3.), (19., 3.), (12., 19.), (-12., 19.), ink);
        quad((-12., 19.), (12., 19.), (11., 21.), (-11., 21.), gold);
        t((-6., 19.), (6., 19.), (0., 11.), rgb(0xfffbef));
        // Hair for the queen sits behind the head.
        if rank == 12 {
            disc(-8., 28., 4.5, ink);
            disc(8., 28., 4.5, ink);
        }
        disc(0., 28., 8., skin);
        disc(-3., 29., 1., ink);
        disc(3., 29., 1., ink);
        match rank {
            13 => {
                quad((-9., 34.), (9., 34.), (9., 38.), (-9., 38.), gold);
                for dx in [-9., 0., 9.] {
                    t((dx - 4.5, 38.), (dx + 4.5, 38.), (dx, 45.), gold);
                    disc(dx, 45.5, 1.4, ink);
                }
            }
            12 => {
                quad((-8., 34.), (8., 34.), (8., 37.), (-8., 37.), gold);
                for dx in [-7., 0., 7.] {
                    disc(dx, 40., 2.6, gold);
                }
                disc(0., 44., 1.6, ink);
            }
            _ => {
                t((-9., 34.), (9., 34.), (0., 43.), ink);
                quad((-10., 34.), (10., 34.), (10., 36.), (-10., 36.), gold);
                let a = p(5., 38.);
                let b = p(18., 46.);
                draw_line(a.x, a.y, b.x, b.y, 2. * k, gold);
            }
        }
        let q = p(-16., 39.);
        pip_dir(suit, q.x, q.y, 4.2 * k, ink, dir > 0.);
    }
    draw_line(panel.x, cy, panel.x + panel.w, cy, 1. * u, ink);
}

/// Draw `draw` squeezed horizontally about the vertical centre line of `r`.
fn squeezed(r: Rect, scale: f32, draw: impl FnOnce()) {
    let cx = r.x + r.w / 2.;
    let matrix = Mat4::from_translation(vec3(cx, 0., 0.))
        * Mat4::from_scale(vec3(scale, 1., 1.))
        * Mat4::from_translation(vec3(-cx, 0., 0.));
    crate::render_gl::transformed(matrix, draw);
}

/// Draw `draw` turned by `angle` radians around the centre of `r`.
pub fn turned(r: Rect, angle: f32, draw: impl FnOnce()) {
    if angle == 0. {
        return draw();
    }
    let center = r.center().extend(0.);
    let matrix = Mat4::from_translation(center)
        * Mat4::from_rotation_z(angle)
        * Mat4::from_translation(-center);
    crate::render_gl::transformed(matrix, draw);
}

/// Horizontal scale of a card turning over: 1 -> 0 -> 1 as `phase` runs 0..1,
/// and whether the face (second half) is the side showing.
pub fn flip_shape(phase: f32) -> (f32, bool) {
    let phase = phase.clamp(0., 1.);
    (
        (phase * std::f32::consts::PI).cos().abs().max(0.02),
        phase >= 0.5,
    )
}

/// A card part way (0..1) through turning to `face_up`: its other side for the
/// first half, squeezed through an edge-on moment in the middle.
pub fn card_turning(
    r: Rect,
    phase: f32,
    card: Card,
    face_up: bool,
    theme: FaceTheme,
    back: BackTheme,
) {
    let (scale, over) = flip_shape(phase);
    squeezed(r, scale, || {
        if over == face_up {
            face_themed(r, card, theme);
        } else {
            card_back_themed(r, back);
        }
    });
}

/// Draw the cards on their way between piles, above the board.
pub fn draw_flights(theme: FaceTheme) {
    let back = crate::card_flight::with(|f| f.back());
    let flying = crate::card_flight::with(|f| f.finish());
    for (i, flown) in flying.iter().enumerate() {
        let r = flown.rect;
        let above = flying
            .get(i + 1)
            .filter(|next| flown.angle == 0. && next.angle == 0. && next.turn.is_none())
            .and_then(|next| strip_above(r, next.rect));
        turned(r, flown.angle, || match flown.turn {
            Some(phase) => card_turning(r, phase, flown.card, flown.face_up, theme, back),
            None if flown.face_up => match above {
                Some(shown) => covered_face(r, shown, flown.card, theme),
                None => face_themed(r, flown.card, theme),
            },
            None => card_back_themed(r, back),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn condensed_indices_fit_exposed_bands_at_nominal_and_narrow_scales() {
        use solgame_app::board::{BoardLayout, TableauView};
        struct Stack(usize, usize);
        impl TableauView for Stack {
            fn column_count(&self) -> usize {
                1
            }
            fn face_up(&self, _: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
                (0..self.0 + self.1).map(|i| i >= self.0)
            }
        }
        let board = BoardLayout::KLONDIKE;
        for stack in [Stack(0, 7), Stack(0, 13), Stack(6, 13)] {
            let cards = board.column(&stack, 0);
            let band = cards[stack.0 + 1].y - cards[stack.0].y;
            for scale in [0.72, 0.8, 800. / 685., 1080. / 685.] {
                for large in [false, true] {
                    let (font, baseline, radius) = band_metrics(band, large);
                    assert!(font * scale >= 8.);
                    assert!(radius * 2. * scale >= 5.);
                    assert!(baseline < band);
                    let center = 0.54 * band;
                    assert!(center - radius > 0. && center + radius < band);
                    assert!(6. + font * 2. + radius * 2. + 3. < board.card_width);
                }
            }
        }
        assert_eq!(rank_label(10), "10");
    }

    #[test]
    fn a_turn_narrows_to_an_edge_and_swaps_sides_at_the_midpoint() {
        assert_eq!(flip_shape(0.0), (1.0, false));
        let (edge, _) = flip_shape(0.5);
        assert!(edge <= 0.03);
        assert!(!flip_shape(0.49).1 && flip_shape(0.5).1);
        let (end, face) = flip_shape(1.0);
        assert!((end - 1.0).abs() < 1e-5 && face);
    }

    #[test]
    fn a_card_is_covered_only_by_one_straight_below_it() {
        let card = Rect::new(100., 100., 80., 100.);
        assert_eq!(strip_above(card, card.offset(vec2(0., 30.))), Some(30.));
        for apart in [vec2(0., 0.), vec2(0., 120.), vec2(20., 30.), vec2(0., -30.)] {
            assert_eq!(strip_above(card, card.offset(apart)), None);
        }
    }

    #[test]
    fn every_deck_keeps_its_corner_above_the_middle_of_the_card() {
        for theme in FaceTheme::ALL {
            let share = index_share(theme);
            assert!((0.2..0.5).contains(&share), "{theme:?}: {share}");
            if let Some(area) = illustrated::index_area(theme) {
                assert!(share > area.bottom(), "{theme:?}");
            }
        }
    }

    #[test]
    fn pip_counts_are_correct() {
        for (i, pips) in PIPS.iter().enumerate() {
            assert_eq!(pips.len(), if i == 0 { 1 } else { i + 1 });
        }
    }
    #[test]
    fn cycling_visits_every_face_and_back_in_order() {
        for (i, face) in FaceTheme::ALL.into_iter().enumerate() {
            assert_eq!(face.next(), FaceTheme::ALL[(i + 1) % FaceTheme::ALL.len()]);
        }
        for (i, back) in BackTheme::ALL.into_iter().enumerate() {
            assert_eq!(back.index(), i);
            assert_eq!(back.next().index(), (i + 1) % BackTheme::ALL.len());
        }
    }
}

#[test]
fn four_suit_indices_are_distinct_on_every_deck() {
    for deck in FaceTheme::ALL {
        let colours = Suit::ALL.map(|s| suit_ink(s, deck, true));
        for (i, c) in colours.iter().enumerate() {
            assert!(!colours[..i].contains(c));
        }
    }
}

#[test]
fn only_a_glyph_that_was_not_asked_for_before_counts_as_added() {
    let mut glyphs = Glyphs::default();
    glyphs.note("deal", 14);
    assert!(std::mem::take(&mut glyphs.added));
    glyphs.note("lead", 14);
    assert!(!glyphs.added);
    glyphs.note("lead", 15);
    assert!(glyphs.added);
}

#[test]
fn text_shrinks_only_as_much_as_it_must() {
    assert_eq!(fitted_to(80., 16., 100.), 16.);
    assert_eq!(fitted_to(100., 16.5, 100.), 16.5);
    assert_eq!(fitted_to(200., 16., 100.), 8.);
    assert_eq!(fitted_to(150., 16., 100.), 10.);
    assert_eq!(fitted_to(150., 16., -5.), 1.);
}

#[test]
fn the_longest_start_that_fits_ends_between_letters() {
    let letters = |most: usize| move |start: &str| start.chars().count() <= most;
    assert_eq!(longest("åäö", letters(2)), 4);
    assert_eq!(longest("åäö", letters(9)), 6);
    assert_eq!(longest("åäö", letters(0)), 0);
    assert_eq!(longest("", letters(1)), 0);
}
