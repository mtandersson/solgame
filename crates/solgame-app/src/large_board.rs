//! Tables for three- and four-deck games: up to twenty columns under as many as
//! sixteen foundations.
//!
//! The rows follow from the piles a game has, so a new large game needs no
//! geometry of its own. Cards are as wide as the window lets the columns be.

use crate::board::BoardLayout;
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, Layout, ZoneId, ZoneRole};

/// The first row of piles, below the toolbar.
pub const TOP: f32 = 84.;
/// Height of a card for its width.
const ASPECT: f32 = 1.26;
/// Share of the distance between two columns that the card covers.
const FILL: f32 = 0.91;
/// Widest card on a table of the nominal height, and at all.
const CARD_WIDTH: f32 = 86.;
const MAX_CARD_WIDTH: f32 = 100.;
/// Narrowest card for homes set in two rows.
const SMALL_CARD: f32 = 48.;
/// Columns with few neighbours still stay together.
const MAX_PITCH: f32 = 1.45;
const MARGIN: f32 = 20.;
/// Space between two rows of piles.
const ROW_GAP: f32 = 9.;

pub struct Piles {
    /// One rectangle per zone: its slot and first card.
    pub slots: Vec<Rect>,
    /// How far down the cards of each zone may reach.
    pub floors: Vec<f32>,
}

/// Evenly spaced places across the table.
#[derive(Clone, Copy)]
struct Row {
    left: f32,
    pitch: f32,
    card: f32,
}

impl Row {
    /// Centre `places` cards (fractions allowed) in `area`.
    fn fit(area: Rect, places: f32, widest: f32) -> Self {
        let room = area.w - 2. * MARGIN;
        // The last card needs no gap after it.
        let pitch = room / (places - 1. + FILL);
        let card = (pitch * FILL).min(widest);
        let pitch = pitch.min(card * MAX_PITCH);
        let across = (places - 1.) * pitch + card;
        Self {
            left: area.x + (area.w - across) / 2.,
            pitch,
            card,
        }
    }

    fn at(self, place: f32, y: f32) -> Rect {
        Rect::new(
            self.left + place * self.pitch,
            y,
            self.card,
            self.card * ASPECT,
        )
    }

