//! Optional native terminal graphics. One opaque, clipped picture of the board
//! avoids protocol-dependent card overlap; input uses the exact same projection.
//! Kitty receives it in tiles, so that a change sends only the tiles it touches.
use super::board::{Board, DragPreview, Look, Picture};
mod drag;
#[cfg(all(feature = "window", target_os = "linux"))]
pub(super) mod framebuffer;
use drag::KittyDrag;
use ratatui::{
    layout::{Rect, Size},
    style::Color,
    Frame,
};
use ratatui_image::{
    picker::{cap_parser::QueryStdioOptions, Capability, Picker, ProtocolType},
    protocol::{iterm2::Iterm2, kitty::Kitty, sixel::Sixel, Protocol},
    FontSize, Image,
};
use solgame_app::{
    card_art,
    card_scene::{self, Mark, Node, Surface, PILOT},
    generic_table::GenericTable,
    geometry,
};
use solgame_core::engine::Action;
use std::{
    collections::HashMap,
    io::{self, IsTerminal, Write as _},
    time::{Duration, Instant},
};
use terminal_image::{imageops, DynamicImage, Rgba, RgbaImage};

const FELT: Rgba<u8> = Rgba([0, 95, 0, 255]);
const SLOT: Rgba<u8> = Rgba([115, 160, 115, 255]);
const MAX_PIXELS: u32 = 2_000_000;
const BACK: usize = 52; // Royal Blue, the same source as the window deck.

/// The upstream picker would modify tmux's allow-passthrough setting
/// during detection. The first pilot never probes or changes multiplexers.
fn multiplexer(term: &str, program: &str, tmux: bool, screen: bool) -> bool {
    tmux || screen || term.starts_with("tmux") || term.starts_with("screen") || program == "tmux"
}

/// Kitty and Sixel must have actually replied to the protocol query.
/// iTerm2 has no equivalent capability reply; opt in specifically before
/// using the library's environment inference.
const ANSWER_TIME: std::time::Duration = std::time::Duration::from_secs(1);
pub(super) const NO_ANSWER: &str = "the terminal did not answer";

fn accepted_protocol(kind: ProtocolType, caps: &[Capability], allow_iterm2: bool) -> bool {
    match kind {
        ProtocolType::Kitty => caps.contains(&Capability::Kitty),
        ProtocolType::Sixel => caps.contains(&Capability::Sixel),
        ProtocolType::Iterm2 => {
            allow_iterm2
                && caps
                    .iter()
                    .any(|cap| matches!(cap, Capability::CellSize(Some(_))))
        }
        ProtocolType::Halfblocks => false,
    }
}

/// Kitty's Unicode placements use ANSI foreground RGB as the image ID.
fn colour_fallback(kind: ProtocolType, no_colour: Option<&str>) -> Option<&'static str> {
    (kind == ProtocolType::Kitty && no_colour.is_some_and(|value| !value.is_empty()))
        .then_some("Kitty requires colour; unset NO_COLOR")
}

/// Keep the *painted* rectangle bounded, rather than rejecting a large
/// terminal. The surrounding cells remain ordinary terminal felt. The same
/// viewport is provided to projection, painting and hit testing.
fn viewport(kind: ProtocolType, font: FontSize, area: Rect) -> Option<Rect> {
    const MIN_W: u64 = 48;
    const MIN_H: u64 = 12;
    const MAX_CELLS: u64 = 200; // below Kitty's finite placeholder table
    if kind == ProtocolType::Halfblocks
        || !(4..=256).contains(&font.width)
        || !(6..=256).contains(&font.height)
    {
        return None;
    }
    let pixels_per_cell = u64::from(font.width) * u64::from(font.height);
    let budget = u64::from(MAX_PIXELS) / pixels_per_cell;
    // XTerm's default Sixel graphics geometry clips each dimension at
    // 1000 pixels, regardless of terminal size. Do not send an image larger
    // than that without a negotiated graphics-geometry contract.
    let cell_limit = |pixels_per_cell: u16| {
        if kind == ProtocolType::Sixel {
            MAX_CELLS.min(1000 / u64::from(pixels_per_cell))
        } else {
            MAX_CELLS
        }
    };
    let (mut width, mut height) = (
        u64::from(area.width).min(cell_limit(font.width)),
        u64::from(area.height).min(cell_limit(font.height)),
    );
    if width < MIN_W || height < MIN_H || budget < MIN_W * MIN_H {
        return None;
    }
    if width * height > budget {
        let factor = (budget as f64 / (width * height) as f64).sqrt();
        width = ((width as f64 * factor).floor() as u64)
            .max(MIN_W)
            .min(budget / MIN_H);
        height = height.min(((height as f64 * factor).floor() as u64).max(MIN_H));
        height = height.min(budget / width);
    }
    let (width, height) = (width as u16, height as u16);
    Some(Rect::new(
        area.x.saturating_add((area.width - width) / 2),
        area.y.saturating_add((area.height - height) / 2),
        width,
        height,
    ))
}

#[derive(Default)]
struct Art {
    shared: bool,
    sprites: HashMap<Surface, RgbaImage>,
    size: (u32, u32),
    cards: HashMap<usize, RgbaImage>,
}

impl Art {
    fn resize(&mut self, width: u32, height: u32) {
        if self.size != (width, height) {
            self.size = (width, height);
            self.cards.clear();
            self.sprites.clear();
        }
    }

    fn bound_cache(&mut self, width: u32, height: u32, present: bool) {
        const CACHE_BYTES: u64 = 32 * 1024 * 1024;
        let bytes = u64::from(width) * u64::from(height) * 4;
        if !present
            && bytes * (self.cards.len() as u64 + self.sprites.len() as u64 + 1) > CACHE_BYTES
        {
            self.cards.clear();
            self.sprites.clear();
        }
    }

    fn sprite(&mut self, surface: Surface, width: u32, height: u32) -> Option<&RgbaImage> {
        self.resize(width, height);
        self.bound_cache(width, height, self.sprites.contains_key(&surface));
        if let std::collections::hash_map::Entry::Vacant(entry) = self.sprites.entry(surface) {
            entry.insert(RgbaImage::from_raw(
                width,
                height,
                card_scene::raster(surface, PILOT, width, height)?,
            )?);
        }
        self.sprites.get(&surface)
    }

    fn paint(&mut self, image: &mut RgbaImage, node: Node) -> Option<()> {
        let r = node.bounds;
        imageops::overlay(
            image,
            self.sprite(node.surface, r.w as u32, r.h as u32)?,
            r.x as i64,
            r.y as i64,
        );
        Some(())
    }

    fn card(&mut self, design: usize, width: u32, height: u32) -> Option<&RgbaImage> {
        self.resize(width, height);
        self.bound_cache(width, height, self.cards.contains_key(&design));
        if let std::collections::hash_map::Entry::Vacant(entry) = self.cards.entry(design) {
            entry.insert(RgbaImage::from_raw(
                width,
                height,
                card_art::raster(design, width, height)?,
            )?);
        }
        self.cards.get(&design)
    }
}

