//! Geometry and hit testing for any shared-engine game, from its zones alone.
//!
//! Zones map onto the existing [`BoardLayout`] metrics by role, so a generic
//! Klondike or FreeCell table lands on exactly the rectangles the per-game
//! tables use today. Nothing here knows a game's rules.

use crate::board::{BoardLayout, TableauView, Zone};
use crate::desktop;
use crate::dial::{self, Dial};
use macroquad::prelude::{Rect, Vec2};
use solgame_core::engine::{
    registry::{BoardProfile, DesktopProfile, Grid, Strip},
    EmptyAccepts, Layout, RuleGame, ZoneId, ZoneRole,
};

/// What a point on the table is over: a zone and the card index within it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub zone: ZoneId,
    pub index: usize,
}

/// Where a spec-only game puts its zones: one rectangle per zone, from the
/// `grid` hints in the spec. Games that fit the shared `BoardLayout` do not use it.
struct Free {
    slots: Vec<Rect>,
    /// Drawing order; the last zone drawn is the first one hit.
    order: Vec<ZoneId>,
    /// Offset between fanned cards, face down and face up.
    step: (f32, f32),
    /// Fan every pile, not only `FanDown` zones (Clock shows its turned cards).
    fan_all: bool,
    /// Maximum height of a fan in a row facing another row.
    fan_height: Option<f32>,
    cell_fan_height: Option<f32>,
    /// Turned piles that fan along their own axis (Clock).
    dial: Option<Dial>,
}

const CARD: (f32, f32) = (86., 108.);
/// First board row below the toolbar.
const TABLE_TOP: f32 = 76.;