    fn below(self, y: f32) -> f32 {
        y + self.card * ASPECT + ROW_GAP
    }
}

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let zones = |wanted: &dyn Fn(ZoneRole, Layout) -> bool| -> Vec<usize> {
        spec.zones
            .iter()
            .enumerate()
            .filter(|(_, zone)| wanted(zone.role, zone.layout))
            .map(|(i, _)| i)
            .collect()
    };
    let homes = spec.zones_of(ZoneRole::Foundation);
    let cells = spec.zones_of(ZoneRole::Cell);
    let supply = zones(&|role, layout| {
        matches!(role, ZoneRole::Stock | ZoneRole::Waste)
            || (role == ZoneRole::Reserve && layout == Layout::Pile)
    });
    // Open reserves stand to the left of the columns they feed.
    let reserves = zones(&|role, layout| role == ZoneRole::Reserve && layout != Layout::Pile);
    let removed = spec.zones_of(ZoneRole::Discard);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for zone in spec.zones_of(ZoneRole::Tableau) {
        let row = usize::from(spec.zones[zone.index()].grid.1.max(1) - 1);
        rows.resize_with(rows.len().max(row + 1), Vec::new);
        rows[row].push(zone.index());
    }

    let mut piles = Piles {
        slots: vec![Rect::default(); spec.zones.len()],
        floors: vec![area.bottom(); spec.zones.len()],
    };
    let growth = (area.h / 547.).max(1.);
    let widest = (CARD_WIDTH * growth).min(MAX_CARD_WIDTH);
    let between = if reserves.is_empty() { 0. } else { 0.4 };
    let beside = if removed.is_empty() { 0. } else { 1.2 };
    let across = rows.iter().map(Vec::len).max().unwrap_or(1).max(1) + reserves.len();
    let columns = Row::fit(area, across as f32 + between + beside, widest);

    let mut y = area.y;
    // Few columns: the piles the player draws from are as large as the columns.
    let large_supply = spec.refill.is_some() && reserves.is_empty();
    // Room for the cards of one draw beside the waste, in places of its row.
    // Narrow cards need more, but have a gap before the homes to use as well.
    let covered = spec.stock.map_or(0, |stock| stock.draw.saturating_sub(1));
    let fan = match (covered, large_supply) {
        (0, _) => 0.,
        (n, true) => 0.25 * f32::from(n) + 0.1,
        (n, false) => 0.65 * f32::from(n) - 0.4,
    };
    let mut place = 0.;
    let supply: Vec<(usize, f32)> = supply
        .into_iter()
        .map(|zone| {
            let here = place;
            let wide = spec.zones[zone].role == ZoneRole::Waste;
            place += if wide { 1. + fan } else { 1. };
            (zone, here)
        })
        .collect();
    let width = place;
    if !cells.is_empty() {
        // Cells and homes each get a row, so that both keep readable cards.
        let row = Row::fit(area, cells.len().max(homes.len()) as f32, columns.card);
        for line in [&cells, &homes] {
            let indent = (cells.len().max(homes.len()) - line.len()) as f32 / 2.;
            for (i, zone) in line.iter().enumerate() {
                piles.slots[zone.index()] = row.at(indent + i as f32, y);
            }
            y = row.below(y);
        }
    } else if large_supply {
        // The homes stand beside them in two rows of small cards.
        for &(zone, place) in &supply {
            piles.slots[zone] = columns.at(place, y);
        }
        let height = columns.card * ASPECT;
        let card = ((height - ROW_GAP / 2.) / 2. / ASPECT).max(SMALL_CARD);
        let line = card * ASPECT + ROW_GAP / 2.;
        let half = homes.len().div_ceil(2);
        let right = columns.at(across as f32 - 1., y).right();
        let left = columns.at(width + 0.3, y).x;
        let pitch = ((right - left - card) / (half - 1).max(1) as f32).min(card * MAX_PITCH);
        let left = right - card - pitch * (half - 1) as f32;
        for (i, zone) in homes.iter().enumerate() {
            piles.slots[zone.index()] = Rect::new(
                left + (i % half) as f32 * pitch,
                y + (i / half) as f32 * line,
                card,
                card * ASPECT,
            );
        }
        y = columns.below(y).max(y + line + card * ASPECT + ROW_GAP);
    } else if !homes.is_empty() {
        let gap = if supply.is_empty() { 0. } else { 0.5 };
        let row = Row::fit(area, width + gap + homes.len() as f32, columns.card);
        for &(zone, place) in &supply {
            piles.slots[zone] = row.at(place, y);
        }
        for (i, zone) in homes.iter().enumerate() {
            piles.slots[zone.index()] = row.at(width + gap + i as f32, y);
        }
        y = row.below(y);
    }

    for (i, zone) in reserves.iter().enumerate() {
        piles.slots[*zone] = columns.at(i as f32, y);
    }
    let first = reserves.len() as f32 + between;
    let height = (area.bottom() - y + ROW_GAP) / rows.len().max(1) as f32;
    for (line, row) in rows.iter().enumerate() {
        let top = y + line as f32 * height;
        for (i, &zone) in row.iter().enumerate() {
            piles.slots[zone] = columns.at(first + i as f32, top);
            piles.floors[zone] = top + height - ROW_GAP;
        }
    }
    for ZoneId(zone) in removed {
        piles.slots[usize::from(zone)] = columns.at(across as f32 + beside - 1., y);
    }
    piles
}

