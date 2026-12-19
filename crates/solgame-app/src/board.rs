//! Shared board geometry. Rule commands and card selection stay in controllers.
use macroquad::prelude::{Rect, Vec2};
use solgame_core::{freecell, Game, Suit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Stock,
    Waste,
    Cell(usize),
    Foundation(Suit),
    Column(usize),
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

pub trait TableauView {
    fn column_count(&self) -> usize;
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_;
}

impl TableauView for Game {
    fn column_count(&self) -> usize {
        Self::COLUMN_COUNT
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        self.column(column).iter().map(|card| card.face_up)
    }
}

impl TableauView for freecell::Game {
    fn column_count(&self) -> usize {
        self.columns().len()
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        std::iter::repeat_n(true, self.columns().get(column).map_or(0, Vec::len))
    }
}

impl TableauView for solgame_core::spider::Game {
    fn column_count(&self) -> usize {
        self.columns().len()
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        self.columns()
            .get(column)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|card| card.face_up)
    }
}

impl BoardLayout {
    pub const SPIDER: Self = Self {
        card_width: 86.,
        card_height: 108.,
        top: 108.,
        row: 250.,
        bottom: 617.,
        left: 30.,
        gap: 95.,
        columns: 10,
        top_zones: &[Zone::Stock],
    };

    pub const KLONDIKE: Self = Self {
        card_width: 117.,
        card_height: 145.,
        top: 108.,
        row: 297.,
        bottom: 617.,
        left: 30.,
        gap: 137.,
        columns: 7,
        top_zones: KLONDIKE,
    };

    pub const FREECELL: Self = Self {
        card_width: 106.,
        card_height: 132.,
        top: 108.,
        row: 297.,
        bottom: 617.,
        left: 30.,
        gap: 119.,
        columns: 8,
        top_zones: FREECELL,
    };

    pub const fn top_zones(self) -> &'static [Zone] {
        self.top_zones
    }

    pub fn card_rect(self, column: usize, y: f32) -> Rect {
        Rect::new(
            self.left + column as f32 * self.gap,
            y,
            self.card_width,
            self.card_height,
        )
    }

    pub fn slot(self, zone: Zone) -> Option<Rect> {
        if let Zone::Column(col) = zone {
            return (col < self.columns).then(|| self.card_rect(col, self.row));
        }
        let index = self.top_zones.iter().position(|&slot| slot == zone)?;
        // Klondike leaves space between waste and foundations for controls.
        let column = index + usize::from(self.columns == 7 && index >= 2);
        Some(self.card_rect(column, self.top))
    }

    pub fn column(self, view: &impl TableauView, column: usize) -> Vec<Rect> {
        if column >= self.columns || column >= view.column_count() {
            return Vec::new();
        }
        let steps = |face_up| if face_up { 25. } else { 13. };
        let face_up = view.face_up(column);
        let covered = face_up.len().saturating_sub(1);
        let desired: f32 = face_up.take(covered).map(steps).sum();
        let scale = ((self.bottom - self.row - self.card_height) / desired.max(1.)).min(1.);
        let mut y = self.row;
        view.face_up(column)
            .map(|face_up| {
                let rect = self.card_rect(column, y);
                y += scale * steps(face_up);
                rect
            })
            .collect()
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
        let klondike = Game::new(42);
        assert_eq!(k.column(&klondike, 6)[1].y, k.row + 13.);
        let f = BoardLayout::FREECELL;
        let freecell = freecell::Game::new(42);
        let rects = f.column(&freecell, 7);
        assert_eq!(rects.len(), 6);
        assert_eq!(rects[1].y, f.row + 25.);
        let hit = |rect: Rect| vec2(rect.x + 5., rect.y + 5.);
        assert_eq!(f.hit_tableau(&freecell, hit(rects[5])), Some((7, 5)));
        let k_rect = k.column(&klondike, 6)[6];
        assert_eq!(k.hit_tableau(&klondike, hit(k_rect)), Some((6, 6)));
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
}