fn free_layout(game: &RuleGame, profile: DesktopProfile) -> Option<Free> {
    let BoardProfile::Grid(grid) = profile.board else {
        return None;
    };
    let spec = game.spec();
    let place = |f: &dyn Fn(usize, ZoneRole, (u8, u8)) -> (f32, f32)| -> Vec<Rect> {
        spec.zones
            .iter()
            .enumerate()
            .map(|(i, z)| {
                let (x, y) = f(i, z.role, z.grid);
                Rect::new(x, y, CARD.0, CARD.1)
            })
            .collect()
    };
    let order: Vec<ZoneId> = (0..spec.zones.len()).map(|i| ZoneId(i as u16)).collect();
    let fan_all = profile.fan_all;
    let dial = matches!(grid, Grid::Dial).then(|| {
        let (x, width) = crate::board::visible_span();
        let bottom = crate::board::TABLEAU_BOTTOM + crate::board::extra_height();
        Dial::fit(
            Rect::new(x, TABLE_TOP, width, bottom - TABLE_TOP),
            crate::card_spacing::factor(),
        )
    });
    let (slots, step) = match grid {
        Grid::CentralTarget => (
            place(&|_, role, (column, row)| {
                let column = f32::from(column);
                if role == ZoneRole::Foundation {
                    (457., 319.)
                } else if row == 1 {
                    (57. + column * 100., 131.)
                } else {
                    (107. + column * 100., 452.)
                }
            }),
            (0., 24.),
        ),
        Grid::Fans(width) => (
            place(&|_, role, (column, row)| {
                let x = f32::from(column);
                match role {
                    ZoneRole::Stock => (107., 96.),
                    ZoneRole::Foundation => (307. + x * 100., 96.),
                    _ => {
                        let left = 507. - f32::from(width) * 50.;
                        (left + x * 100., 222. + f32::from(row) * 204.)
                    }
                }
            }),
            (0., 22.),
        ),
        Grid::ReserveRows => (
            place(&|_, role, (column, row)| {
                let x = f32::from(column);
                match role {
                    ZoneRole::Reserve => (107. + x * 100., 104. + f32::from(row) * 114.),
                    ZoneRole::Foundation => (606. + x * 97., 347.),
                    _ => (24. + x * 97., 347.),
                }
            }),
            (0., 22.),
        ),
        Grid::PyramidWithSides => (
            place(&|_, role, (column, row)| {
                let (x, y) = (f32::from(column), f32::from(row));
                match role {
                    ZoneRole::Pyramid => (33. + x * 38., 98. + (y - 1.) * 50.),
                    ZoneRole::Tableau => (599. + x * 101., 116. + y * 225.),
                    _ => (261., 522.),
                }
            }),
            (0., 22.),
        ),
        Grid::ReserveStrip => (
            place(&|_, role, (column, _)| {
                let x = f32::from(column);
                match role {
                    ZoneRole::Reserve => (291. + x * 110., 91.),
                    ZoneRole::Discard => (840., 91.),
                    _ => (75. + x * 109., 234.),
                }
            }),
            (0., 22.),
        ),
        Grid::FourByThirteen => (
            spec.zones
                .iter()
                .map(|zone| {
                    let (column, row) = zone.grid;
                    Rect::new(
                        33. + f32::from(column) * 72.,
                        103. + f32::from(row) * 103.,
                        66.,
                        84.,
                    )
                })
                .collect(),
            (0., 0.),
        ),
        Grid::ReserveAndHomes => (
            place(&|_, role, (column, _)| {
                let x = f32::from(column);
                match role {
                    ZoneRole::Stock => (138., 142.),
                    ZoneRole::Reserve => (252., 142.),
                    ZoneRole::Foundation => (438. + x * 106., 142.),
                    _ => (298. + x * 106., 325.),
                }
            }),
            (0., 22.),
        ),
        Grid::StockLattice { .. } => {
            let columns = spec.zones.iter().map(|z| z.grid.0).max().unwrap_or(0);
            let width = f32::from(columns) * 100. + CARD.0;
            let left = if 57. + width > 1000. {
                ((1000. - width) * 0.5).max(0.)
            } else {
                57.
            };
            let pitch = if columns == 0 {
                100.
            } else {
                100_f32.min((1000. - left - CARD.0) / f32::from(columns))
            };
            (
                place(&|_, _, (column, row)| {
                    (
                        left + f32::from(column) * pitch,
                        84. + f32::from(row) * 132.,
                    )
                }),
                (0., 22.),
            )
        }
        Grid::LayeredCells => (
            place(&|_, role, (column, _)| {
                let x = f32::from(column);
                match role {
                    ZoneRole::Foundation => (107. + x * 100., 84.),
                    ZoneRole::Cell => (207. + x * 100., 208.),
                    _ => (107. + x * 100., 363.),
                }
            }),
            (0., 22.),
        ),
        Grid::ThreeByThree => (
            place(&|_, role, (column, row)| {
                let (column, row) = (f32::from(column), f32::from(row));
                match role {
                    ZoneRole::Tableau => (378. + column * 106., 130. + row * 128.),
                    ZoneRole::Stock => (233., 130.),
                    _ => (233., 258.),
                }
            }),
            (0., 0.),
        ),
        Grid::FiveByFive => (
            place(&|_, role, (column, row)| {
                let (column, row) = (f32::from(column), f32::from(row));
                if role == ZoneRole::Tableau {
                    (207. + column * 106., 86. + row * 109.)
                } else {
                    (787., 86. + row * 124.)
                }
            }),
            (0., 0.),
        ),
        Grid::FiveAcross => (
            place(&|_, _, (column, row)| {
                (217. + f32::from(column) * 120., 96. + f32::from(row) * 128.)
            }),
            (0., 22.),
        ),
        Grid::ReserveColumns => (
            place(&|_, _, (c, r)| (130. + f32::from(c) * 105., 108. + f32::from(r) * 190.)),
            (12., 28.),
        ),
        Grid::PackedRows => (
            place(&|i, _, _| (20. + (i % 13) as f32 * 72., 108. + (i / 13) as f32 * 125.)),
            (0., 0.),
        ),
        Grid::Dial => (
            dial.iter()
                .flat_map(|dial| dial.spokes.iter().map(|spoke| spoke.top))
                .collect(),
            (0., 0.),
        ),
        Grid::Peaks => (
            place(&|_, role, (c, r)| match role {
                ZoneRole::Stock | ZoneRole::Waste => (45. + f32::from(c) * 53., 480.),
                _ => (45. + f32::from(c) * 43., 108. + f32::from(r - 1) * 54.),
            }),
            (0., 0.),
        ),
    };
    Some(Free {
        slots,
        order,
        step,
        fan_all,
        dial,
        cell_fan_height: matches!(grid, Grid::LayeredCells).then_some(145.),
        fan_height: match grid {
            Grid::Fans(_) => Some(190.),
            Grid::StockLattice { fan_height } => Some(f32::from(fan_height)),
            _ => None,
        },
    })
}