/// Clipped pixel drawing for a solid outline (including a partially visible card).
fn outline(
    image: &mut RgbaImage,
    x: i64,
    y: i64,
    width: u32,
    height: u32,
    color: Rgba<u8>,
    thickness: i64,
) {
    for iy in y.max(0)..(y + i64::from(height)).min(i64::from(image.height())) {
        for ix in x.max(0)..(x + i64::from(width)).min(i64::from(image.width())) {
            let (dx, dy) = (ix - x, iy - y);
            if dx < thickness
                || dy < thickness
                || dx >= i64::from(width) - thickness
                || dy >= i64::from(height) - thickness
            {
                image.put_pixel(ix as u32, iy as u32, color);
            }
        }
    }
}

fn mark_color(mark: Color) -> Rgba<u8> {
    let rgb = match mark {
        Color::Indexed(220) => [255, 215, 0],   // keyboard focus
        Color::Indexed(117) => [135, 215, 255], // held
        Color::Indexed(213) => [255, 135, 255], // hint
        _ => [240, 240, 240],
    };
    Rgba([rgb[0], rgb[1], rgb[2], 255])
}

/// A small pixel marker, not replacement card artwork. Use this for pile
/// counts and ranks/suits that the rules display on otherwise empty slots.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'o' => [0, 0, 14, 17, 17, 17, 14],
        'k' => [16, 16, 18, 20, 24, 20, 18],
        '/' => [1, 2, 2, 4, 8, 8, 16],
        '♣' => [4, 14, 4, 31, 14, 4, 14],
        '♦' => [4, 14, 31, 31, 31, 14, 4],
        '♥' => [0, 10, 31, 31, 14, 4, 0],
        '♠' => [4, 14, 31, 31, 10, 4, 14],
        _ => [0; 7],
    }
}

fn label(
    image: &mut RgbaImage,
    at: (i64, i64),
    card: (u32, u32),
    text: &str,
    badge: bool,
    em: u32,
) {
    let text = if text == "Joker" { "Jok" } else { text };
    let count = text.chars().count() as u32;
    if count == 0 {
        return;
    }
    let scale = (em / 4)
        .max(1)
        .min(card.0 / (6 * count + 2))
        .min(card.1 / 10);
    if scale == 0 {
        return;
    }
    let w = (6 * count + 1) * scale;
    let h = 9 * scale;
    let (x0, y0) = (at.0 + i64::from(scale), at.1 + i64::from(scale));
    let put = |image: &mut RgbaImage, x: i64, y: i64, colour: Rgba<u8>| {
        if x >= 0 && y >= 0 && x < i64::from(image.width()) && y < i64::from(image.height()) {
            image.put_pixel(x as u32, y as u32, colour);
        }
    };
    if badge {
        for y in 0..h {
            for x in 0..w {
                put(
                    image,
                    x0 + i64::from(x),
                    y0 + i64::from(y),
                    Rgba([15, 40, 35, 255]),
                );
            }
        }
    }
    let ink = if badge {
        Rgba([255, 255, 255, 255])
    } else {
        SLOT
    };
    for (column, c) in text.chars().enumerate() {
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for bit in 0..5 {
                if bits & (1 << (4 - bit)) == 0 {
                    continue;
                }
                let sx = (1 + column as u32 * 6 + bit) * scale;
                let sy = (1 + row as u32) * scale;
                for y in 0..scale {
                    for x in 0..scale {
                        put(image, x0 + i64::from(sx + x), y0 + i64::from(sy + y), ink);
                    }
                }
            }
        }
    }
}

/// Match terminal cells outside the bounded pixel viewport to the shared
/// table's exact felt. Plain text and the ordinary graphical pilot retain
/// their existing indexed background.
fn board_background(shared: bool) -> Color {
    if shared {
        let [r, g, b, _] = PILOT.background;
        Color::Rgb(r, g, b)
    } else {
        super::board::FELT
    }
}

fn compose(picture: &Picture, font: FontSize, art: &mut Art) -> Option<RgbaImage> {
    let background = if art.shared {
        Rgba(PILOT.background)
    } else {
        FELT
    };
    compose_on(picture, font, art, background)
}

fn compose_on(
    picture: &Picture,
    font: FontSize,
    art: &mut Art,
    background: Rgba<u8>,
) -> Option<RgbaImage> {
    let (fw, fh) = (u32::from(font.width), u32::from(font.height));
    let (width, height) = (
        u32::from(picture.area.width) * fw,
        u32::from(picture.area.height) * fh,
    );
    if width == 0 || height == 0 || width.checked_mul(height)? > MAX_PIXELS {
        return None;
    }
    let mut image = RgbaImage::from_pixel(width, height, background);
    let (cw, ch) = (
        u32::try_from(picture.width).ok()? * fw,
        u32::try_from(picture.height).ok()? * fh,
    );
    if cw == 0 || ch == 0 {
        return None;
    }
    for card in &picture.cards {
        let x = i64::from(card.x) * i64::from(fw);
        let y = i64::from(card.y) * i64::from(fh);
        if x + i64::from(cw) <= 0
            || y + i64::from(ch) <= 0
            || x >= i64::from(width)
            || y >= i64::from(height)
        {
            continue;
        }
        let bounds = geometry::Rect::new(x as f32, y as f32, cw as f32, ch as f32);
        if art.shared {
            let surface = match card.look {
                Look::Face(face) => Surface::Face(face),
                Look::Back(_) => Surface::Back,
                Look::Empty => Surface::Slot,
            };
            art.paint(&mut image, Node::new(bounds, surface))?;
        }
        match card.look {
            Look::Face(face) if !art.shared => imageops::overlay(
                &mut image,
                art.card(card_art::terminal_index(face), cw, ch)?,
                x,
                y,
            ),
            Look::Back(_) if !art.shared => {
                imageops::overlay(&mut image, art.card(BACK, cw, ch)?, x, y)
            }
            Look::Face(_) | Look::Back(_) => {}
            Look::Empty => {
                // Slots remain recognisably empty. A fixed foundation uses the
                // rank and suit corner from the unmodified English Ace as a
                // muted stencil, rather than inventing a second card font.
                if !art.shared {
                    outline(&mut image, x, y, cw, ch, SLOT, 1);
                }
                if let Some(face) = card.empty_card {
                    let source = art.card(card_art::terminal_index(face), cw, ch)?;
                    for cy in 0..ch / 3 {
                        for cx in 0..cw / 3 {
                            let pixel = source.get_pixel(cx, cy);
                            let ix = x + i64::from(cx);
                            let iy = y + i64::from(cy);
                            if pixel[3] > 127
                                && *pixel.0[..3].iter().min()? < 145
                                && ix >= 0
                                && iy >= 0
                                && ix < i64::from(width)
                                && iy < i64::from(height)
                            {
                                image.put_pixel(ix as u32, iy as u32, SLOT);
                            }
                        }
                    }
                }
            }
        }
        if matches!(card.look, Look::Back(_))
            || card.look == Look::Empty && card.empty_card.is_none()
        {
            label(
                &mut image,
                (x, y),
                (cw, ch),
                &card.label,
                matches!(card.look, Look::Back(_)),
                fw,
            );
        }
        if let Some(mark) = card.mark {
            if art.shared {
                let mark = match mark {
                    Color::Indexed(220) => Mark::Focus,
                    Color::Indexed(117) => Mark::Selection,
                    _ => Mark::Hint,
                };
                art.paint(&mut image, Node::new(bounds, Surface::Mark(mark)))?;
                continue;
            }
            outline(
                &mut image,
                x,
                y,
                cw,
                ch,
                mark_color(mark),
                i64::from((fw / 4).max(1)),
            );
        }
    }
    Some(image)
}

