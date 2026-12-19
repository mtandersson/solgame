//! Geometry and hit testing for any shared-engine game, from its zones alone.
//!
//! Zones map onto the existing [`BoardLayout`] metrics by role, so a generic
//! Klondike or FreeCell table lands on exactly the rectangles the per-game
//! tables use today. Nothing here knows a game's rules.

use crate::board::{BoardLayout, TableauView, Zone};
use macroquad::prelude::{Rect, Vec2};
use solgame_core::engine::{RuleGame, ZoneId, ZoneRole};

/// What a point on the table is over: a zone and the card index within it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub zone: ZoneId,
    pub index: usize,
}

pub struct GenericBoard {
    layout: BoardLayout,
    /// Board zone of every engine zone, where the layout has a place for it.
    zones: Vec<Option<Zone>>,
    tableau: Vec<ZoneId>,
}

struct Columns<'a> {
    game: &'a RuleGame,
    ids: &'a [ZoneId],
}

impl TableauView for Columns<'_> {
    fn column_count(&self) -> usize {
        self.ids.len()
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        self.ids
            .get(column)
            .map(|&id| self.game.zone(id))
            .unwrap_or_default()
            .iter()
            .map(|card| card.face_up)
    }
}

impl GenericBoard {
    /// Zones the layout cannot place (extra foundations, discards) get no rectangle.
    pub fn new(game: &RuleGame, layout: BoardLayout) -> Self {
        let spec = game.spec();
        let tableau = spec.zones_of(ZoneRole::Tableau);
        let foundations = spec.zones_of(ZoneRole::Foundation);
        let cells = spec.zones_of(ZoneRole::Cell);
        let zones = spec
            .zones
            .iter()
            .enumerate()
            .map(|(i, z)| {
                let id = ZoneId(i as u16);
                match z.role {
                    ZoneRole::Stock => Some(Zone::Stock),
                    ZoneRole::Waste => Some(Zone::Waste),
                    ZoneRole::Foundation => z.fixed_suit.map(Zone::Foundation).or_else(|| {
                        foundations
                            .iter()
                            .position(|&slot| slot == id)
                            .map(Zone::FoundationPile)
                    }),
                    ZoneRole::Tableau => tableau.iter().position(|&t| t == id).map(Zone::Column),
                    ZoneRole::Cell => cells.iter().position(|&c| c == id).map(Zone::Cell),
                    _ => None,
                }
                .filter(|zone| layout.slot(*zone).is_some())
            })
            .collect();
        Self {
            layout,
            zones,
            tableau,
        }
    }

    pub const fn layout(&self) -> BoardLayout {
        self.layout
    }

    /// The empty-pile slot of a zone; the base position of its first card.
    pub fn slot(&self, zone: ZoneId) -> Option<Rect> {
        self.layout.slot((*self.zones.get(zone.index())?)?)
    }

    /// One rectangle per card of the zone, bottom to top. Non-tableau piles stack
    /// every card on the slot.
    pub fn card_rects(&self, game: &RuleGame, zone: ZoneId) -> Vec<Rect> {
        match self.zones.get(zone.index()).copied().flatten() {
            Some(Zone::Column(column)) => self.layout.column(
                &Columns {
                    game,
                    ids: &self.tableau,
                },
                column,
            ),
            Some(other) => {
                let slot = self.layout.slot(other).expect("mapped zones have slots");
                vec![slot; game.zone(zone).len()]
            }
            None => Vec::new(),
        }
    }