pub struct GenericBoard {
    free: Option<Free>,
    profile: DesktopProfile,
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
    /// Games that place their own zones (Canfield, Accordion, Clock, TriPeaks) ignore `layout`.
    /// The board of any registered game: spec-only games place their own zones.
    pub fn for_game(game: &RuleGame) -> Self {
        Self::new(game, Self::layout_for_game(game))
    }

    /// Resolve the shared layout for the desktop and headless geometry alike.
    pub fn layout_for_game(game: &RuleGame) -> BoardLayout {
        match desktop::profile(game.spec()).board {
            BoardProfile::Columns(Strip::FourDiscard) => BoardLayout::ACES_UP,
            BoardProfile::Columns(Strip::TenDiscard) => BoardLayout::THIRTEENS,
            BoardProfile::Columns(Strip::Cells) => BoardLayout::FREECELL,
            BoardProfile::Columns(Strip::TwoCellsSeven) => BoardLayout::TWO_CELLS_SEVEN,
            BoardProfile::Columns(Strip::ThirteenHomes) => BoardLayout::BAKERS_DOZEN,
            BoardProfile::Columns(Strip::PairingColumns { columns, refill }) => {
                BoardLayout::pairing_columns(columns, refill)
            }
            BoardProfile::Columns(Strip::WideStock(columns)) => BoardLayout::wide_stock(columns),
            BoardProfile::Columns(Strip::TwelveStock) => BoardLayout::TRUSTY_TWELVE,
            BoardProfile::Columns(Strip::TwelveDiscard) => BoardLayout::FOURTEEN_OUT,
            BoardProfile::Columns(Strip::SevenDiscard) => BoardLayout::LINKS,
            BoardProfile::Columns(Strip::SingleTarget) => BoardLayout::ROBERT,
            BoardProfile::Columns(Strip::SevenWaste) => BoardLayout::GOLF_RUSH,
            BoardProfile::Columns(Strip::SevenNumbered) => BoardLayout::SCORPION,
            BoardProfile::Columns(Strip::EightMultiWaste) => BoardLayout::BRISTOL,
            BoardProfile::Columns(Strip::TenNumbered) => BoardLayout::FORTRESS,
            BoardProfile::Columns(Strip::CastleHomes(columns)) => {
                BoardLayout::open_castle(columns, false)
            }
            BoardProfile::Columns(Strip::CastleCell) => BoardLayout::open_castle(8, true),
            BoardProfile::Columns(Strip::TenSuited) => BoardLayout::WESTCLIFF,
            BoardProfile::Columns(Strip::EightCompact) => BoardLayout::FORTY_AND_EIGHT,
            BoardProfile::Columns(Strip::TenReserve) => BoardLayout::BATSFORD,
            BoardProfile::Columns(Strip::NineNumbered) => BoardLayout::CORNER_SUITE,
            BoardProfile::Columns(Strip::NineCompact) => BoardLayout::DOUBLE_KLONDIKE,
            BoardProfile::Columns(Strip::SevenSuited) => BoardLayout::KLONDIKE,
            BoardProfile::Columns(Strip::SixSuited) => BoardLayout::SIX_SUITED,
            BoardProfile::Columns(Strip::SevenRuns) => BoardLayout::SPIDERETTE_RUNS,
            _ if game.spec().first_of(ZoneRole::Cell).is_some() => BoardLayout::STOCK_WITH_CELLS,
            _ => BoardLayout::FORTY_THIEVES,
        }
    }

    /// Zones in the order they are drawn, so later ones overlap earlier ones.
    pub fn draw_order(&self, game: &RuleGame) -> Vec<ZoneId> {
        match &self.free {
            Some(free) => free.order.clone(),
            None => (0..game.spec().zones.len())
                .map(|i| ZoneId(i as u16))
                .collect(),
        }
    }