/// Delete only one of this app's Kitty image IDs (never images belonging to the shell
/// or other programs). No multiplexer passthrough is used in this pilot.
fn kitty_delete(id: u32) -> String {
    format!("\x1b_Ga=d,d=I,i={id},q=2\x1b\\")
}

/// The size of a tile in cells. Smaller ones save little more: every tile has
/// a header, and compresses on its own.
const TILE: (u16, u16) = (8, 3);

/// The parts of the board that are sent on their own, relative to its corner.
/// Kitty keeps a picture's proportions, so a tile only fills its cells when their
/// size is `exact`. Sixel and iTerm2 terminals round differently. Where a tile
/// could leave seams, the board goes in one piece.
fn tiles(kind: ProtocolType, exact: bool, area: Rect) -> impl Iterator<Item = Rect> {
    let (w, h) = match kind {
        ProtocolType::Kitty if exact => TILE,
        _ => (area.width.max(1), area.height.max(1)),
    };
    let whole = Rect::new(0, 0, area.width, area.height);
    (0..area.height).step_by(h.into()).flat_map(move |y| {
        (0..area.width)
            .step_by(w.into())
            .map(move |x| Rect::new(x, y, w, h).intersection(whole))
    })
}

/// The board as last encoded, and what each of its tiles sends.
struct Shown {
    picture: Picture,
    image: RgbaImage,
    tiles: Vec<(Rect, Protocol)>,
}

pub(super) struct Graphics {
    kind: ProtocolType,
    compress: bool,
    font: FontSize,
    /// The cell size the terminal itself gave, if `font` is measured otherwise.
    replied: FontSize,
    /// Whether `font` is the size of a cell, not a window with margins divided.
    exact: bool,
    art: Art,
    current: Option<Shown>,
    base: Option<Picture>,
    last_preview: Option<Instant>,
    container: Option<Rect>,
    fallback: Option<&'static str>,
    // Every tile keeps its ID through successive pictures, counted from this
    // one; `drag` has the ID before it. All owned images are freed on exit.
    id: u32,
    drag: KittyDrag,
    /// How many tiles the terminal may hold.
    transmitted: std::cell::Cell<u32>,
    displayed: std::cell::Cell<bool>,
    failed: bool,
}

