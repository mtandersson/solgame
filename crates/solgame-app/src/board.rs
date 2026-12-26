//! Shared board geometry. Rule commands and card selection stay in controllers.
use macroquad::prelude::{Rect, Vec2};
use solgame_core::Suit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    WastePile(usize),
    Discard,
    Reserve,
    Cell(usize),
    Foundation(Suit),
    FoundationPile(usize),
    Column(usize),
}

/// Width of the nominal board that the layout constants are written for.
const BOARD_WIDTH: f32 = 1000.;
/// In a wide window the piles spread until they are this many card widths apart,
/// so a quarter of a card is left between them. The rest becomes margins.
pub(crate) const MAX_PITCH: f32 = 1.25;
/// Stacks never spread beyond this multiple of the chosen card spacing.
const MAX_STEP_GROWTH: f32 = 1.7;

thread_local! {
    static EXTRA_HEIGHT: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
    static SPAN: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0., BOARD_WIDTH)) };
}

thread_local! {
    static CARDS_FILL_TABLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the table being shown sizes its cards by the room it has
/// (Clock, Pyramid and the other grid games). Zoom has to magnify such a table as a whole: with less room in board
/// units, its cards would only shrink again.
pub fn set_cards_fill_table(fill: bool) {
    CARDS_FILL_TABLE.set(fill);
}

pub fn cards_fill_table() -> bool {
    CARDS_FILL_TABLE.get()
}

/// Widest card, in board units, whose ordinary corner index is too small to read
/// at the default window size.
pub const NARROW_CARD: f32 = 64.;

/// The same limit in screen pixels: a corner index is about 12 pixels high here.
const NARROW_CARD_PIXELS: f32 = 75.;

thread_local! {
    static NARROW_LIMIT: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
}

/// Tell the faces how many screen pixels a board unit takes, if the table being
/// shown may have cards too narrow for ordinary faces (the three- and four-deck
/// games). In a large window even their cards are large enough.
pub fn set_narrow_cards(pixels_per_unit: Option<f32>) {
    NARROW_LIMIT.set(pixels_per_unit.map_or(0., |scale| {
        NARROW_CARD.min(NARROW_CARD_PIXELS / scale.max(0.01))
    }));
}

/// The distance between open cards at which each shows its corner, if a stack of
/// covered cards fits in `room` that way. Compact spacing keeps the labels, and
/// Roomy spends what is left.
pub(crate) fn corner_step(visible: usize, hidden: usize, room: f32, card: Vec2) -> Option<f32> {
    /// Backs close up to this before the faces give way to labels.
    const LEAST_BACK: f32 = 8.;
    let spacing = crate::card_spacing::factor();
    let step = index_strip(card).filter(|_| spacing >= 1.)?;
    let most = (room - hidden as f32 * LEAST_BACK) / visible.max(1) as f32;
    (visible > 0 && step <= most).then(|| (step * spacing).min(most))
}

/// Whether a card this wide needs the face with the large label.
pub fn is_narrow_card(width: f32) -> bool {
    width <= NARROW_LIMIT.get()
}

thread_local! {
    static INDEX_STRIP: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

/// Tell the layouts which share of a card's height the deck in play needs to
/// show its corner rank and suit, and how many screen pixels a board unit takes.
pub fn set_index_strip(share: f32, pixels_per_unit: f32) {
    INDEX_STRIP.set(Some((
        share,
        NARROW_CARD_PIXELS / pixels_per_unit.max(0.01),
    )));
}

#[cfg(test)]
pub(crate) fn clear_index_strip() {
    INDEX_STRIP.set(None);
}

/// How much of a covered card must show for its own face to be readable. None
/// if the corner is too small for that at any spacing.
pub fn index_strip(card: Vec2) -> Option<f32> {
    INDEX_STRIP
        .get()
        .filter(|&(_, narrowest)| card.x > narrowest)
        .map(|(share, _)| card.y * share)
}

/// Tell the layouts which horizontal span of board space is on screen. Wider
/// than the nominal board, the piles spread apart (up to a limit) and stay centred.
pub fn set_visible_span(x: f32, width: f32) {
    SPAN.with(|span| span.set((x, width.max(BOARD_WIDTH))));
}

/// The horizontal span of board space on screen, as `(x, width)`.
pub fn visible_span() -> (f32, f32) {
    SPAN.with(std::cell::Cell::get)
}

/// Additional logical board height made available by a taller client.
pub fn set_extra_height(extra: f32) {
    EXTRA_HEIGHT.set(extra.max(0.));
}

pub fn extra_height() -> f32 {
    EXTRA_HEIGHT.get()
}

/// How much further apart than usual a taller table lets stacked cards lie.
pub(crate) fn step_growth() -> f32 {
    (1. + extra_height() / 500.).min(MAX_STEP_GROWTH)
}

/// Run `f` as if the window showed exactly the nominal board, for diagrams of a
/// table that must not depend on the window or the deck they are drawn with.
pub fn at_nominal_size<T>(f: impl FnOnce() -> T) -> T {
    struct Restore((f32, f32), f32, Option<(f32, f32)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SPAN.set(self.0);
            EXTRA_HEIGHT.set(self.1);
            INDEX_STRIP.set(self.2);
        }
    }
    let _restore = Restore(
        SPAN.replace((0., BOARD_WIDTH)),
        EXTRA_HEIGHT.replace(0.),
        INDEX_STRIP.take(),
    );
    f()
}

#[derive(Debug, Clone, Copy)]
pub struct BoardLayout {
    pub card_width: f32,
    pub card_height: f32,
    pub top: f32,
    pub row: f32,
    pub bottom: f32,
    left: f32,
    gap: f32,
    columns: usize,
    top_zones: &'static [Zone],
    top_strip: Option<TopStrip>,
    compact_hidden_first: bool,
}

#[derive(Debug, Clone, Copy)]
struct TopStrip {
    width: f32,
    height: f32,
    pitch: f32,
}

const KLONDIKE: &[Zone] = &[
    Zone::Stock,
    Zone::Waste,
    Zone::Foundation(Suit::Clubs),
    Zone::Foundation(Suit::Diamonds),
    Zone::Foundation(Suit::Hearts),
    Zone::Foundation(Suit::Spades),
];
const FREECELL: &[Zone] = &[
    Zone::Cell(0),
    Zone::Cell(1),
    Zone::Cell(2),
    Zone::Cell(3),
    Zone::Foundation(Suit::Clubs),
    Zone::Foundation(Suit::Diamonds),
    Zone::Foundation(Suit::Hearts),
    Zone::Foundation(Suit::Spades),
];

const EIGHT_OFF: &[Zone] = &[
    Zone::Cell(0),
    Zone::Cell(1),
    Zone::Cell(2),
    Zone::Cell(3),
    Zone::Cell(4),
    Zone::Cell(5),
    Zone::Cell(6),
    Zone::Cell(7),
    Zone::Foundation(Suit::Clubs),
    Zone::Foundation(Suit::Diamonds),
    Zone::Foundation(Suit::Hearts),
    Zone::Foundation(Suit::Spades),
];

pub trait TableauView {
    fn column_count(&self) -> usize;
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_;
}

#[cfg(test)]
impl TableauView for solgame_core::engine::RuleGame {
    fn column_count(&self) -> usize {
        self.spec()
            .zones_of(solgame_core::engine::ZoneRole::Tableau)
            .len()
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        let zone = self
            .spec()
            .zones_of(solgame_core::engine::ZoneRole::Tableau)[column];
        self.zone(zone).iter().map(|card| card.face_up)
    }
}

/// Leave a ten-unit breathing gap before the live feedback band.
pub const TABLEAU_BOTTOM: f32 = 631.;

impl BoardLayout {
    pub const SPIDER: Self = Self {
        card_width: 86.,
        card_height: 108.,
        top: 108.,
        row: 250.,
        bottom: TABLEAU_BOTTOM,
        left: 30.,
        gap: 95.,
        columns: 10,
        top_zones: &[Zone::Stock],
        top_strip: None,
        compact_hidden_first: false,
    };

    pub const ACES_UP: Self = Self {
        left: 234.,
        gap: 140.,
        columns: 4,
        top_zones: &[Zone::Stock, Zone::Discard],
        ..Self::SPIDER
    };

    pub const THIRTEENS: Self = Self {
        top_zones: &[Zone::Stock, Zone::Discard],
        ..Self::SPIDER
    };

    pub const FOURTEEN_OUT: Self = Self {
        card_width: 72.,
        card_height: 94.,
        left: 24.,
        gap: 80.,
        columns: 12,
        top_zones: &[Zone::Discard],
        ..Self::SPIDER
    };

    /// Twelve compact columns next to a visible, read-only replacement stock.
    pub const TRUSTY_TWELVE: Self = Self {
        top_zones: &[Zone::Stock],
        ..Self::FOURTEEN_OUT
    };

    /// Thirteen compact columns below four suited foundations.
    pub const BAKERS_DOZEN: Self = Self {
        card_width: 66.,
        card_height: 88.,
        left: 29.,
        gap: 73.,
        columns: 13,
        top_zones: &[
            Zone::Foundation(Suit::Clubs),
            Zone::Foundation(Suit::Diamonds),
            Zone::Foundation(Suit::Hearts),
            Zone::Foundation(Suit::Spades),
        ],
        ..Self::SPIDER
    };

    pub const LINKS: Self = Self {
        top_zones: &[Zone::Stock, Zone::Waste, Zone::Discard],
        ..Self::KLONDIKE
    };

    /// Stock, waste and one shared target, with no row of columns.
    pub const ROBERT: Self = Self {
        card_width: 100.,
        card_height: 126.,
        top: 255.,
        left: 330.,
        gap: 120.,
        top_zones: &[Zone::Stock, Zone::Waste, Zone::FoundationPile(0)],
        ..Self::SPIDER
    };

    pub const GOLF_RUSH: Self = Self {
        top_zones: &[Zone::Stock, Zone::Waste],
        ..Self::KLONDIKE
    };

    pub const SCORPION: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
        ],
        ..Self::KLONDIKE
    };

    pub const STOCK_WITH_CELLS: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::Waste,
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
            Zone::Cell(0),
            Zone::Cell(1),
            Zone::Cell(2),
            Zone::Cell(3),
        ],
        ..Self::SPIDER
    };

    /// Ten open columns and only four numbered foundation piles, without stock or waste.
    pub const FORTRESS: Self = Self {
        top_zones: &[
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
        ],
        top_strip: Some(TopStrip {
            width: 86.,
            height: 108.,
            pitch: 95.,
        }),
        ..Self::SPIDER
    };

    /// Open columns below suited homes, with an optional single holding cell.
    pub const fn open_castle(columns: u8, cell: bool) -> Self {
        const HOMES: &[Zone] = &[
            Zone::Foundation(Suit::Clubs),
            Zone::Foundation(Suit::Diamonds),
            Zone::Foundation(Suit::Hearts),
            Zone::Foundation(Suit::Spades),
        ];
        const CELL_HOMES: &[Zone] = &[
            Zone::Cell(0),
            Zone::Foundation(Suit::Clubs),
            Zone::Foundation(Suit::Diamonds),
            Zone::Foundation(Suit::Hearts),
            Zone::Foundation(Suit::Spades),
        ];
        Self {
            top_zones: if cell { CELL_HOMES } else { HOMES },
            ..Self::wide_stock(columns)
        }
    }

    /// Ten short columns and the standard four suited home piles.
    pub const WESTCLIFF: Self = Self {
        top_zones: KLONDIKE,
        ..Self::SPIDER
    };

    pub const FORTY_THIEVES: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::Waste,
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
            Zone::FoundationPile(4),
            Zone::FoundationPile(5),
            Zone::FoundationPile(6),
            Zone::FoundationPile(7),
        ],
        ..Self::SPIDER
    };

    /// A compact tableau with the same stock, waste and eight home slots.
    pub const fn wide_stock(columns: u8) -> Self {
        let span = columns as f32;
        let gap = 950. / span;
        let card_width = gap - 7.;
        Self {
            card_width,
            card_height: card_width * 1.26,
            left: (1000. - ((span - 1.) * gap + card_width)) / 2.,
            gap,
            columns: columns as _,
            ..Self::FORTY_THIEVES
        }
    }

    /// Fit a wide pairing tableau without overlapping adjacent columns.
    pub const fn pairing_columns(columns: u8, refill: bool) -> Self {
        Self {
            top_zones: if refill {
                &[Zone::Stock, Zone::Discard]
            } else {
                &[Zone::Discard]
            },
            ..Self::wide_stock(columns)
        }
    }

    /// Nine tableau columns and a separately centred row of ten top slots.
    pub const DOUBLE_KLONDIKE: Self = Self {
        card_width: 100.,
        card_height: 126.,
        left: 26.,
        gap: 106.,
        columns: 9,
        top_strip: Some(TopStrip {
            width: 84.,
            height: 106.,
            pitch: 96.,
        }),
        compact_hidden_first: true,
        ..Self::FORTY_THIEVES
    };

    /// Eight tableau columns, three independent wastes, and four numbered foundations.
    pub const BRISTOL: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::WastePile(0),
            Zone::WastePile(1),
            Zone::WastePile(2),
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
        ],
        top_strip: None,
        ..Self::FORTY_AND_EIGHT
    };

    /// Eight open columns and a compact strip for the two supply and eight foundation piles.
    pub const FORTY_AND_EIGHT: Self = Self {
        card_width: 108.,
        gap: 120.,
        columns: 8,
        ..Self::DOUBLE_KLONDIKE
    };

    /// Ten tableau columns and a compact top strip with a dedicated King reserve.
    pub const BATSFORD: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::Waste,
            Zone::Reserve,
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
            Zone::FoundationPile(4),
            Zone::FoundationPile(5),
            Zone::FoundationPile(6),
            Zone::FoundationPile(7),
        ],
        top_strip: Some(TopStrip {
            width: 80.,
            height: 100.,
            pitch: 87.,
        }),
        ..Self::FORTY_THIEVES
    };

    /// Nine tableau columns with six left-aligned top positions.
    pub const CORNER_SUITE: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::Waste,
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
        ],
        ..Self::DOUBLE_KLONDIKE
    };

    pub const SPIDERETTE: Self = Self {
        card_width: 117.,
        card_height: 145.,
        row: 297.,
        columns: 7,
        gap: 137.,
        ..Self::SPIDER
    };

    pub const SPIDERETTE_RUNS: Self = Self {
        top_zones: &[
            Zone::Stock,
            Zone::FoundationPile(0),
            Zone::FoundationPile(1),
            Zone::FoundationPile(2),
            Zone::FoundationPile(3),
        ],
        ..Self::SPIDERETTE
    };

    pub const KLONDIKE: Self = Self {
        card_width: 117.,
        card_height: 145.,
        top: 108.,
        row: 297.,
        bottom: TABLEAU_BOTTOM,
        left: 30.,
        gap: 137.,
        columns: 7,
        top_zones: KLONDIKE,
        top_strip: None,
        compact_hidden_first: true,
    };

    /// Seven-column tableau with a pair of holding cells next to the four homes.
    pub const TWO_CELLS_SEVEN: Self = Self {
        top_zones: &[
            Zone::Cell(0),
            Zone::Cell(1),
            Zone::Foundation(Suit::Clubs),
            Zone::Foundation(Suit::Diamonds),
            Zone::Foundation(Suit::Hearts),
            Zone::Foundation(Suit::Spades),
        ],
        top_strip: Some(TopStrip {
            width: 106.,
            height: 132.,
            pitch: 119.,
        }),
        ..Self::KLONDIKE
    };

    /// Six-column tableau under the standard four suited foundations.
    pub const SIX_SUITED: Self = Self {
        left: 99.,
        columns: 6,
        ..Self::KLONDIKE
    };

    pub const FREECELL: Self = Self {
        card_width: 106.,
        card_height: 132.,
        top: 108.,
        row: 297.,
        bottom: TABLEAU_BOTTOM,
        left: 30.,
        gap: 119.,
        columns: 8,
        top_zones: FREECELL,
        top_strip: None,
        compact_hidden_first: false,
    };

    pub const SEAHAVEN: Self = Self {
        card_width: 86.,
        card_height: 108.,
        gap: 95.,
        columns: 10,
        ..Self::FREECELL
    };

    pub const EIGHT_OFF: Self = Self {
        top_zones: EIGHT_OFF,
        top_strip: Some(TopStrip {
            width: 70.,
            height: 88.,
            pitch: 79.,
        }),
        ..Self::FREECELL
    };

    pub const fn top_zones(self) -> &'static [Zone] {
        self.top_zones
    }

    pub fn card_rect(self, column: usize, y: f32) -> Rect {
        let (left, growth) = self.spread();
        let gap = self.gap + growth / (self.columns.max(2) - 1) as f32;
        Rect::new(
            left + column as f32 * gap,
            y,
            self.card_width,
            self.card_height,
        )
    }

    /// Where the columns start in the visible span, and how much wider than on
    /// the nominal board they are together.
    fn spread(self) -> (f32, f32) {
        let (span_x, span_w) = SPAN.with(std::cell::Cell::get);
        let extra = span_w - BOARD_WIDTH;
        let gaps = (self.columns.max(2) - 1) as f32;
        let room = (self.card_width * MAX_PITCH - self.gap).max(0.) * gaps;
        let growth = extra.min(room);
        // Centre the grown row: with no extra width this is exactly `left`.
        (span_x + self.left + (extra - growth) / 2., growth)
    }

    pub fn slot(self, zone: Zone) -> Option<Rect> {
        if let Zone::Column(col) = zone {
            return (col < self.columns).then(|| self.card_rect(col, self.row));
        }
        let index = self.top_zones.iter().position(|&slot| slot == zone)?;
        if let Some(strip) = self.top_strip {
            // It grows with the columns, so that it stays in line with them.
            let (left, growth) = self.spread();
            let most = self.top_zones.len().max(self.columns).max(2);
            let pitch = strip.pitch + growth / (most - 1) as f32;
            let x = left + index as f32 * pitch;
            let shift = self.centring((self.top_zones.len() - 1) as f32 * pitch + strip.width);
            return Some(Rect::new(x + shift, self.top, strip.width, strip.height));
        }
        // Klondike leaves space between waste and foundations for controls.
        let place = |index: usize| {
            let column = index + usize::from(self.columns == 7 && index >= 2);
            self.card_rect(column, self.top)
        };
        let mut rect = place(index);
        rect.x += self.centring(place(self.top_zones.len() - 1).right() - place(0).x);
        Some(rect)
    }

    /// How far a top row this wide moves to lie over the middle of the columns.
    /// Rows with a stock, a waste or a discard keep their places.
    fn centring(self, width: f32) -> f32 {
        let single = |zone: &Zone| {
            matches!(
                zone,
                Zone::Cell(_) | Zone::Foundation(_) | Zone::FoundationPile(_)
            )
        };
        if !self.top_zones.iter().all(single) {
            return 0.;
        }
        let columns = self.card_rect(self.columns - 1, 0.).right() - self.card_rect(0, 0.).x;
        ((columns - width) / 2.).max(0.)
    }

    pub fn column(self, view: &impl TableauView, column: usize) -> Vec<Rect> {
        self.spaced_column(view, column, true)
    }

    /// The cards of a column, which may lie further apart to show their corners.
    pub(crate) fn spaced_column(
        self,
        view: &impl TableauView,
        column: usize,
        corners: bool,
    ) -> Vec<Rect> {
        if column >= self.columns || column >= view.column_count() {
            return Vec::new();
        }
        let face_up = view.face_up(column);
        let covered = face_up.len().saturating_sub(1);
        let visible = face_up.take(covered).filter(|&up| up).count();
        let hidden = covered - visible;
        let last_y = self.bottom + extra_height() - self.card_height;
        let room = last_y - self.row;
        let card = Vec2::new(self.card_width, self.card_height);
        let (open_step, hidden_step) =
            self.overlap_steps(visible, hidden, room, corners.then_some(card));
        let mut y = self.row;
        view.face_up(column)
            .map(|face_up| {
                // Clamp rounding drift at the usable boundary in the compact
                // Klondike layout; pointer hit-tests use these exact rectangles.
                let card_y = if self.compact_hidden_first {
                    y.min(last_y)
                } else {
                    y
                };
                let rect = self.card_rect(column, card_y);
                y += if face_up { open_step } else { hidden_step };
                rect
            })
            .collect()
    }

    /// How far apart the face-up and face-down cards of a stack lie when its
    /// top card may start at most `room` below its first. Covered cards show
    /// their own corner if a card size is given and the whole stack has room for
    /// that; otherwise they lie closer, with labels.
    pub(crate) fn overlap_steps(
        self,
        visible: usize,
        hidden: usize,
        room: f32,
        card: Option<Vec2>,
    ) -> (f32, f32) {
        let (open, back) = self.label_steps(visible, hidden, room);
        match card.and_then(|card| corner_step(visible, hidden, room, card)) {
            Some(corner) if corner > open => {
                let left = room - visible as f32 * corner;
                (corner, back.min(left / hidden.max(1) as f32))
            }
            _ => (open, back),
        }
    }

    fn label_steps(self, visible: usize, hidden: usize, room: f32) -> (f32, f32) {
        let spacing = crate::card_spacing::factor();
        let fits = |spacing: f32| (visible as f32 * 25. + hidden as f32 * 13.) * spacing <= room;
        // Roomy only spends spare room: a stack that no longer fits is laid out
        // exactly as at Standard, never tighter than the default.
        let base = spacing.min(if fits(spacing) { spacing } else { 1. });
        // A taller table lets a stack show more of every card, as far as this
        // stack still fits.
        let looser = spacing * step_growth();
        let most = room / (visible as f32 * 25. + hidden as f32 * 13.).max(1.);
        self.steps_at(looser.min(most).max(base), visible, hidden, room)
    }

    fn steps_at(self, spacing: f32, visible: usize, hidden: usize, room: f32) -> (f32, f32) {
        let open = 25. * spacing;
        let hidden_step = 13. * spacing;
        const HIDDEN_MIN: f32 = 4.;
        let visible = visible as f32;
        let hidden = hidden as f32;
        let desired = visible * open + hidden * hidden_step;
        if desired <= room {
            return (open, hidden_step);
        }
        if !self.compact_hidden_first || hidden == 0. {
            let scale = (room / desired.max(1.)).min(1.);
            return (open * scale, hidden_step * scale);
        }
        // Keep the 25-unit face indices readable as long as possible. Each
        // hidden card keeps a small band, except if the budget itself is
        // smaller than those bands (not reachable in a normal Klondike deal).
        let compact_hidden = ((room - visible * open) / hidden)
            .max(HIDDEN_MIN)
            .min(room / hidden)
            .min(hidden_step);
        let remaining = (room - hidden * compact_hidden).max(0.);
        let compact_open = (remaining / visible.max(1.)).min(open);
        (compact_open, compact_hidden)
    }

    /// Header piles are single targets. Columns address the exposed card band.
    pub fn hit_pile(self, view: &impl TableauView, point: Vec2) -> Option<(Zone, usize)> {
        self.top_zones()
            .iter()
            .find(|&&z| self.slot(z).is_some_and(|r| r.contains(point)))
            .map(|&z| (z, 0))
            .or_else(|| {
                self.hit_tableau(view, point)
                    .map(|(c, i)| (Zone::Column(c), i))
            })
    }

    pub fn hit_tableau(self, view: &impl TableauView, point: Vec2) -> Option<(usize, usize)> {
        for column in 0..self.columns.min(view.column_count()) {
            let rects = self.column(view, column);
            if rects.is_empty() && self.card_rect(column, self.row).contains(point) {
                return Some((column, 0));
            }
            if let Some((index, _)) = rects
                .iter()
                .enumerate()
                .rev()
                .find(|(_, rect)| rect.contains(point))
            {
                return Some((column, index));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::vec2;

    struct Sample(&'static [bool]);
    impl TableauView for Sample {
        fn column_count(&self) -> usize {
            1
        }
        fn face_up(&self, _: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
            self.0.iter().copied()
        }
    }

    #[test]
    fn cells_and_homes_lie_over_the_middle_of_the_columns() {
        for (x, width) in [(0., 1000.), (-300., 1600.)] {
            set_visible_span(x, width);
            for (layout, moved) in [
                (BoardLayout::SEAHAVEN, true),
                (BoardLayout::FORTRESS, true),
                (BoardLayout::BAKERS_DOZEN, true),
                (BoardLayout::TWO_CELLS_SEVEN, true),
                (BoardLayout::open_castle(8, true), true),
                (BoardLayout::open_castle(7, true), true),
                // The stock stays over the first column.
                (BoardLayout::SCORPION, false),
                (BoardLayout::CORNER_SUITE, false),
            ] {
                let zones = layout.top_zones();
                let left = layout.slot(zones[0]).unwrap().x;
                let right = layout.slot(zones[zones.len() - 1]).unwrap().right();
                let first = layout.card_rect(0, 0.).x;
                let last = layout.card_rect(layout.columns - 1, 0.).right();
                if moved {
                    assert!(((left - first) - (last - right)).abs() < 0.1);
                } else {
                    assert!((left - first).abs() < 0.1);
                }
            }
        }
        set_visible_span(0., 1000.);
    }

    #[test]
    fn a_top_row_with_its_own_cards_stays_in_line_with_the_columns() {
        for board in [
            BoardLayout::EIGHT_OFF,
            BoardLayout::DOUBLE_KLONDIKE,
            BoardLayout::BATSFORD,
            BoardLayout::CORNER_SUITE,
        ] {
            // The last pile of each row, or of the shorter one when it is the top row.
            let last = board.top_zones().len() - 1;
            let below = if last < board.columns {
                last
            } else {
                board.columns - 1
            };
            let offsets = || {
                let top = |i: usize| board.slot(board.top_zones()[i]).unwrap().x;
                [
                    top(0) - board.card_rect(0, 0.).x,
                    top(last) - board.card_rect(below, 0.).x,
                ]
            };
            let nominal = offsets();
            for width in [1100., 1217., 1700.] {
                set_visible_span((1000. - width) / 2., width);
                for (wide, nominal) in offsets().iter().zip(nominal) {
                    assert!((wide - nominal).abs() < 0.01, "{board:?}");
                }
            }
            set_visible_span(0., 1000.);
        }
    }

    #[test]
    fn wide_spans_spread_piles_symmetrically_and_reset() {
        let board = BoardLayout::KLONDIKE;
        let nominal = board.card_rect(0, 0.).x;
        set_visible_span(-200., 1400.);
        let (first, last) = (board.card_rect(0, 0.), board.card_rect(6, 0.));
        assert!(first.x - -200. > nominal, "piles keep a margin");
        assert!(
            (first.x + 200. - (1200. - last.right())).abs() < 2.,
            "centred"
        );
        assert!(board.card_rect(1, 0.).x - first.x > board.gap);
        assert!(board.card_rect(1, 0.).x - first.x <= board.card_width * MAX_PITCH + 0.01);
        set_visible_span(0., 1000.);
        assert_eq!(board.card_rect(0, 0.).x, nominal);
    }

    #[test]
    fn fitting_klondike_columns_preserve_nominal_spacing() {
        let board = BoardLayout::KLONDIKE;
        let rects = board.column(&Sample(&[false, false, true, true]), 0);
        let ys: Vec<_> = rects.iter().map(|r| r.y).collect();
        assert_eq!(
            ys,
            [board.row, board.row + 13., board.row + 26., board.row + 51.]
        );
    }

    #[test]
    fn only_cards_that_are_small_on_the_screen_get_the_large_label() {
        // Quadruple Klondike's waste in a small and in a large window.
        set_narrow_cards(Some(1.17));
        assert!(is_narrow_card(56.) && !is_narrow_card(66.));
        set_narrow_cards(Some(2.06));
        assert!(!is_narrow_card(56.));
        set_narrow_cards(None);
        assert!(!is_narrow_card(30.));
    }

    #[test]
    fn dense_mixed_klondike_preserves_face_bands_before_compressing_them() {
        let board = BoardLayout::KLONDIKE;
        let sample = Sample(&[
            false, false, false, false, false, false, true, true, true, true, true, true, true,
        ]);
        let rects = board.column(&sample, 0);
        let hidden = rects[1].y - rects[0].y;
        assert!((4. ..13.).contains(&hidden));
        for pair in rects[6..].windows(2) {
            assert!((pair[1].y - pair[0].y - 25.).abs() < 0.001);
        }
        assert!(rects.last().unwrap().bottom() <= board.bottom);
        for (index, rect) in rects.iter().enumerate() {
            assert_eq!(
                board.hit_tableau(&sample, vec2(rect.x + 3., rect.y + 2.)),
                Some((0, index))
            );
        }
        let taller = Sample(&[
            false, false, true, true, true, true, true, true, true, true, true,
        ]);
        let taller_rects = board.column(&taller, 0);
        assert_eq!(taller_rects[1].y - taller_rects[0].y, 4.);
        assert!((4. ..25.).contains(&(taller_rects[3].y - taller_rects[2].y)));
        assert!(taller_rects.last().unwrap().bottom() <= board.bottom);
    }

    #[test]
    fn dense_all_face_up_still_fits_by_compressing_all_bands_equally() {
        let board = BoardLayout::KLONDIKE;
        let sample = Sample(&[true; 13]);
        let rects = board.column(&sample, 0);
        let expected = (board.bottom - board.row - board.card_height) / 12.;
        for pair in rects.windows(2) {
            assert!((pair[1].y - pair[0].y - expected).abs() < 0.001);
        }
        let last = rects.last().unwrap();
        assert!(last.bottom() <= board.bottom);
        assert!((last.bottom() - board.bottom).abs() < 0.001);
        assert_eq!(
            board.hit_tableau(&sample, vec2(last.x + 3., last.bottom() - 0.5)),
            Some((0, 12))
        );
    }

    #[test]
    fn separate_zone_shapes_share_geometry() {
        let k = BoardLayout::KLONDIKE;
        assert_eq!(k.top_zones().len(), 6);
        assert!(k.slot(Zone::Cell(0)).is_none());
        assert_eq!(k.slot(Zone::Foundation(Suit::Clubs)).unwrap().x, 441.);
        let f = BoardLayout::FREECELL;
        assert_eq!(f.top_zones().len(), 8);
        assert!(f.slot(Zone::Waste).is_none());
        assert!(f.slot(Zone::Column(7)).is_some());
        assert!(f.slot(Zone::Column(8)).is_none());
    }

    #[test]
    fn both_tableaux_use_same_topmost_hit_testing() {
        let k = BoardLayout::KLONDIKE;
        let deal = |id| {
            solgame_core::engine::registry::lookup_str(id)
                .unwrap()
                .start(42)
                .unwrap()
        };
        let klondike = deal("klondike-draw1");
        assert_eq!(k.column(&klondike, 6)[1].y, k.row + 13.);
        let f = BoardLayout::FREECELL;
        let freecell = deal("freecell");
        let rects = f.column(&freecell, 7);
        assert_eq!(rects.len(), 6);
        assert_eq!(rects[1].y, f.row + 25.);
        let hit = |rect: Rect| vec2(rect.x + 5., rect.y + 5.);
        assert_eq!(f.hit_tableau(&freecell, hit(rects[5])), Some((7, 5)));
        let k_rect = k.column(&klondike, 6)[6];
        assert_eq!(k.hit_tableau(&klondike, hit(k_rect)), Some((6, 6)));
    }

    /// #460: whatever the pile depth, spacing setting or window height, every
    /// card of a stack stays on the board and is the topmost hit at its band.
    #[test]
    fn deep_stacks_always_fit_the_board_at_every_spacing_and_height() {
        use crate::card_spacing::{set, Spacing};
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                set(Spacing::Standard);
                set_extra_height(0.);
            }
        }
        let _reset = Reset;
        let layouts = [
            BoardLayout::KLONDIKE,
            BoardLayout::FREECELL,
            BoardLayout::SEAHAVEN,
            BoardLayout::SPIDER,
            BoardLayout::FORTY_THIEVES,
            BoardLayout::SCORPION,
            BoardLayout::BAKERS_DOZEN,
            BoardLayout::DOUBLE_KLONDIKE,
        ];
        for spacing in Spacing::ALL {
            set(spacing);
            for extra in [0., 120., 400.] {
                set_extra_height(extra);
                for layout in layouts {
                    for depth in [1usize, 7, 13, 25, 52] {
                        for hidden in [0, depth / 2] {
                            let faces: Vec<bool> = (0..depth).map(|i| i >= hidden).collect();
                            let sample = Sample(Box::leak(faces.into_boxed_slice()));
                            let rects = layout.column(&sample, 0);
                            assert_eq!(rects.len(), depth);
                            let last = rects.last().unwrap();
                            assert!(
                                last.bottom() <= layout.bottom + extra + 0.01,
                                "{spacing:?} +{extra} depth {depth}: {} > {}",
                                last.bottom(),
                                layout.bottom + extra
                            );
                            assert!(rects.windows(2).all(|w| w[1].y >= w[0].y));
                            let top = last;
                            assert_eq!(
                                layout.hit_tableau(&sample, vec2(top.x + 2., top.bottom() - 1.)),
                                Some((0, depth - 1))
                            );
                        }
                    }
                }
            }
        }
    }

    /// Design inputs from docs/table-proportions.md, as fractions of the 1000-wide board.
    #[test]
    fn layouts_keep_measured_proportions() {
        for (name, l) in [
            ("klondike", BoardLayout::KLONDIKE),
            ("freecell", BoardLayout::FREECELL),
            ("spider", BoardLayout::SPIDER),
        ] {
            let ratio = l.card_height / l.card_width;
            assert!((1.22..=1.27).contains(&ratio), "{name} card ratio {ratio}");
            let last = l.card_rect(l.columns - 1, l.row);
            let (left, right) = (l.card_rect(0, l.row).x, 1000. - last.right());
            assert!((left - right).abs() <= 2., "{name} margins {left}/{right}");
            let gutter = l.gap - l.card_width;
            assert!(gutter / l.card_width >= 0.1, "{name} gutter {gutter}");
            // A fanned face-up card must leave room for its 25-unit index band
            // on at least seven overlapped cards at normal spacing.
            let room = l.bottom - l.row - l.card_height;
            assert!(room >= 7. * 25., "{name} stack room {room}");
        }
    }

    #[test]
    fn covered_cards_show_their_corner_while_the_stack_has_room() {
        const FACES: [bool; 14] = [true; 14];
        let step = |cards: usize| {
            let rects = BoardLayout::KLONDIKE.column(&Sample(&FACES[..cards]), 0);
            rects[1].y - rects[0].y
        };
        let labels: Vec<f32> = (2..=14).map(step).collect();
        set_index_strip(0.45, 2.);
        let card = BoardLayout::KLONDIKE.card_rect(0, 0.).size();
        let corner = index_strip(card).unwrap();
        let steps: Vec<f32> = (2..=14).map(step).collect();
        assert!((steps[0] - corner).abs() < 0.01);
        let turn = steps.iter().position(|&s| s < corner - 0.01).unwrap();
        assert!((2..12).contains(&turn), "{turn}");
        assert_eq!(steps[turn..], labels[turn..], "then labels, as without");
        at_nominal_size(|| assert_eq!(step(3), labels[1], "a diagram ignores the deck"));
        assert!((step(3) - corner).abs() < 0.01);
        // A corner too small to read is no use, however much of it shows.
        set_index_strip(0.45, 0.5);
        assert_eq!(step(3), labels[1]);
        clear_index_strip();
    }

    #[test]
    fn roomy_spacing_also_loosens_cards_that_show_their_corner() {
        use crate::card_spacing::{set, Spacing};
        let step = |spacing| {
            set(spacing);
            let rects = BoardLayout::KLONDIKE.column(&Sample(&[true; 2]), 0);
            set(Spacing::Standard);
            rects[1].y - rects[0].y
        };
        let labels = step(Spacing::Compact);
        set_index_strip(0.3, 2.);
        let standard = step(Spacing::Standard);
        assert!((step(Spacing::Roomy) - 1.3 * standard).abs() < 0.01);
        assert_eq!(step(Spacing::Compact), labels, "Compact keeps the labels");
        clear_index_strip();
    }
}