    /// Whether this game places its zones itself instead of using a shared layout.
    pub fn places_own_zones(&self) -> bool {
        self.free.is_some()
    }

    /// Whether a zone's cards spread out so that each one shows a band.
    pub fn fanned(&self, game: &RuleGame, zone: ZoneId) -> bool {
        let spec = &game.spec().zones[zone.index()];
        match &self.free {
            Some(free) => free.fan_all || spec.layout == solgame_core::engine::Layout::FanDown,
            None => spec.role == ZoneRole::Tableau,
        }
    }

    /// Whether an empty pile is worth drawing as an outline.
    pub fn shows_empty(&self, game: &RuleGame, zone: ZoneId) -> bool {
        let spec = &game.spec().zones[zone.index()];
        self.free.is_none()
            || matches!(
                spec.role,
                ZoneRole::Stock | ZoneRole::Waste | ZoneRole::Foundation | ZoneRole::Reserve
            )
            || (spec.role == ZoneRole::Cell
                && matches!(
                    self.profile.board,
                    BoardProfile::Grid(Grid::StockLattice { .. })
                ))
            || (spec.role == ZoneRole::Discard && game.spec().group_rule().is_some())
            || (spec.role == ZoneRole::Tableau
                && spec.layout == Layout::Pile
                && game.spec().rules.iter().any(|rule| {
                    rule.to == ZoneRole::Tableau
                        && spec.empty_override.unwrap_or(rule.empty) != EmptyAccepts::None
                }))
            || spec.layout == solgame_core::engine::Layout::FanDown
            || game
                .spec()
                .compaction
                .is_some_and(|rule| rule.to == spec.role)
            || (game.spec().gap_redeals().is_some() && spec.role == ZoneRole::Tableau)
            || self.free.as_ref().is_some_and(|free| free.fan_all)
    }