impl Graphics {
    /// Explicit opt-in; call only after the terminal entered raw mode, before
    /// any crossterm reader starts consuming the capability response.
    pub(super) fn detect(allow_iterm2: bool) -> Result<Self, &'static str> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err("not an interactive terminal");
        }
        if multiplexer(
            &std::env::var("TERM").unwrap_or_default(),
            &std::env::var("TERM_PROGRAM").unwrap_or_default(),
            std::env::var_os("TMUX").is_some_and(|v| !v.is_empty()),
            std::env::var_os("STY").is_some_and(|v| !v.is_empty()),
        ) {
            return Err("it does not work inside tmux or screen");
        }
        let asked = std::time::Instant::now();
        let picker = Picker::from_query_stdio_with_options(QueryStdioOptions {
            timeout_ms: ANSWER_TIME.as_millis() as _,
            kitty_compression: true,
            ..Default::default()
        })
        .map_err(|_| NO_ANSWER)?;
        // A timeout is no error here, just a terminal that can do nothing.
        // The wait may end slightly early.
        if picker.capabilities().is_empty() && asked.elapsed() >= ANSWER_TIME * 9 / 10 {
            return Err(NO_ANSWER);
        }
        if !accepted_protocol(picker.protocol_type(), picker.capabilities(), allow_iterm2) {
            return Err("this terminal does not show Kitty or Sixel pictures");
        }
        if let Some(reason) = colour_fallback(
            picker.protocol_type(),
            std::env::var("NO_COLOR").ok().as_deref(),
        ) {
            return Err(reason);
        }
        let font = picker.font_size();
        // Leaves room for an ID for each tile.
        let id = (solgame_app::platform::random() as u32 >> 1).max(2);
        Ok(Self {
            kind: picker.protocol_type(),
            compress: picker
                .capabilities()
                .contains(&Capability::KittyCompression),
            font,
            replied: font,
            exact: true,
            art: Art {
                shared: card_scene::enabled(),
                ..Art::default()
            },
            current: None,
            base: None,
            last_preview: None,
            container: None,
            fallback: None,
            id,
            drag: KittyDrag::new(id - 1),
            transmitted: std::cell::Cell::new(0),
            displayed: std::cell::Cell::new(false),
            failed: false,
        })
    }

    /// Return true when the previous image must be erased (modal, switch,
    /// resize or error). An unchanged picture reuses its encoded protocol.
    pub(super) fn prepare(
        &mut self,
        table: &GenericTable,
        hint: Option<Action>,
        area: Rect,
        allowed: bool,
        drag: Option<DragPreview>,
    ) -> bool {
        let detected = ratatui::crossterm::terminal::window_size()
            .ok()
            .and_then(|size| {
                let width = size.width.checked_div(size.columns)?;
                let height = size.height.checked_div(size.rows)?;
                let exact = size.width % size.columns == 0 && size.height % size.rows == 0;
                (width > 0 && height > 0).then_some((FontSize::new(width, height), exact))
            });
        let (detected, divides) = detected.unwrap_or((self.font, self.exact));
        let exact = divides
            || (detected.width == self.replied.width && detected.height == self.replied.height);
        let layout_changed = std::mem::replace(&mut self.exact, exact) != exact;
        if layout_changed && self.current.take().is_some() {
            self.prepare_with_font(table, hint, area, allowed, detected, drag);
            return true;
        }
        self.prepare_with_font(table, hint, area, allowed, detected, drag)
    }

    fn prepare_with_font(
        &mut self,
        table: &GenericTable,
        hint: Option<Action>,
        area: Rect,
        allowed: bool,
        detected: FontSize,
        drag: Option<DragPreview>,
    ) -> bool {
        self.prepare_at(table, hint, area, allowed, (detected, Instant::now()), drag)
    }

    fn prepare_at(
        &mut self,
        table: &GenericTable,
        hint: Option<Action>,
        area: Rect,
        allowed: bool,
        frame: (FontSize, Instant),
        drag: Option<DragPreview>,
    ) -> bool {
        let (detected, now) = frame;
        let font_changed = detected.width != self.font.width || detected.height != self.font.height;
        self.font = detected;
        let board = if self.failed {
            self.fallback = Some("image encoding failed; restart in text");
            None
        } else if !allowed {
            self.fallback = Some("dialog");
            None
        } else if let Some(viewport) = viewport(self.kind, self.font, area) {
            self.fallback = None;
            Some(Board::graphical(table, viewport))
        } else {
            self.fallback = Some("pane or font too small/large; resize");
            None
        };
        let base = board.as_ref().map(|board| board.picture(table, hint, None));
        let clear = self.current.as_ref().is_some_and(|shown| {
            font_changed
                || self.container != Some(area)
                || base
                    .as_ref()
                    .is_none_or(|next| shown.picture.area != next.area)
        });
        self.container = Some(area);
        let (Some(board), Some(base)) = (board, base) else {
            self.drag.reset();
            self.last_preview = None;
            self.base = None;
            self.displayed.set(false);
            self.current = None;
            return clear;
        };
        let base_unchanged = !clear && self.base.as_ref() == Some(&base);
        // Sixel/iTerm2 have no reusable movable placement. Limit costly
        // full-picture previews, but never postpone an actual move or resize.
        // The underlying board (not preview position) validates the drop.
        const LEGACY_PREVIEW_INTERVAL: Duration = Duration::from_millis(100);
        if self.kind != ProtocolType::Kitty
            && base_unchanged
            && drag.is_some()
            && self
                .last_preview
                .is_some_and(|last| now.saturating_duration_since(last) < LEGACY_PREVIEW_INTERVAL)
        {
            return false;
        }
        let next = if self.kind == ProtocolType::Kitty {
            if !base_unchanged {
                self.drag.reset();
            }
            let target = drag.and_then(|drag| board.hit(drag.pointer.0, drag.pointer.1));
            self.drag
                .prepare(&base, self.font, &mut self.art, drag, target, self.compress);
            base.clone()
        } else {
            board.picture(table, hint, drag)
        };
        self.base = Some(base);
        let unchanged = !clear
            && self
                .current
                .as_ref()
                .is_some_and(|shown| shown.picture == next);
        if drag.is_none() {
            self.last_preview = None;
        }
        if unchanged {
            return false;
        }
        self.last_preview = drag.map(|_| now);
        self.displayed.set(false);
        let previous = self.current.take();
        let had_picture = previous.is_some();
        self.current = self.encode(next, previous.filter(|_| !clear));
        if self.current.is_none() {
            self.failed = true;
            self.drag.reset();
            self.base = None;
            self.fallback = Some("image encoding failed; restart in text");
            return had_picture;
        }
        clear
    }

    /// Compose the board and encode the tiles that differ from `previous`.
    fn encode(&mut self, picture: Picture, previous: Option<Shown>) -> Option<Shown> {
        let image = compose(&picture, self.font, &mut self.art)?;
        let (fw, fh) = (u32::from(self.font.width), u32::from(self.font.height));
        let (old, mut kept) =
            previous.map_or((None, Vec::new()), |shown| (Some(shown.image), shown.tiles));
        let mut kept = kept.drain(..);
        let mut encoded = Vec::new();
        for (id, tile) in (self.id..).zip(tiles(self.kind, self.exact, picture.area)) {
            let part = |image: &RgbaImage| {
                let (x, y) = (u32::from(tile.x) * fw, u32::from(tile.y) * fh);
                let (w, h) = (u32::from(tile.width) * fw, u32::from(tile.height) * fh);
                imageops::crop_imm(image, x, y, w, h).to_image()
            };
            let pixels = part(&image);
            let kept = kept.next();
            if let Some(same) = kept.filter(|_| old.as_ref().is_some_and(|o| part(o) == pixels)) {
                encoded.push(same);
                continue;
            }
            let size = Size::new(tile.width, tile.height);
            let pixels = DynamicImage::ImageRgba8(pixels);
            let protocol = match self.kind {
                ProtocolType::Kitty => {
                    Kitty::new(pixels, size, id, false, self.compress, false).map(Protocol::Kitty)
                }
                ProtocolType::Sixel => Sixel::new(pixels, size, false).map(Protocol::Sixel),
                ProtocolType::Iterm2 => Iterm2::new(pixels, size, false).map(Protocol::ITerm2),
                ProtocolType::Halfblocks => return None,
            };
            encoded.push((tile, protocol.ok().filter(|p| p.size() == size)?));
        }
        Some(Shown {
            picture,
            image,
            tiles: encoded,
        })
    }

    #[cfg(test)]
    pub(super) fn for_test() -> Self {
        Self {
            font: FontSize::new(6, 12),
            replied: FontSize::new(6, 12),
            exact: true,
            kind: ProtocolType::Kitty,
            compress: false,
            art: Art::default(),
            current: None,
            base: None,
            last_preview: None,
            container: None,
            fallback: None,
            id: 42,
            drag: KittyDrag::new(41),
            transmitted: std::cell::Cell::new(0),
            displayed: std::cell::Cell::new(false),
            failed: false,
        }
    }

    #[cfg(test)]
    pub(super) fn show_for_test(
        &mut self,
        table: &GenericTable,
        hint: Option<Action>,
        area: Rect,
        allowed: bool,
        drag: Option<DragPreview>,
    ) {
        self.prepare_with_font(table, hint, area, allowed, self.font, drag);
        self.displayed.set(self.current.is_some());
    }

    /// Keep a stale/finished physical placement out of the next board frame.
    pub(super) fn before_draw(&mut self) -> io::Result<()> {
        self.drag.before_draw(&mut io::stdout().lock())
    }

    /// Move only the compact held card image, after Ratatui draws the board.
    pub(super) fn after_draw(&mut self) -> io::Result<()> {
        self.drag.after_draw(&mut io::stdout().lock())
    }

    pub(super) fn has_picture(&self) -> bool {
        self.current.is_some()
    }

    /// Reject a mouse event if its board is not exactly the one last drawn.
    pub(super) fn matches_displayed(
        &self,
        table: &GenericTable,
        hint: Option<Action>,
        area: Rect,
    ) -> bool {
        self.displayed.get()
            && self.container == Some(area)
            && self.base.as_ref().is_some_and(|picture| {
                *picture == Board::graphical(table, picture.area).picture(table, hint, None)
            })
    }

    pub(super) fn board_area(&self, area: Rect) -> Option<Rect> {
        (self.container == Some(area)).then_some(self.current.as_ref()?.picture.area)
    }

    pub(super) fn ready(&self, area: Rect) -> bool {
        self.board_area(area).is_some()
    }

    pub(super) fn fallback(&self) -> Option<&'static str> {
        self.fallback
    }

    pub(super) fn render(&self, frame: &mut Frame, area: Rect) {
        if let Some(shown) = &self.current {
            if self.container == Some(area) {
                frame.buffer_mut().set_style(
                    area,
                    ratatui::style::Style::new().bg(board_background(self.art.shared)),
                );
                let corner = shown.picture.area;
                for (tile, protocol) in &shown.tiles {
                    let at = Rect::new(
                        corner.x + tile.x,
                        corner.y + tile.y,
                        tile.width,
                        tile.height,
                    );
                    frame.render_widget(Image::new(protocol), at);
                }
                self.transmitted.set(shown.tiles.len() as u32);
                self.displayed.set(true);
            }
        }
    }

    pub(super) fn erase(&mut self) -> io::Result<()> {
        // Used before a terminal clear as well as on shutdown. The prepared
        // sprite may still be wanted after resize; mark both images unsent.
        self.drag.erase(&mut io::stdout().lock())?;
        let sent = self.transmitted.take();
        if self.kind == ProtocolType::Kitty {
            let mut out = io::stdout().lock();
            for id in self.id..self.id + sent {
                write!(out, "{}", kitty_delete(id))?;
            }
            out.flush()?;
        }
        self.displayed.set(false);
        Ok(())
    }
}