/// The cards of a column from `slot` down to `floor`, closest where they are
/// face down, with the player's card spacing.
pub fn fan(slot: Rect, floor: f32, faces: impl ExactSizeIterator<Item = bool>) -> Vec<Rect> {
    let faces: Vec<bool> = faces.collect();
    let covered = &faces[..faces.len().saturating_sub(1)];
    let open = covered.iter().filter(|&&up| up).count();
    let room = (floor - slot.bottom()).max(0.);
    let (face, back) = BoardLayout::KLONDIKE.overlap_steps(open, covered.len() - open, room);
    let mut y = slot.y;
    faces
        .iter()
        .map(|&up| {
            let rect = Rect::new(slot.x, y.min(floor - slot.h).max(slot.y), slot.w, slot.h);
            y += if up { face } else { back };
            rect
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{at_nominal_size, set_extra_height, set_visible_span};
    use crate::generic_board::GenericBoard;
    use solgame_core::engine::registry::{entries, BoardProfile, Entry, Grid};

    fn large() -> impl Iterator<Item = &'static Entry> {
        entries()
            .iter()
            .filter(|entry| entry.metadata().desktop.board == BoardProfile::Grid(Grid::Large))
    }

    #[test]
    fn piles_stay_apart_and_on_the_table_in_every_window_shape() {
        // Nominal, wide, tall, and a large monitor.
        for (width, extra) in [(1000., 0.), (1500., 0.), (1000., 500.), (1800., 400.)] {
            at_nominal_size(|| {
                set_visible_span((1000. - width) / 2., width);
                set_extra_height(extra);
                let table = Rect::new((1000. - width) / 2., 0., width, 631. + extra);
                for entry in large() {
                    let id = entry.id();
                    let game = entry.start(3).unwrap();
                    let board = GenericBoard::for_game(&game);
                    let piles: Vec<Rect> = (0..entry.spec().zones.len())
                        .map(|i| {
                            let zone = ZoneId(i as u16);
                            let slot = board.slot(zone).unwrap();
                            let cards = board.card_rects(&game, zone);
                            cards.into_iter().fold(slot, |a, b| a.combine_with(b))
                        })
                        .collect();
                    for (i, pile) in piles.iter().enumerate() {
                        assert!(pile.w >= 43., "{id}: cards of {} units", pile.w);
                        assert!(
                            pile.x >= table.x + MARGIN - 0.01
                                && pile.right() <= table.right() - MARGIN + 0.01
                                && pile.bottom() <= table.bottom() + 0.01,
                            "{id}: {pile:?} leaves {table:?}"
                        );
                        for other in &piles[..i] {
                            assert!(!pile.overlaps(other), "{id}: {pile:?} covers {other:?}");
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn own_rules_that_turn_more_cards_still_show_each_of_them() {
        use solgame_core::engine::{registry::lookup_str, Action, Game as _};
        at_nominal_size(|| {
            let mut tried = 0;
            for entry in large().filter(|entry| entry.spec().stock.is_some()) {
                for draw in 1..=5 {
                    let id = format!("{}--d{draw}", entry.id());
                    let Some(own) = lookup_str(&id) else {
                        continue;
                    };
                    tried += 1;
                    let mut game = own.start(3).unwrap();
                    game.apply(Action::Draw).unwrap();
                    let board = GenericBoard::for_game(&game);
                    let waste = own.spec().first_of(ZoneRole::Waste).unwrap();
                    let cards = board.card_rects(&game, waste);
                    assert_eq!(cards.len(), draw, "{id}");
                    for pair in cards.windows(2) {
                        assert!(pair[1].x - pair[0].x >= 20., "{id}: {pair:?}");
                    }
                    for i in 0..own.spec().zones.len() {
                        let zone = ZoneId(i as u16);
                        let slot = board.slot(zone).unwrap();
                        assert!(slot.w >= 41., "{id}: cards of {} units", slot.w);
                        let clear = cards.iter().all(|card| !card.overlaps(&slot));
                        assert!(zone == waste || clear, "{id}: waste covers {i}");
                    }
                }
            }
            assert!(tried >= 30, "only {tried} variants");
        });
    }

    #[test]
    fn opening_columns_show_the_index_of_every_open_card() {
        at_nominal_size(|| {
            for entry in large() {
                let game = entry.start(3).unwrap();
                let board = GenericBoard::for_game(&game);
                for zone in entry.spec().zones_of(ZoneRole::Tableau) {
                    let faces = game.zone(zone).iter().map(|card| card.face_up);
                    for (pair, up) in board.card_rects(&game, zone).windows(2).zip(faces) {
                        let step = pair[1].y - pair[0].y;
                        assert!(!up || step >= 16., "{}: {step}", entry.id());
                    }
                }
            }
        });
    }

    #[test]
    fn a_very_long_column_is_squeezed_but_never_leaves_its_row() {
        let slot = Rect::new(20., 150., 55., 69.);
        let faces: Vec<bool> = (0..40).map(|i| i >= 15).collect();
        let cards = fan(slot, 631., faces.into_iter());
        assert_eq!(cards.len(), 40);
        assert!(cards.windows(2).all(|pair| pair[1].y > pair[0].y));
        assert!(cards.last().unwrap().bottom() <= 631.01);
        assert!(fan(slot, 631., std::iter::empty()).is_empty());
    }
}