    /// Topmost card (or empty slot) under `point`, tableau columns first.
    pub fn hit(&self, game: &RuleGame, point: Vec2) -> Option<Hit> {
        let columns = Columns {
            game,
            ids: &self.tableau,
        };
        if let Some((column, index)) = self.layout.hit_tableau(&columns, point) {
            return Some(Hit {
                zone: self.tableau[column],
                index,
            });
        }
        let zone = (0..self.zones.len())
            .map(|i| ZoneId(i as u16))
            .find(|&z| self.slot(z).is_some_and(|r| r.contains(point)))?;
        Some(Hit {
            zone,
            index: game.zone(zone).len().saturating_sub(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::klondike_game::KlondikeGame as Game;
    use macroquad::prelude::vec2;
    use solgame_core::engine::{registry, Action, Game as _};
    use solgame_core::{DrawProfile, Move, Suit};

    fn generic(id: &str, seed: u64) -> RuleGame {
        registry::lookup_str(id).unwrap().start(seed).unwrap()
    }

    fn assert_rect(a: Rect, b: Rect) {
        assert_eq!((a.x, a.y, a.w, a.h), (b.x, b.y, b.w, b.h));
    }

    #[test]
    fn pocket_parade_maps_every_cell_and_foundation() {
        let game = generic("pocket-parade", 33);
        let board = GenericBoard::new(&game, BoardLayout::STOCK_WITH_CELLS);
        for n in 0..game.spec().zones.len() {
            let zone = ZoneId(n as u16);
            let area = board.slot(zone).unwrap();
            assert_eq!(
                board
                    .hit(&game, vec2(area.x + area.w / 2., area.y + 2.))
                    .unwrap()
                    .zone,
                zone
            );
        }
    }

    #[test]
    fn forty_thieves_has_twenty_independently_addressable_slots() {
        let game = generic("forty-thieves", 33);
        let board = GenericBoard::new(&game, BoardLayout::FORTY_THIEVES);
        let cols = game.spec().zones_of(ZoneRole::Tableau);
        for n in 0..game.spec().zones.len() {
            let zone = ZoneId(n as u16);
            let area = board.slot(zone).expect("all 20 piles fit");
            let point = vec2(area.x + area.w * 0.5, area.y + 2.);
            assert_eq!(board.hit(&game, point).unwrap().zone, zone);
            if cols.contains(&zone) {
                let top = board.card_rects(&game, zone)[3];
                let hit = board
                    .hit(&game, vec2(top.x + top.w * 0.5, top.y + 2.))
                    .unwrap();
                assert_eq!(hit, Hit { zone, index: 3 });
            }
        }
    }

    #[test]
    fn klondike_zones_land_on_the_legacy_rectangles() {
        let layout = BoardLayout::KLONDIKE;
        let mut legacy = Game::with_draw_profile(5, DrawProfile::One);
        let mut game = generic("klondike-draw1", 5);
        // Reach a position with hidden cards, a waste and moved cards on both engines.
        for _ in 0..3 {
            legacy.apply(Move::Draw).unwrap();
            game.apply(Action::Draw).unwrap();
        }
        let board = GenericBoard::new(&game, layout);
        let spec = game.spec();
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        assert_rect(
            board.slot(stock).unwrap(),
            layout.slot(Zone::Stock).unwrap(),
        );
        let waste = spec.first_of(ZoneRole::Waste).unwrap();
        assert_rect(
            board.slot(waste).unwrap(),
            layout.slot(Zone::Waste).unwrap(),
        );
        for (i, id) in spec.zones_of(ZoneRole::Foundation).into_iter().enumerate() {
            let suit = Suit::ALL[i];
            assert_rect(
                board.slot(id).unwrap(),
                layout.slot(Zone::Foundation(suit)).unwrap(),
            );
        }
        for (c, id) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
            let want = layout.column(&legacy, c);
            let got = board.card_rects(&game, id);
            assert_eq!(got.len(), want.len());
            for (a, b) in got.iter().zip(&want) {
                assert_rect(*a, *b);
            }
        }
    }

    #[test]
    fn freecell_zones_land_on_the_legacy_rectangles() {
        let layout = BoardLayout::FREECELL;
        let legacy = crate::freecell_game::FreecellGame::new(7);
        let game = generic("freecell", 7);
        let board = GenericBoard::new(&game, layout);
        let spec = game.spec();
        for (i, id) in spec.zones_of(ZoneRole::Cell).into_iter().enumerate() {
            assert_rect(board.slot(id).unwrap(), layout.slot(Zone::Cell(i)).unwrap());
        }
        for (c, id) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
            let want = layout.column(&legacy, c);
            let got = board.card_rects(&game, id);
            assert_eq!(got.len(), want.len());
            for (a, b) in got.iter().zip(&want) {
                assert_rect(*a, *b);
            }
        }
    }

    #[test]
    fn hits_find_the_topmost_card_or_the_empty_slot() {
        let game = generic("klondike-draw1", 5);
        let board = GenericBoard::new(&game, BoardLayout::KLONDIKE);
        let tableau = game.spec().zones_of(ZoneRole::Tableau);
        for &id in &tableau {
            for (index, rect) in board.card_rects(&game, id).iter().enumerate() {
                let hit = board.hit(&game, vec2(rect.x + 3., rect.y + 2.)).unwrap();
                assert_eq!(hit, Hit { zone: id, index });
            }
        }
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        let slot = board.slot(stock).unwrap();
        let hit = board.hit(&game, vec2(slot.x + 5., slot.y + 5.)).unwrap();
        assert_eq!(hit.zone, stock);
        assert_eq!(board.hit(&game, vec2(-50., -50.)), None);
    }

    #[test]
    fn zones_without_a_place_in_the_layout_have_no_rectangle() {
        let game = generic("pyramid-single-pass", 1);
        let board = GenericBoard::new(&game, BoardLayout::KLONDIKE);
        let removed = game.spec().first_of(ZoneRole::Discard).unwrap();
        assert!(board.slot(removed).is_none());
        assert!(board.card_rects(&game, removed).is_empty());
    }
}