impl Drop for Graphics {
    fn drop(&mut self) {
        let _ = self.erase();
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::Visual;
    use super::*;
    use solgame_core::{Card, Rank, Suit};

    fn card(rank: Rank, suit: Suit) -> Card {
        Card { rank, suit }
    }

    #[test]
    fn multiplexers_fall_back_without_invoking_the_external_picker() {
        assert!(multiplexer("tmux-256color", "", false, false));
        assert!(multiplexer("xterm-256color", "tmux", false, false));
        assert!(multiplexer("xterm-kitty", "", true, false));
        assert!(multiplexer("screen-256color", "", false, false));
        assert!(multiplexer("xterm-256color", "", false, true));
        assert!(!multiplexer("xterm-kitty", "", false, false));
    }

    #[test]
    fn actual_protocol_replies_or_explicit_iterm2_selection_are_required() {
        use Capability::*;
        assert!(!accepted_protocol(ProtocolType::Kitty, &[], false));
        assert!(accepted_protocol(ProtocolType::Kitty, &[Kitty], false));
        assert!(!accepted_protocol(ProtocolType::Sixel, &[Kitty], false));
        assert!(accepted_protocol(ProtocolType::Sixel, &[Sixel], false));
        assert!(!accepted_protocol(
            ProtocolType::Iterm2,
            &[CellSize(Some((8, 16)))],
            false
        ));
        assert!(!accepted_protocol(ProtocolType::Iterm2, &[], true));
        assert!(accepted_protocol(
            ProtocolType::Iterm2,
            &[CellSize(Some((8, 16)))],
            true
        ));
        assert!(!accepted_protocol(
            ProtocolType::Halfblocks,
            &[CellSize(Some((8, 16)))],
            true
        ));
    }

    #[test]
    fn no_colour_cannot_silently_hide_kitty_placements() {
        assert_eq!(
            colour_fallback(ProtocolType::Kitty, Some("1")),
            Some("Kitty requires colour; unset NO_COLOR")
        );
        assert_eq!(colour_fallback(ProtocolType::Kitty, None), None);
        assert_eq!(colour_fallback(ProtocolType::Kitty, Some("")), None);
        assert_eq!(colour_fallback(ProtocolType::Sixel, Some("1")), None);
    }

    #[test]
    fn only_a_real_protocol_with_reasonable_dimensions_is_accepted() {
        let font = FontSize::new(8, 16);
        let area = Rect::new(0, 1, 80, 24);
        for protocol in [
            ProtocolType::Kitty,
            ProtocolType::Sixel,
            ProtocolType::Iterm2,
        ] {
            assert_eq!(viewport(protocol, font, area), Some(area));
        }
        assert!(viewport(ProtocolType::Halfblocks, font, area).is_none());
        assert!(viewport(ProtocolType::Kitty, FontSize::new(0, 16), area).is_none());
        assert!(viewport(ProtocolType::Kitty, font, Rect::new(0, 1, 20, 20)).is_none());
        assert!(viewport(
            ProtocolType::Kitty,
            FontSize::new(64, 128),
            Rect::new(0, 1, 200, 200)
        )
        .is_none());
    }

    #[test]
    fn shared_scene_background_matches_margin_without_changing_normal_mode() {
        assert_eq!(board_background(false), super::super::board::FELT);
        let [r, g, b, _] = PILOT.background;
        assert_eq!(board_background(true), Color::Rgb(r, g, b));
    }

    #[test]
    fn experimental_scene_uses_same_layers_in_order_including_transparent_drag() {
        let face = card(Rank::King, Suit::Hearts);
        let spot = solgame_app::generic_table::Spot {
            zone: solgame_core::engine::ZoneId(0),
            index: 0,
        };
        let picture = Picture {
            area: Rect::new(0, 0, 12, 9),
            width: 6,
            height: 4,
            cards: vec![
                Visual {
                    spot,
                    x: 1,
                    y: 1,
                    look: Look::Back(1),
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
                Visual {
                    spot,
                    x: 1,
                    y: 2,
                    look: Look::Face(face),
                    empty_card: None,
                    label: String::new(),
                    mark: Some(Color::Indexed(117)),
                },
                Visual {
                    spot,
                    x: 7,
                    y: 2,
                    look: Look::Empty,
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
            ],
        };
        let font = FontSize::new(8, 16);
        let (w, h) = (48, 64);
        let mut art = Art {
            shared: true,
            ..Art::default()
        };
        let background = Rgba([0, 0, 0, 0]);
        let actual = compose_on(&picture, font, &mut art, background).unwrap();
        let mut expected = RgbaImage::from_pixel(96, 144, background);
        // Independent expected sequence, including clipping at the right edge.
        for (surface, x, y) in [
            (Surface::Back, 8, 16),
            (Surface::Face(face), 8, 32),
            (Surface::Mark(Mark::Selection), 8, 32),
            (Surface::Slot, 56, 32),
        ] {
            let sprite =
                RgbaImage::from_raw(w, h, card_scene::raster(surface, PILOT, w, h).unwrap())
                    .unwrap();
            imageops::overlay(&mut expected, &sprite, x, y);
        }
        assert_eq!(actual, expected);
        assert_eq!(actual.get_pixel(0, 0)[3], 0);
        assert_eq!(art.sprites.len(), 4);
        assert_eq!(
            compose_on(&picture, font, &mut art, background).unwrap(),
            actual
        );
        let normal = compose_on(&picture, font, &mut Art::default(), background).unwrap();
        assert_ne!(normal, actual);
    }

    /// Optional repeatable CPU composition probe (not a time-sensitive test gate).
    #[test]
    #[ignore = "manual rendering performance probe"]
    fn shared_scene_composition_timing() {
        let table = GenericTable::new("freecell", 42).unwrap();
        let area = Rect::new(0, 1, 100, 34);
        let font = FontSize::new(8, 16);
        let board = Board::graphical(&table, area);
        let picture = board.picture(&table, None, None);
        for shared in [false, true] {
            let mut art = Art {
                shared,
                ..Art::default()
            };
            let start = Instant::now();
            let image = compose(&picture, font, &mut art).unwrap();
            let cold = start.elapsed();
            let start = Instant::now();
            for _ in 0..12 {
                std::hint::black_box(compose(&picture, font, &mut art).unwrap());
            }
            let warm = start.elapsed() / 12;
            eprintln!(
                "shared={shared}: {:?} px, cold {:.2?}, warm mean {:.2?} (12 frames)",
                image.dimensions(),
                cold,
                warm
            );
        }
    }

    #[test]
    fn composite_uses_original_artwork_in_draw_order_and_clips_all_edges() {
        let art = &mut Art::default();
        let picture = Picture {
            area: Rect::new(1, 2, 8, 8),
            width: 5,
            height: 4,
            cards: vec![
                Visual {
                    spot: solgame_app::generic_table::Spot {
                        zone: solgame_core::engine::ZoneId(0),
                        index: 0,
                    },
                    x: -2,
                    y: -1,
                    look: Look::Face(card(Rank::Ace, Suit::Hearts)),
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
                Visual {
                    spot: solgame_app::generic_table::Spot {
                        zone: solgame_core::engine::ZoneId(0),
                        index: 0,
                    },
                    x: -1,
                    y: 1,
                    look: Look::Face(card(Rank::King, Suit::Spades)),
                    empty_card: None,
                    label: String::new(),
                    mark: Some(Color::Indexed(220)),
                },
                Visual {
                    spot: solgame_app::generic_table::Spot {
                        zone: solgame_core::engine::ZoneId(0),
                        index: 0,
                    },
                    x: 6,
                    y: 6,
                    look: Look::Back(1),
                    empty_card: None,
                    label: String::new(),
                    mark: None,
                },
            ],
        };
        let image = compose(&picture, FontSize::new(8, 16), art).unwrap();
        assert_eq!(image.dimensions(), (64, 128));
        assert_eq!(*image.get_pixel(10, 112), FELT);
        assert_eq!(*image.get_pixel(10, 16), mark_color(Color::Indexed(220)));
        assert_eq!(art.cards.len(), 3);
        let king = art
            .cards
            .get(&card_art::english_index(card(Rank::King, Suit::Spades)).unwrap())
            .unwrap();
        // A central opaque pixel in the foreground card exactly replaces the
        // earlier overlapping face, not a second terminal-layer image.
        assert_eq!(*image.get_pixel(12, 48), *king.get_pixel(20, 32));
        assert!(
            image.get_pixel(60, 120) != &FELT,
            "back is visible and clipped"
        );
        assert_eq!(compose(&picture, FontSize::new(8, 16), art).unwrap(), image);
    }

    #[test]
    fn large_terminals_use_a_bounded_viewport_instead_of_text_fallback() {
        let font = FontSize::new(12, 24);
        for area in [
            Rect::new(0, 1, 320, 100),
            Rect::new(3, 5, 800, 200),
            Rect::new(1, 2, 100, 100),
        ] {
            let paint =
                viewport(ProtocolType::Kitty, font, area).expect("large panes remain graphical");
            assert!(paint.width <= 200 && paint.height <= 200);
            assert!(area.contains((paint.x, paint.y).into()));
            assert!(area.contains((paint.right() - 1, paint.bottom() - 1).into()));
            assert!(u32::from(paint.width) * u32::from(paint.height) * 288 <= MAX_PIXELS);
            let table = GenericTable::new("freecell", 42).unwrap();
            let board = Board::graphical(&table, paint);
            assert!(paint.positions().any(|at| board
                .hit(at.x, at.y)
                .is_some_and(|spot| spot.zone == table.focus.zone)));
        }
        let large = Rect::new(0, 1, 230, 64);
        let xterm = viewport(ProtocolType::Sixel, FontSize::new(10, 20), large).unwrap();
        assert_eq!((xterm.width, xterm.height), (100, 50));
        assert_eq!((xterm.x, xterm.y), (65, 8));
        assert!(
            viewport(ProtocolType::Kitty, FontSize::new(10, 20), large)
                .unwrap()
                .width
                > xterm.width
        );
        assert!(viewport(ProtocolType::Kitty, font, Rect::new(0, 0, 10, 10)).is_none());
    }

    #[test]
    fn every_registered_game_uses_visible_only_card_projection_and_focus() {
        use solgame_app::spec_game::SpecGame;
        let area = Rect::new(0, 1, 100, 32);
        for &variant in SpecGame::all() {
            let table = GenericTable::new(variant.id(), 1).unwrap();
            let board = Board::graphical(&table, area);
            let picture = board.picture(&table, None, None);
            assert!(
                picture.height >= 3 && !picture.cards.is_empty(),
                "{} no image",
                variant.id()
            );
            for card in &picture.cards {
                let state = table.game.zone(card.spot.zone).get(card.spot.index);
                match card.look {
                    Look::Face(face) => assert!(
                        state.is_some_and(|state| state.face_up && state.card == face),
                        "{} hidden rank leaked",
                        variant.id()
                    ),
                    Look::Back(_) => assert!(
                        state.is_some_and(|state| !state.face_up),
                        "{} invalid back",
                        variant.id()
                    ),
                    Look::Empty => assert!(state.is_none()),
                }
            }
            assert!(
                area.positions().any(|at| board
                    .hit(at.x, at.y)
                    .is_some_and(|spot| spot.zone == table.focus.zone)),
                "{} hidden focus",
                variant.id()
            );
        }
    }

    #[test]
    fn actual_images_cover_fans_jokers_and_dense_boards_at_different_viewports() {
        use solgame_app::spec_game::SpecGame;
        use solgame_core::engine::ZoneRole;
        let dense = SpecGame::all()
            .iter()
            .max_by_key(|variant| variant.spec().zones.len())
            .unwrap()
            .id();
        let tiny_font = FontSize::new(4, 6);
        for id in [
            "klondike-draw3",
            "joker-freecell",
            "pyramid-single-pass",
            "golf-non-wrapping",
            dense,
        ] {
            let mut table = GenericTable::new(id, 5).unwrap();
            let waste = table.game.spec().first_of(ZoneRole::Waste);
            if id == "klondike-draw3" {
                table.draw();
            }
            for (font, area) in [
                (tiny_font, Rect::new(0, 1, 80, 24)),
                (FontSize::new(9, 18), Rect::new(3, 5, 270, 75)),
            ] {
                let actual = viewport(ProtocolType::Kitty, font, area).unwrap();
                let board = Board::graphical(&table, actual);
                let picture = board.picture(&table, None, None);
                for shared in [false, true] {
                    let mut art = Art {
                        shared,
                        ..Art::default()
                    };
                    let image = compose(&picture, font, &mut art).unwrap();
                    let background = if shared { Rgba(PILOT.background) } else { FELT };
                    assert!(
                        image.pixels().any(|pixel| *pixel != background),
                        "{id} not rendered, shared={shared}"
                    );
                    assert!(image.width() * image.height() <= MAX_PIXELS);
                    if id == "joker-freecell" {
                        assert!(
                            if shared {
                                art.sprites.keys().any(
                                    |key| matches!(key, Surface::Face(face) if face.is_joker()),
                                )
                            } else {
                                art.cards.keys().any(|&key| key >= 58)
                            },
                            "Joker art was rasterized, shared={shared}"
                        );
                    }
                }
                assert!(
                    actual.positions().any(|at| board
                        .hit(at.x, at.y)
                        .is_some_and(|spot| spot.zone == table.focus.zone)),
                    "{id} focus"
                );
                if id == "joker-freecell" {
                    assert_eq!(
                        picture
                            .cards
                            .iter()
                            .filter(|v| matches!(v.look, Look::Face(face) if face.is_joker()))
                            .count(),
                        2
                    );
                }
                if id == "klondike-draw3" {
                    assert!(picture
                        .cards
                        .iter()
                        .any(|v| matches!(v.look, Look::Back(n) if n > 1)));
                    let hits: Vec<_> = actual
                        .positions()
                        .filter_map(|at| board.hit(at.x, at.y))
                        .filter(|spot| Some(spot.zone) == waste)
                        .collect();
                    assert!(!hits.is_empty());
                    assert!(hits.iter().all(|spot| spot.index == 2));
                }
            }
        }
    }

    #[test]
    fn joker_marker_and_stock_badge_fit_at_smallest_card_size() {
        let mut image = RgbaImage::from_pixel(40, 30, FELT);
        // 5 cells at minimum font width (4px), 3 rows at 6px.
        label(&mut image, (0, 0), (20, 18), "Joker", false, 4);
        for x in [2, 8, 14] {
            assert!(
                (x..x + 5).any(|x| (2..9).any(|y| *image.get_pixel(x, y) == SLOT)),
                "missing Joker glyph"
            );
        }
        label(&mut image, (20, 0), (20, 18), "104", true, 4);
        assert!(image
            .pixels()
            .any(|pixel| *pixel == Rgba([255, 255, 255, 255])));
        assert!((18..30).all(|y| (0..40).all(|x| *image.get_pixel(x, y) == FELT)));
    }

    #[test]
    fn freecell_picture_and_clicks_use_the_same_geometry_at_each_scale() {
        let mut table = GenericTable::new("freecell", 42).unwrap();
        for area in [
            Rect::new(0, 1, 80, 23),
            Rect::new(0, 1, 120, 35),
            Rect::new(3, 5, 48, 12),
        ] {
            let first = table.focus;
            loop {
                let board = Board::graphical(&table, area);
                let picture = board.picture(&table, None, None);
                let hit = area.positions().any(|at| {
                    board
                        .hit(at.x, at.y)
                        .is_some_and(|spot| spot.zone == table.focus.zone)
                });
                assert!(hit, "focus is off-screen");
                assert_eq!(
                    picture
                        .cards
                        .iter()
                        .filter(|v| matches!(v.look, Look::Face(_)))
                        .count(),
                    52
                );
                assert!(picture.cards.iter().any(|v| v.mark.is_some()));
                table.change_pile(1);
                if table.focus.zone == first.zone {
                    break;
                }
            }
        }
        let board = Board::graphical(&table, Rect::new(0, 1, 120, 35));
        let picture = board.picture(&table, None, None);
        let foundation_markers = picture
            .cards
            .iter()
            .filter(|v| v.empty_card.is_some())
            .count();
        assert_eq!(foundation_markers, 4);
    }

    #[test]
    fn a_cell_size_that_may_be_wrong_gets_one_piece() {
        let area = Rect::new(0, 0, 50, 14);
        let count = |kind, exact| tiles(kind, exact, area).count();
        assert_eq!(count(ProtocolType::Kitty, true), 7 * 5);
        assert_eq!(count(ProtocolType::Kitty, false), 1);
        assert_eq!(count(ProtocolType::Sixel, true), 1);
    }

    #[test]
    fn moving_the_focus_sends_only_tiles_of_the_two_piles() {
        let mut table = GenericTable::new("freecell", 42).unwrap();
        let area = Rect::new(0, 0, 110, 40);
        let mut graphics = Graphics::for_test();
        let mut sent = |table: &GenericTable| {
            graphics.show_for_test(table, None, area, true, None);
            let shown = graphics.current.as_ref().unwrap();
            let fresh = compose(&shown.picture, graphics.font, &mut Art::default());
            assert_eq!(Some(&shown.image), fresh.as_ref());
            // The first cell of a tile carries its pixels, when it has new ones.
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            let mut sent = Vec::new();
            for (tile, protocol) in &shown.tiles {
                ratatui::widgets::Widget::render(Image::new(protocol), *tile, &mut buffer);
                if buffer[(tile.x, tile.y)].symbol().contains("a=T") {
                    sent.push(*tile);
                }
            }
            (sent, shown.tiles.len())
        };
        let (first, all) = sent(&table);
        assert_eq!(first.len(), all);
        assert!(sent(&table).0.is_empty());
        let old = table.focus.zone;
        table.change_pile(1);
        let board = Board::graphical(&table, area);
        let (changed, _) = sent(&table);
        assert!(!changed.is_empty());
        for tile in changed {
            assert!(
                tile.positions().any(|at| board
                    .hit(at.x, at.y)
                    .is_some_and(|spot| spot.zone == old || spot.zone == table.focus.zone)),
                "{tile:?} was sent without a change"
            );
        }
    }

    #[test]
    fn one_owned_kitty_image_is_deleted_not_the_whole_terminal() {
        assert_eq!(kitty_delete(42), "\x1b_Ga=d,d=I,i=42,q=2\x1b\\");
    }

    #[test]
    fn each_actual_encoder_produces_a_protocol_for_the_exact_cell_area() {
        let table = GenericTable::new("freecell", 42).unwrap();
        let area = Rect::new(0, 1, 80, 24);
        for kind in [
            ProtocolType::Kitty,
            ProtocolType::Sixel,
            ProtocolType::Iterm2,
        ] {
            let font = FontSize::new(6, 12);
            let mut graphics = Graphics {
                font,
                replied: font,
                exact: true,
                kind,
                compress: false,
                art: Art::default(),
                current: None,
                base: None,
                last_preview: None,
                container: None,
                fallback: None,
                id: 42,
                drag: KittyDrag::new(41),
                transmitted: std::cell::Cell::new(0),
                displayed: std::cell::Cell::new(false),
                failed: false,
            };
            assert!(!graphics.prepare_with_font(&table, None, area, true, font, None));
            let shown = graphics.current.as_ref().unwrap();
            let covered: u32 = shown.tiles.iter().map(|(tile, _)| tile.area()).sum();
            assert_eq!(covered, area.area());
            let protocol = &shown.tiles[0].1;
            match (kind, protocol) {
                (ProtocolType::Kitty, Protocol::Kitty(_)) => (),
                (ProtocolType::Sixel, Protocol::Sixel(sixel)) => {
                    assert!(sixel.data.contains("\x1bP"))
                }
                (ProtocolType::Iterm2, Protocol::ITerm2(iterm)) => {
                    assert!(iterm.data.contains("1337;File=inline=1"))
                }
                _ => panic!("incorrect protocol"),
            }
            assert!(graphics.prepare_with_font(
                &table,
                None,
                area,
                true,
                FontSize::new(8, 16),
                None
            ));
            assert!(graphics.ready(area));
        }
    }

    #[test]
    fn kitty_retains_full_board_and_legacy_preview_is_bounded_without_rejecting_drop() {
        use solgame_app::generic_table::Spot;
        use solgame_core::engine::ZoneRole;
        let table = GenericTable::new("freecell", 42).unwrap();
        let area = Rect::new(0, 1, 100, 34);
        let font = FontSize::new(6, 12);
        let zone = table.game.spec().first_of(ZoneRole::Tableau).unwrap();
        let origin = Spot {
            zone,
            index: table.game.zone(zone).len() - 1,
        };
        let board = Board::graphical(&table, area);
        let at = area
            .positions()
            .find(|at| board.hit(at.x, at.y) == Some(origin))
            .unwrap();
        let mut drag = DragPreview {
            zone,
            first: origin.index,
            last: origin.index,
            origin: (at.x, at.y),
            pointer: (at.x, at.y.saturating_sub(3)),
        };
        let now = Instant::now();
        for kind in [
            ProtocolType::Kitty,
            ProtocolType::Sixel,
            ProtocolType::Iterm2,
        ] {
            let mut graphics = Graphics::for_test();
            graphics.kind = kind;
            graphics.prepare_at(&table, None, area, true, (font, now), None);
            let original = graphics.current.as_ref().unwrap().picture.clone();
            graphics.displayed.set(true);
            graphics.prepare_at(&table, None, area, true, (font, now), Some(drag));
            let first = graphics.current.as_ref().unwrap().picture.clone();
            graphics.displayed.set(true);
            drag.pointer.0 += 1;
            graphics.prepare_at(
                &table,
                None,
                area,
                true,
                (font, now + Duration::from_millis(10)),
                Some(drag),
            );
            assert_eq!(
                graphics.current.as_ref().unwrap().picture,
                first,
                "no expensive reencode in the interval"
            );
            assert!(graphics.matches_displayed(&table, None, area));
            graphics.prepare_at(
                &table,
                None,
                area,
                true,
                (font, now + Duration::from_millis(110)),
                Some(drag),
            );
            if kind == ProtocolType::Kitty {
                assert_eq!(graphics.current.as_ref().unwrap().picture, original);
            } else {
                assert_ne!(graphics.current.as_ref().unwrap().picture, first);
            }
            graphics.prepare_at(
                &table,
                None,
                area,
                true,
                (font, now + Duration::from_millis(111)),
                None,
            );
            assert_eq!(
                graphics.current.as_ref().unwrap().picture,
                original,
                "release is never throttled"
            );
        }
    }

    #[test]
    fn stale_focus_and_resize_do_not_hit_an_undrawn_board() {
        let font = FontSize::new(8, 16);
        let mut graphics = Graphics {
            font,
            replied: font,
            exact: true,
            kind: ProtocolType::Kitty,
            compress: false,
            art: Art::default(),
            current: None,
            base: None,
            last_preview: None,
            container: None,
            fallback: None,
            id: 42,
            drag: KittyDrag::new(41),
            transmitted: std::cell::Cell::new(0),
            displayed: std::cell::Cell::new(false),
            failed: false,
        };
        let mut table = GenericTable::new("freecell", 42).unwrap();
        let area = Rect::new(0, 1, 80, 24);
        graphics.prepare_with_font(&table, None, area, true, font, None);
        assert!(!graphics.matches_displayed(&table, None, area));
        // Simulate the frame having reached the terminal, without sending
        // display or cleanup escape sequences to the test process.
        graphics.displayed.set(true);
        assert!(graphics.matches_displayed(&table, None, area));
        table.change_pile(1);
        assert!(!graphics.matches_displayed(&table, None, area));
        graphics.prepare_with_font(&table, None, area, true, font, None);
        assert!(!graphics.matches_displayed(&table, None, area));
        graphics.displayed.set(true);
        assert!(graphics.matches_displayed(&table, None, area));
        assert!(!graphics.matches_displayed(&table, None, Rect::new(0, 1, 100, 30)));
    }

    #[test]
    fn cached_protocol_is_reused_and_cleared_on_modal_switch_or_resize() {
        let font = FontSize::new(8, 16);
        let mut graphics = Graphics {
            font,
            replied: font,
            exact: true,
            kind: ProtocolType::Kitty,
            compress: false,
            art: Art::default(),
            current: None,
            base: None,
            last_preview: None,
            container: None,
            fallback: None,
            id: 42,
            drag: KittyDrag::new(41),
            transmitted: std::cell::Cell::new(0),
            displayed: std::cell::Cell::new(false),
            failed: false,
        };
        let table = GenericTable::new("freecell", 42).unwrap();
        let area = Rect::new(0, 1, 80, 24);
        assert!(!graphics.prepare_with_font(&table, None, area, true, font, None));
        assert!(graphics.ready(area));
        assert!(!graphics.prepare_with_font(&table, None, area, true, font, None));
        let resized = Rect::new(0, 1, 100, 30);
        assert!(graphics.prepare_with_font(&table, None, resized, true, font, None));
        assert!(!graphics.ready(area));
        assert!(graphics.ready(resized));
        assert!(graphics.prepare_with_font(&table, None, resized, false, font, None));
        assert!(!graphics.has_picture());
        let other = GenericTable::new("klondike-draw1", 42).unwrap();
        assert!(!graphics.prepare_with_font(&other, None, resized, true, font, None));
        assert!(graphics.has_picture());
        assert!(graphics.prepare_with_font(
            &other,
            None,
            Rect::new(0, 1, 20, 10),
            true,
            font,
            None
        ));
        assert!(!graphics.has_picture());
    }
}