    pub fn new(game: &RuleGame, layout: BoardLayout) -> Self {
        let spec = game.spec();
        let tableau = spec.zones_of(ZoneRole::Tableau);
        let foundations = spec.zones_of(ZoneRole::Foundation);
        // A suit names a slot only when it uniquely identifies a foundation.
        // Multi-deck games with two fixed homes per suit need numbered slots.
        let numbered_foundations = foundations.iter().enumerate().any(|(i, &id)| {
            spec.zones[id.index()].fixed_suit.is_some_and(|suit| {
                foundations[..i]
                    .iter()
                    .any(|other| spec.zones[other.index()].fixed_suit == Some(suit))
            })
        });
        let wastes = spec.zones_of(ZoneRole::Waste);
        let cells = spec.zones_of(ZoneRole::Cell);
        let zones = spec
            .zones
            .iter()
            .enumerate()
            .map(|(i, z)| {
                let id = ZoneId(i as u16);
                match z.role {
                    ZoneRole::Stock => Some(Zone::Stock),
                    ZoneRole::Waste if wastes.len() > 1 => {
                        wastes.iter().position(|&w| w == id).map(Zone::WastePile)
                    }
                    ZoneRole::Waste => Some(Zone::Waste),
                    ZoneRole::Discard => Some(Zone::Discard),
                    ZoneRole::Reserve => Some(Zone::Reserve),
                    ZoneRole::Foundation => {
                        if let Some(suit) = z.fixed_suit.filter(|_| !numbered_foundations) {
                            Some(Zone::Foundation(suit))
                        } else {
                            foundations
                                .iter()
                                .position(|&slot| slot == id)
                                .map(Zone::FoundationPile)
                        }
                    }
                    ZoneRole::Tableau => tableau.iter().position(|&t| t == id).map(Zone::Column),
                    ZoneRole::Cell => cells.iter().position(|&c| c == id).map(Zone::Cell),
                    _ => None,
                }
                .filter(|zone| layout.slot(*zone).is_some())
            })
            .collect();
        let profile = desktop::profile(spec);
        Self {
            profile,
            free: crate::pyramid_board::layout(spec)
                .map(|(slots, order)| Free {
                    slots,
                    order,
                    step: (0., 0.),
                    fan_all: false,
                    fan_height: None,
                    cell_fan_height: None,
                    dial: None,
                })
                .or_else(|| free_layout(game, profile)),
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
        if let Some(free) = &self.free {
            return free.slots.get(zone.index()).copied();
        }
        self.layout.slot((*self.zones.get(zone.index())?)?)
    }

    /// Whether card sizes follow the room on the table instead of being fixed.
    pub fn cards_fill_table(&self, game: &RuleGame) -> bool {
        self.whole_faces() || crate::pyramid_board::layout(game.spec()).is_some()
    }

    /// How far the zone's cards are turned, in radians clockwise, each around
    /// the centre of its rectangle. Zero on every table but Clock's ring.
    pub fn angle(&self, zone: ZoneId) -> f32 {
        self.free
            .as_ref()
            .and_then(|free| free.dial.as_ref()?.spokes.get(zone.index()))
            .map_or(0., |spoke| spoke.angle)
    }

    /// Whether covered face-up cards show the edge of a normal face instead of
    /// a label strip: a turned pile has no upright strip to put a label on.
    pub fn whole_faces(&self) -> bool {
        self.free.as_ref().is_some_and(|free| free.dial.is_some())
    }

    /// One rectangle per card of the zone, bottom to top. Non-tableau piles stack
    /// every card on the slot.
    pub fn card_rects(&self, game: &RuleGame, zone: ZoneId) -> Vec<Rect> {
        if let Some(free) = &self.free {
            let base = free.slots[zone.index()];
            let cards = game.zone(zone);
            if let Some(dial) = &free.dial {
                return dial.cards(zone.index(), cards.iter().map(|card| card.face_up));
            }
            let steps: Vec<f32> = if self.fanned(game, zone) {
                cards
                    .iter()
                    .map(|card| {
                        (if card.face_up {
                            free.step.1
                        } else {
                            free.step.0
                        }) * crate::card_spacing::factor()
                    })
                    .collect()
            } else {
                vec![0.; cards.len()]
            };
            // Squeeze a long fan before the next row or the board bottom.
            let spread: f32 = steps.iter().rev().skip(1).sum();
            let mut room = crate::board::TABLEAU_BOTTOM - base.y - base.h;
            let fan_height = if game.spec().zones[zone.index()].role == ZoneRole::Cell {
                free.cell_fan_height.or(free.fan_height)
            } else {
                free.fan_height
            };
            if let Some(height) = fan_height {
                room = room.min(height - base.h);
            }
            let scale = if spread > room && spread > 0. {
                room.max(0.) / spread
            } else {
                1.
            };
            let mut y = 0.;
            return steps
                .iter()
                .map(|step| {
                    let rect = Rect::new(base.x, base.y + y, base.w, base.h);
                    y += step * scale;
                    rect
                })
                .collect();
        }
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
        let allows_input = |zone: ZoneId| {
            desktop::accepts(
                self.profile.focus,
                game.spec(),
                game.spec().zones[zone.index()].role,
            )
        };
        if let Some(free) = &self.free {
            // Cards first, then the outlines of visible empty piles; hidden
            // empty piles must never cover a card that overlaps their slot.
            for &zone in free.order.iter().rev().filter(|&&zone| allows_input(zone)) {
                let rects = self.card_rects(game, zone);
                let angle = self.angle(zone);
                let covers = |r: &Rect| r.contains(dial::turn(point, r.center(), -angle));
                if let Some(index) = rects.iter().rposition(covers) {
                    return Some(Hit { zone, index });
                }
            }
            return free
                .order
                .iter()
                .rev()
                .copied()
                .find(|&zone| {
                    allows_input(zone)
                        && game.zone(zone).is_empty()
                        && self.shows_empty(game, zone)
                        && {
                            let slot = free.slots[zone.index()];
                            slot.contains(dial::turn(point, slot.center(), -self.angle(zone)))
                        }
                })
                .map(|zone| Hit { zone, index: 0 });
        }
        let columns = Columns {
            game,
            ids: &self.tableau,
        };
        if let Some((column, index)) = self.layout.hit_tableau(&columns, point) {
            let zone = self.tableau[column];
            if allows_input(zone) {
                return Some(Hit { zone, index });
            }
        }
        let zone = (0..self.zones.len())
            .map(|i| ZoneId(i as u16))
            .find(|&z| allows_input(z) && self.slot(z).is_some_and(|r| r.contains(point)))?;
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
    fn golf_lands_on_the_geometry_the_native_golf_table_used() {
        let game = generic("golf-non-wrapping", 11);
        let board = GenericBoard::for_game(&game);
        let native = BoardLayout::KLONDIKE;
        let spec = game.spec();
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        let waste = spec.first_of(ZoneRole::Waste).unwrap();
        assert_rect(
            board.slot(stock).unwrap(),
            native.slot(Zone::Stock).unwrap(),
        );
        assert_rect(
            board.slot(waste).unwrap(),
            native.slot(Zone::Waste).unwrap(),
        );
        let old = crate::golf_game::GolfGame::new(11, solgame_core::golf::Profile::NonWrapping);
        for (column, zone) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
            let rects = board.card_rects(&game, zone);
            let expected = native.column(&old, column);
            assert_eq!(rects.len(), expected.len(), "column {column}");
            for (got, want) in rects.into_iter().zip(expected) {
                assert_rect(got, want);
            }
        }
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
    fn hidden_empty_piles_never_take_clicks_from_cards_they_overlap() {
        use solgame_core::engine::Game as _;
        let mut game = generic("accordion", 2);
        let action = game
            .legal_actions()
            .into_iter()
            .next()
            .expect("a fresh Accordion deal has a fold");
        let Action::Move { from, .. } = action else {
            panic!("folds are moves")
        };
        game.apply(action).unwrap();
        let board = GenericBoard::for_game(&game);
        assert!(game.zone(from).is_empty());
        // The strip where the emptied pile's slot overlaps the pile before it.
        let before = ZoneId(from.0 - 1);
        let left = board.slot(before).unwrap();
        let point = vec2(left.right() - 2., left.center().y);
        assert!(board.slot(from).unwrap().contains(point));
        let hit = board.hit(&game, point).unwrap();
        assert!(!game.zone(before).is_empty());
        assert_eq!(hit.zone, before);
    }

    #[test]
    fn spec_only_games_place_every_zone_on_the_board_and_hit_their_top_cards() {
        for id in ["canfield", "accordion", "clock", "tripeaks-non-wrapping"] {
            let game = generic(id, 9);
            let board = GenericBoard::for_game(&game);
            for (i, zone) in game.spec().zones.iter().enumerate() {
                let id = ZoneId(i as u16);
                let slot = board.slot(id).unwrap();
                assert!(slot.x >= 0. && slot.right() <= 1000. && slot.bottom() <= 670.);
                // Peaks above the bottom row are partly covered; their tops still show.
                let covered = !zone.blocked_by.is_empty();
                if let (Some(top), false) = (board.card_rects(&game, id).last(), covered) {
                    let hit = board.hit(&game, top.center()).unwrap();
                    assert_eq!(
                        hit.zone,
                        id,
                        "{} zone {}",
                        game.spec().id.as_str(),
                        zone.name
                    );
                }
            }
        }
    }

    #[test]
    fn clock_hits_the_turned_card_and_not_the_empty_corners_of_its_box() {
        let mut game = generic("clock", 9);
        for _ in 0..12 {
            let action = game.legal_actions()[0];
            game.apply(action).unwrap();
        }
        for (span, extra) in [((0., 1000.), 0.), ((0., 1000.), 156.), ((-312., 1624.), 0.)] {
            crate::board::set_visible_span(span.0, span.1);
            crate::board::set_extra_height(extra);
            let board = GenericBoard::for_game(&game);
            for i in 0..13 {
                let zone = ZoneId(i);
                let angle = board.angle(zone);
                let rects = board.card_rects(&game, zone);
                assert_eq!(rects.len(), game.zone(zone).len());
                let hit = |p| board.hit(&game, p);
                for (index, rect) in rects.iter().enumerate() {
                    // The middle of the edge that sticks out from under the next card.
                    let point = match rects.get(index + 1) {
                        Some(next) => {
                            let out = (rect.center() - next.center()).normalize();
                            rect.center() + out * (rect.h / 2. - 2.)
                        }
                        None => rect.center(),
                    };
                    assert_eq!(hit(point), Some(Hit { zone, index }));
                }
                let top = *rects.last().unwrap();
                if angle.abs() > 0.1 && angle.abs() < 1.5 {
                    let b = dial::bounds(top, angle);
                    let corners = [b.point(), Vec2::new(b.right(), b.y)];
                    assert!(corners
                        .into_iter()
                        .any(|c| hit(c + Vec2::new(0., 1.)).is_none()));
                }
            }
        }
        crate::board::set_visible_span(0., 1000.);
        crate::board::set_extra_height(0.);
        assert!(!GenericBoard::for_game(&generic("accordion", 9)).whole_faces());
    }

    #[test]
    fn five_klondike_variants_place_all_their_zones() {
        for (key, columns) in [
            ("thumb-and-pouch", 7),
            ("blind-alleys", 6),
            ("eastcliff", 7),
            ("big-harp", 10),
            ("aunt-mary", 6),
        ] {
            let game = generic(key, 17);
            let board = GenericBoard::for_game(&game);
            assert_eq!(
                game.spec().zones_of(ZoneRole::Tableau).len(),
                columns,
                "{key}"
            );
            for i in 0..game.spec().zones.len() {
                let zone = ZoneId(i as u16);
                let slot = board.slot(zone).expect("every pile has a slot");
                assert!(slot.x >= 0. && slot.right() <= 1000., "{key} slot {i}");
                let rects = board.card_rects(&game, zone);
                let point = rects.last().copied().unwrap_or(slot).center();
                assert_eq!(
                    board.hit(&game, point).unwrap().zone,
                    zone,
                    "{key} slot {i}"
                );
            }
        }
    }

    #[test]
    fn new_spider_games_place_visible_tableau_stock_and_homes() {
        for key in [
            "black-widow",
            "tarantula",
            "relaxed-spider",
            "will-o-the-wisp",
            "grounds-for-a-divorce",
        ] {
            let game = generic(key, 17);
            let board = GenericBoard::for_game(&game);
            for (i, _) in game.spec().zones.iter().enumerate() {
                let zone = ZoneId(i as u16);
                let slot = board.slot(zone).expect("every pile has a slot");
                assert!(slot.x >= 0. && slot.right() <= 1000., "{key} slot {i}");
                let rects = board.card_rects(&game, zone);
                let point = rects.last().copied().unwrap_or(slot).center();
                assert_eq!(
                    board.hit(&game, point).unwrap().zone,
                    zone,
                    "{key} slot {i}"
                );
            }
        }
    }

    #[test]
    fn castle_tableau_homes_and_cell_fit_and_hit_at_both_widths() {
        for (left, width) in [(0., 1000.), (-200., 1400.)] {
            crate::board::set_visible_span(left, width);
            for key in [
                "beleaguered-castle",
                "citadel",
                "chessboard",
                "castles-in-spain",
                "stronghold",
            ] {
                let game = generic(key, 17);
                let board = GenericBoard::for_game(&game);
                for i in 0..game.spec().zones.len() {
                    let zone = ZoneId(i as u16);
                    let slot = board.slot(zone).expect("every pile has a slot");
                    assert!(
                        slot.x >= left && slot.right() <= left + width,
                        "{key} slot {i}"
                    );
                    let rects = board.card_rects(&game, zone);
                    let point = rects.last().copied().unwrap_or(slot).center();
                    assert_eq!(
                        board.hit(&game, point).unwrap().zone,
                        zone,
                        "{key} slot {i}"
                    );
                }
            }
        }
        crate::board::set_visible_span(0., 1000.);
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
        let game = generic("aces-up", 1);
        let board = GenericBoard::new(&game, BoardLayout::KLONDIKE);
        let removed = game.spec().first_of(ZoneRole::Discard).unwrap();
        assert!(board.slot(removed).is_none());
        assert!(board.card_rects(&game, removed).is_empty());
    }
}
