//! Geometry and hit testing for any shared-engine game, from its zones alone.
//!
//! Zones map onto the existing [`BoardLayout`] metrics by role, so a generic
//! Klondike or FreeCell table lands on exactly the rectangles the per-game
//! tables use today. Nothing here knows a game's rules.

use crate::board::{BoardLayout, TableauView, Zone};
use crate::clock_board;
use crate::crescent;
use crate::desktop;
use crate::dial::{self, Dial};
use crate::geometry::{Rect, Vec2};
use crate::large_board;
use crate::table_motion::SweptRun;
use solgame_core::engine::{
    registry::{BoardProfile, DesktopProfile, Grid, Strip},
    DealRowWidth, EmptyAccepts, GameSpec, Layout, RuleGame, ZoneId, ZoneRole, ZoneSpec,
};
use solgame_core::Card;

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
    /// How far down each pile may reach on a three- or four-deck table, which
    /// has sized itself to the window already.
    floors: Option<Vec<f32>>,
}

const CARD: (f32, f32) = (86., 108.);
/// First board row below the toolbar.
const TABLE_TOP: f32 = 76.;

/// Single cards in even rows, with the pile for removed cards to the right. A short
/// last row lies in the middle.
fn even_rows(spec: &GameSpec, area: Rect) -> Vec<Rect> {
    const GAP: f32 = 1.1;
    let cards = || {
        let zones = spec.zones.iter();
        zones.filter(|zone| zone.role == ZoneRole::Tableau)
    };
    let columns = f32::from(cards().map(|zone| zone.grid.0).max().unwrap_or(0) + 1);
    let last = cards().map(|zone| zone.grid.1).max().unwrap_or(0);
    let rows = f32::from(last + 1);
    let in_last = cards().filter(|zone| zone.grid.1 == last).count() as f32;
    let shape = CARD.1 / CARD.0;
    // The other piles are a little further away than a neighbour. The worth of a
    // hand is written at the end of its row and below its column.
    let (aside, below) = if spec.hands.is_some() {
        (1.15, 24.)
    } else {
        (0.3, 0.)
    };
    let area = Rect::new(area.x, area.y, area.w, area.h - below);
    let outer = f32::from(spec.zones.iter().map(|zone| zone.grid.0).max().unwrap_or(0));
    let across = if outer < columns {
        outer * GAP + 1.
    } else {
        outer * GAP + aside + 1.
    };
    let down = (rows - 1.) * GAP + 1.;
    let width = (area.w / across)
        .min(area.h / (down * shape))
        .min(MAX_CARD_WIDTH);
    let height = width * shape;
    let left = area.x + (area.w - across * width) / 2.;
    let top = area.y + (area.h - down * height) * 0.4;
    let slot = |zone: &ZoneSpec| {
        let (column, row) = zone.grid;
        let mut x = f32::from(column) * GAP;
        if zone.role != ZoneRole::Tableau {
            x += aside;
        } else if row == last && spec.compaction.is_none() {
            x += (columns - in_last) * GAP / 2.;
        }
        let y = f32::from(row) * GAP;
        Rect::new(left + x * width, top + y * height, width, height)
    };
    spec.zones.iter().map(slot).collect()
}

/// Move narrower rows to the middle of the table (#1149, #1224): each row of cells,
/// foundations and reserves above the columns by itself, and the columns together
/// with everything below their first row, so that they stay in line. Rows with a
/// stock, a waste or a discard keep their places, and so do reserves in several
/// rows, and columns that stand to the right, under the foundations beside a stock.
fn centre_rows(spec: &GameSpec, slots: &mut [Rect]) {
    let columns = spec.zones.iter().filter(|z| z.role == ZoneRole::Tableau);
    let Some(first) = columns.map(|zone| zone.grid.1).min() else {
        return;
    };
    // The columns and everything below their first row count as one row.
    let row_of = |zone: &ZoneSpec| zone.grid.1.min(first);
    let middle = |wanted: &dyn Fn(&ZoneSpec) -> bool| {
        let piles = slots.iter().zip(&spec.zones);
        let piles = piles.filter(|(_, zone)| wanted(zone));
        let all = piles
            .map(|(slot, _)| *slot)
            .reduce(|a, b| a.combine_with(b));
        all.map(|all| all.center().x)
    };
    let holds = |row, roles: &[ZoneRole]| {
        let mut zones = spec.zones.iter();
        zones.any(|zone| row_of(zone) == row && roles.contains(&zone.role))
    };
    let supply = [ZoneRole::Stock, ZoneRole::Waste, ZoneRole::Discard];
    let Some(table) = middle(&|_| true) else {
        return;
    };
    // Each column has a pile of its own above it (Flipper).
    let tied = spec.zones.iter().any(|zone| {
        let mut covers = zone.blocked_by.iter();
        zone.role == ZoneRole::Tableau
            && covers.any(|cover| spec.zones[cover.index()].role != ZoneRole::Tableau)
    });
    // The rows above stay in line with columns that do not move.
    if tied || holds(first, &supply) {
        return;
    }
    let reserve = |row| holds(row, &[ZoneRole::Reserve]);
    let reserve_rows = (0..first).filter(|&row| reserve(row)).count();
    let shifts: Vec<f32> = (0..=first)
        .map(|row| {
            let shift = middle(&|zone| row_of(zone) == row).map_or(0., |at| table - at);
            let stays = if row == first {
                let columns = middle(&|zone| zone.role == ZoneRole::Tableau);
                shift < 0. || columns.is_some_and(|at| at >= table)
            } else {
                holds(row, &supply) || (reserve_rows > 1 && reserve(row))
            };
            if stays {
                0.
            } else {
                shift
            }
        })
        .collect();
    for (slot, zone) in slots.iter_mut().zip(&spec.zones) {
        slot.x += shifts[usize::from(row_of(zone))];
    }
}

fn free_layout(game: &RuleGame, profile: DesktopProfile) -> Option<Free> {
    let BoardProfile::Grid(grid) = profile.board else {
        return None;
    };
    let spec = game.spec();
    if matches!(
        grid,
        Grid::Large | Grid::Crescent | Grid::ClockFace | Grid::Gallery | Grid::Placed
    ) {
        let (x, width) = crate::board::visible_span();
        let bottom = crate::board::TABLEAU_BOTTOM + crate::board::extra_height();
        let area = Rect::new(x, large_board::TOP, width, bottom - large_board::TOP);
        let piles = match grid {
            Grid::Crescent => crescent::arrange(spec, area),
            Grid::ClockFace => clock_board::arrange(spec, area),
            Grid::Gallery => crate::gallery_board::arrange(spec, area),
            Grid::Placed => crate::placed_board::arrange(spec, area),
            _ => large_board::arrange(spec, area),
        };
        return Some(Free {
            slots: piles.slots,
            order: (0..spec.zones.len()).map(|i| ZoneId(i as u16)).collect(),
            step: (0., 0.),
            fan_all: false,
            fan_height: None,
            cell_fan_height: None,
            dial: None,
            floors: Some(piles.floors),
        });
    }
    if matches!(grid, Grid::Pyramids | Grid::Even) {
        let (x, width) = crate::board::visible_span();
        let bottom = crate::board::TABLEAU_BOTTOM + crate::board::extra_height();
        let area = Rect::new(x + 16., 92., width - 32., bottom - 92. - 8.);
        return Some(Free {
            slots: if grid == Grid::Even {
                even_rows(spec, area)
            } else {
                crate::pyramid_board::arrange(spec, area)
            },
            order: (0..spec.zones.len()).map(|i| ZoneId(i as u16)).collect(),
            step: (0., 0.),
            fan_all: false,
            fan_height: None,
            cell_fan_height: None,
            dial: None,
            floors: None,
        });
    }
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
        Grid::Large
        | Grid::Crescent
        | Grid::ClockFace
        | Grid::Gallery
        | Grid::Placed
        | Grid::Pyramids
        | Grid::Even => return None,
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
            place(&|zone, role, (column, row)| {
                let x = f32::from(column);
                let left = 507. - f32::from(width) * 50.;
                match role {
                    // Over the first of six fans, so that the fans lie in the middle.
                    ZoneRole::Stock if width == 6 => (left, 96.),
                    ZoneRole::Stock => (107., 96.),
                    ZoneRole::Foundation | ZoneRole::Cell | ZoneRole::Discard => {
                        (307. + x * 100., 96.)
                    }
                    // Single cards beside the fans.
                    ZoneRole::Tableau if spec.zones[zone].capacity == Some(1) => {
                        (307. + x * 100., 96.)
                    }
                    _ => (left + x * 100., 222. + f32::from(row) * 204.),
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
        Grid::Layers => {
            let widest = spec
                .zones
                .iter()
                .filter(|zone| zone.role == ZoneRole::Tableau);
            let widest = f32::from(widest.map(|zone| zone.grid.0).max().unwrap_or(0)) / 2. + 1.;
            let left = |places: f32| 500. - places * 44. + 1.;
            let top = widest.max(7.);
            (
                place(&|_, role, (column, row)| {
                    let x = f32::from(column);
                    match role {
                        // Half a place is one step.
                        ZoneRole::Tableau => {
                            (left(widest) + x * 44., 214. + (f32::from(row) - 1.) * 30.)
                        }
                        ZoneRole::Foundation => (left(top) + (top - 4. + x) * 88., 92.),
                        _ => (left(top) + x * 88., 92.),
                    }
                }),
                (0., 24.),
            )
        }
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
        Grid::FourByThirteen => {
            let columns = spec.zones.iter().map(|zone| zone.grid.0 + 1).max();
            // Thirteen cards side by side at full size, or more that are smaller.
            let size = 13. / f32::from(columns.unwrap_or(13).max(13));
            let slot = |zone: &ZoneSpec| {
                let (column, row) = zone.grid;
                Rect::new(
                    33. + f32::from(column) * 72. * size,
                    103. + f32::from(row) * 103. * size,
                    66. * size,
                    84. * size,
                )
            };
            (spec.zones.iter().map(slot).collect(), (0., 0.))
        }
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
            let mut slots = place(&|_, _, (column, row)| {
                (
                    left + f32::from(column) * pitch,
                    84. + f32::from(row) * 132.,
                )
            });
            centre_rows(spec, &mut slots);
            (slots, (0., 22.))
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
                (243. + f32::from(column) * 107., 96. + f32::from(row) * 128.)
            }),
            (0., 22.),
        ),
        Grid::ReserveColumns => {
            // The columns stand in the middle, clear of the reserve at the left.
            let last = |tableau: bool| {
                let zones = spec.zones.iter();
                let zones = zones.filter(|zone| !tableau || zone.role == ZoneRole::Tableau);
                f32::from(zones.map(|zone| zone.grid.0).max().unwrap_or(0))
            };
            let aside = ((last(false) - last(true) - 1.) / 2.).max(0.);
            (
                place(&|_, role, (column, row)| {
                    let mut x = f32::from(column);
                    if role == ZoneRole::Tableau {
                        x += aside;
                    }
                    (130. + x * 105., 108. + f32::from(row) * 190.)
                }),
                (12., 28.),
            )
        }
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
    let mut free = Free {
        slots,
        order,
        step,
        fan_all,
        dial,
        floors: None,
        cell_fan_height: matches!(grid, Grid::LayeredCells).then_some(145.),
        fan_height: match grid {
            Grid::Fans(_) => Some(190.),
            Grid::StockLattice { fan_height } => Some(f32::from(fan_height)),
            _ => None,
        },
    };
    if free.dial.is_none() {
        // Cards that lie across each other keep their pattern when enlarged.
        let fans: Vec<bool> = spec
            .zones
            .iter()
            .map(|zone| fan_all || zone.layout == Layout::FanDown)
            .collect();
        free.fit(
            &fans,
            matches!(grid, Grid::Peaks | Grid::PyramidWithSides | Grid::Layers),
        );
    }
    Some(free)
}

/// Widest card a grid grows to, in board units.
const MAX_CARD_WIDTH: f32 = 100.;
/// How far rows with fans and rows without move apart.
const MAX_FAN_STRETCH: f32 = 1.3;
const MAX_ROW_STRETCH: f32 = 1.25;
/// Face-down cards of a fan show this much when there is room for it.
const HIDDEN_STEP: f32 = 13.;
/// They keep about this much when the open cards need all the room.
const LEAST_HIDDEN_STEP: f32 = 4.;
/// Open cards of a fan with nothing below it show this much, and more on a taller
/// table, when there is room for it.
const OPEN_STEP: f32 = 25.;

impl Free {
    /// The distance between two neighbours in the row that is packed closest.
    fn pitch(&self) -> f32 {
        let slots = self.slots.iter();
        slots
            .flat_map(|a| self.slots.iter().map(move |b| (a, b)))
            .filter(|(a, b)| a.y == b.y && b.x > a.x)
            .map(|(a, b)| b.x - a.x)
            .fold(f32::MAX, f32::min)
    }

    /// Spend the room beyond the nominal board (#800): first on looser fans and
    /// rows, then on larger cards up to a limit. The layout is centred across
    /// the table and otherwise unchanged at nominal size. `fanned` tells which
    /// piles fan.
    fn fit(&mut self, fanned: &[bool], rigid: bool) {
        let fans = fanned.contains(&true);
        use crate::board::{extra_height, visible_span, TABLEAU_BOTTOM};
        let Some(bounds) = self.slots.iter().copied().reduce(|a, b| a.combine_with(b)) else {
            return;
        };
        let (span_x, span) = visible_span();
        let nominal = TABLEAU_BOTTOM - bounds.y;
        let growth = (nominal + extra_height()) / nominal;
        let width = self.slots[0].w;
        let largest = (MAX_CARD_WIDTH / width)
            .min((span - 40.) / bounds.w)
            .max(1.);
        let (cards, rows) = if fans && !rigid {
            let rows = growth.min(MAX_FAN_STRETCH);
            ((growth / rows).min(largest), rows)
        } else {
            let cards = growth.min(largest);
            let rows = if rigid { 1. } else { MAX_ROW_STRETCH };
            (cards, (growth / cards).min(rows))
        };
        let columns = if rigid {
            1.
        } else {
            let pitches = (bounds.w - width) * cards;
            let room = (span - 40. - width * cards) / pitches.max(1.);
            let apart = crate::board::MAX_PITCH * width / self.pitch();
            (span / 1000.).min(apart).min(room).max(1.)
        };
        // Tables without fans do not grow downwards during play, so what is
        // still left goes above them too.
        let top = if fans && !rigid {
            bounds.y
        } else {
            bounds.y + (growth - cards * rows) * nominal * 0.4
        };
        let across = (bounds.w - width) * cards * columns + width * cards;
        let left = span_x + (span - across) / 2.;
        let down = if fans && !rigid {
            self.rows_below_fans(fanned, rows)
        } else {
            self.slots
                .iter()
                .map(|slot| (slot.y - bounds.y) * rows)
                .collect()
        };
        for (slot, down) in self.slots.iter_mut().zip(down) {
            *slot = Rect::new(
                left + (slot.x - bounds.x) * cards * columns,
                top + down * cards,
                slot.w * cards,
                slot.h * cards,
            );
        }
        let down = cards * rows;
        self.step = (self.step.0 * down, self.step.1 * down);
        self.fan_height = self.fan_height.map(|height| height * down);
        self.cell_fan_height = self.cell_fan_height.map(|height| height * down);
    }

    /// How far below the first row each slot lies when the distances that fans
    /// grow into are stretched. Rows of single cards stay close together, which
    /// leaves that room to the columns under them (#1149).
    fn rows_below_fans(&self, fanned: &[bool], stretch: f32) -> Vec<f32> {
        let mut rows: Vec<f32> = self.slots.iter().map(|slot| slot.y).collect();
        rows.sort_by(f32::total_cmp);
        rows.dedup();
        // From each fan down to the pile below it.
        let fans: Vec<(f32, f32)> = self
            .slots
            .iter()
            .zip(fanned)
            .filter(|(_, &fanned)| fanned)
            .filter_map(|(slot, _)| Some((slot.y, self.next_below(slot)?)))
            .collect();
        let mut offsets = vec![0.];
        for (i, pair) in rows.windows(2).enumerate() {
            let grows = fans.iter().any(|fan| fan.0 <= pair[0] && fan.1 >= pair[1]);
            let factor = if grows { stretch } else { 1. };
            offsets.push(offsets[i] + (pair[1] - pair[0]) * factor);
        }
        self.slots
            .iter()
            .map(|slot| offsets[rows.partition_point(|&row| row < slot.y)])
            .collect()
    }

    /// The top of the nearest pile below a slot, in the same column.
    fn next_below(&self, slot: &Rect) -> Option<f32> {
        self.slots
            .iter()
            .filter(|o| o.y > slot.y && o.x < slot.right() && o.right() > slot.x)
            .map(|o| o.y)
            .reduce(f32::min)
    }
}

pub struct GenericBoard {
    free: Option<Free>,
    profile: DesktopProfile,
    layout: BoardLayout,
    /// Board zone of every engine zone, where the layout has a place for it.
    zones: Vec<Option<Zone>>,
    tableau: Vec<ZoneId>,
    /// How the waste shows the cards of the last draw, in games that turn
    /// several stock cards at a time.
    waste_fan: Option<WasteFan>,
    /// The distances between cards that every tableau column keeps, and whether
    /// all columns have room to show the corners of their cards.
    steps: Steps,
    corners: bool,
}

/// How far the next card of a column lies below an open and a face-down one.
#[derive(Clone, Copy)]
struct Steps {
    open: f32,
    back: f32,
}

impl Steps {
    const WIDEST: Self = Self {
        open: f32::MAX,
        back: f32::MAX,
    };

    /// The closest distances of these and a column's cards.
    fn closest(self, cards: &[Rect], faces: impl Iterator<Item = bool>) -> Self {
        cards.windows(2).zip(faces).fold(self, |steps, (pair, up)| {
            let step = pair[1].y - pair[0].y;
            if up {
                Self {
                    open: steps.open.min(step),
                    ..steps
                }
            } else {
                Self {
                    back: steps.back.min(step),
                    ..steps
                }
            }
        })
    }

    fn lay_out(self, cards: &mut [Rect], faces: impl Iterator<Item = bool>) {
        let Some(mut y) = cards.first().map(|card| card.y) else {
            return;
        };
        for (card, up) in cards.iter_mut().zip(faces) {
            card.y = y;
            y += if up { self.open } else { self.back };
        }
    }
}

/// The cards of one draw, laid side by side where the table has room to the
/// right of the waste and otherwise one below the other.
#[derive(Clone, Copy)]
struct WasteFan {
    zone: ZoneId,
    /// Where the first card of the draw lies.
    first: Vec2,
    step: Vec2,
}

impl WasteFan {
    /// Share of a card's width that shows the rank and suit in its corner.
    const ACROSS: f32 = 0.25;
    /// What that corner needs on cards a little narrower than usual.
    const LEAST_ACROSS: f32 = 21.;
    /// Narrow cards have a larger label, which needs this much for a Ten.
    const NARROW_ACROSS: f32 = 30.;
    const DOWN: f32 = 25.;
    /// How far a fan that runs down starts above the waste slot.
    const LIFT: f32 = 19.;
    /// Space kept free towards the neighbouring piles.
    const CLEARANCE: f32 = 3.;

    /// `others` are the slots of all other piles, `right` the edge of the table.
    fn fit(zone: ZoneId, draw: u8, slot: Rect, others: &[Rect], right: f32) -> Self {
        let covered = f32::from(draw.max(2) - 1);
        let across = if slot.w <= crate::board::NARROW_CARD {
            Self::NARROW_ACROSS
        } else {
            (slot.w * Self::ACROSS).max(Self::LEAST_ACROSS)
        };
        let beside = others
            .iter()
            .filter(|o| o.x > slot.x && o.y < slot.bottom() && o.bottom() > slot.y)
            .map(|o| o.x)
            .fold(right, f32::min);
        if slot.right() + across * covered + Self::CLEARANCE <= beside {
            return Self {
                zone,
                first: slot.point(),
                step: Vec2::new(across, 0.),
            };
        }
        let in_line = || {
            others
                .iter()
                .filter(|o| o.x < slot.right() && o.right() > slot.x)
        };
        let above = in_line()
            .filter(|o| o.y < slot.y)
            .map(|o| o.bottom() + Self::CLEARANCE)
            .fold(TABLE_TOP, f32::max);
        let below = in_line()
            .filter(|o| o.y > slot.y)
            .map(|o| o.y - Self::CLEARANCE)
            .fold(
                crate::board::TABLEAU_BOTTOM + crate::board::extra_height(),
                f32::min,
            );
        let top = (slot.y - Self::LIFT).max(above).min(slot.y);
        let step = ((below - slot.h - top) / covered).clamp(0., Self::DOWN);
        Self {
            zone,
            first: Vec2::new(slot.x, top),
            step: Vec2::new(0., step),
        }
    }

    /// Lay the newest draw's cards out from the stacked rectangles.
    fn lay_out(&self, game: &RuleGame, rects: &mut [Rect]) {
        let first = rects.len().saturating_sub(game.waste_fan());
        use cardkit::layout::{CardLayout, Pile};
        let draw = &mut rects[first..];
        let Some(card) = draw.first() else { return };
        let base = cardkit::Rect::new(self.first.x, self.first.y, card.w, card.h);
        if let Some(fan) = Pile::fan(base, (self.step.x, self.step.y), draw.len()) {
            for (rect, (_, at)) in draw.iter_mut().zip(fan.placements()) {
                rect.move_to(Vec2::new(at.x, at.y));
            }
        }
    }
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

/// One column as it stood before a sweep, for the layout's fan spacing.
struct Sweeping {
    column: usize,
    faces: Vec<bool>,
}

impl TableauView for Sweeping {
    fn column_count(&self) -> usize {
        self.column + 1
    }
    fn face_up(&self, column: usize) -> impl ExactSizeIterator<Item = bool> + '_ {
        let faces: &[bool] = if column == self.column {
            &self.faces
        } else {
            &[]
        };
        faces.iter().copied()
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
            BoardProfile::Columns(Strip::EightCells) => BoardLayout::EIGHT_OFF,
            BoardProfile::Columns(Strip::TenCells) => BoardLayout::SEAHAVEN,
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
            BoardProfile::Columns(Strip::CountedRuns(7)) => BoardLayout::SPIDERETTE,
            BoardProfile::Columns(Strip::CountedRuns(_)) => BoardLayout::SPIDER,
            _ if game.spec().first_of(ZoneRole::Cell).is_some() => BoardLayout::STOCK_WITH_CELLS,
            _ => BoardLayout::FORTY_THIEVES,
        }
    }

    /// Whether the board shows a count of completed runs instead of their piles.
    pub fn counts_completed_runs(&self) -> bool {
        matches!(
            self.profile.board,
            BoardProfile::Columns(Strip::CountedRuns(_))
        )
    }

    /// Where each card of a swept run lay on its column, bottom to top.
    pub fn swept_rects(&self, run: &SweptRun) -> Vec<(Card, Rect)> {
        let Some(column) = self.tableau.iter().position(|&zone| zone == run.from) else {
            return Vec::new();
        };
        let faces: Vec<bool> = run
            .below
            .iter()
            .copied()
            .chain(std::iter::repeat_n(true, run.cards.len()))
            .collect();
        let sweeping = Sweeping {
            column,
            faces: faces.clone(),
        };
        let mut rects = self.layout.spaced_column(&sweeping, column, self.corners);
        let steps = self.steps.closest(&rects, faces.iter().copied());
        steps.lay_out(&mut rects, faces.into_iter());
        run.cards
            .iter()
            .copied()
            .zip(rects.into_iter().skip(run.below.len()))
            .collect()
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
        if spec.role == ZoneRole::Tableau
            && self.profile.board == BoardProfile::Grid(Grid::Layers)
            && spec.empty_override == Some(EmptyAccepts::None)
        {
            return false;
        }
        self.free.is_none()
            || self.is_large()
            || matches!(
                spec.role,
                ZoneRole::Stock | ZoneRole::Waste | ZoneRole::Foundation | ZoneRole::Reserve
            )
            || (spec.role == ZoneRole::Cell
                && matches!(
                    self.profile.board,
                    BoardProfile::Grid(Grid::StockLattice { .. } | Grid::Fans(_) | Grid::Layers)
                ))
            || (spec.role == ZoneRole::Discard
                && (game.spec().group_rule().is_some()
                    || game.spec().jokers > 0
                    || game.spec().rules.iter().any(|r| r.to == ZoneRole::Discard)))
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
            || (spec.role == ZoneRole::Tableau
                && (game.spec().gap_grid().is_some()
                    || game
                        .spec()
                        .deal_row
                        .is_some_and(|row| matches!(row.width, DealRowWidth::GapsThenRow(_)))))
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
        let mut board = Self {
            profile,
            waste_fan: None,
            steps: Steps::WIDEST,
            corners: true,
            free: crate::pyramid_board::layout(spec)
                .map(|(slots, order)| Free {
                    slots,
                    order,
                    step: (0., 0.),
                    fan_all: false,
                    fan_height: None,
                    cell_fan_height: None,
                    dial: None,
                    floors: None,
                })
                .or_else(|| free_layout(game, profile)),
            layout,
            zones,
            tableau,
        };
        board.waste_fan = board.fit_waste_fan(game);
        board.share_steps(&[game]);
        board
    }

    /// Give all columns the distances of the fullest one in any of `games`, all
    /// positions of the game on this board.
    pub fn share_steps(&mut self, games: &[&RuleGame]) {
        if self.whole_faces() {
            return;
        }
        for corners in [true, false] {
            self.corners = corners;
            let mut steps = Steps::WIDEST;
            for game in games {
                for &zone in self.tableau.iter().filter(|&&z| self.fanned(game, z)) {
                    let faces = game.zone(zone).iter().map(|card| card.face_up);
                    steps = steps.closest(&self.own_rects(game, zone), faces);
                }
            }
            self.steps = steps;
            let card = self.tableau.first().and_then(|&zone| self.slot(zone));
            let strip = card.and_then(|slot| crate::board::index_strip(slot.size()));
            if strip.is_none_or(|strip| steps.open >= strip - 0.1) {
                break;
            }
        }
    }

    fn fit_waste_fan(&self, game: &RuleGame) -> Option<WasteFan> {
        let spec = game.spec();
        let draw = spec.stock.map(|stock| stock.draw).filter(|&n| n > 1)?;
        let waste = spec.first_of(ZoneRole::Waste)?;
        let slot = self.slot(waste)?;
        let others: Vec<Rect> = (0..spec.zones.len())
            .map(|i| ZoneId(i as u16))
            .filter(|&zone| zone != waste)
            .filter_map(|zone| self.slot(zone))
            .collect();
        let (x, width) = crate::board::visible_span();
        Some(WasteFan::fit(waste, draw, slot, &others, x + width))
    }

    fn waste_fan_of(&self, zone: ZoneId) -> Option<&WasteFan> {
        self.waste_fan.as_ref().filter(|fan| fan.zone == zone)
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
    pub fn cards_fill_table(&self) -> bool {
        self.free.is_some()
    }

    /// Whether this table, for many columns, has sized itself to the window.
    pub fn is_large(&self) -> bool {
        self.free.as_ref().is_some_and(|free| free.floors.is_some())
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
    /// every card on the slot, apart from a waste's fan.
    pub fn card_rects(&self, game: &RuleGame, zone: ZoneId) -> Vec<Rect> {
        let mut rects = self.pile_rects(game, zone);
        if let Some(fan) = self.waste_fan_of(zone) {
            fan.lay_out(game, &mut rects);
        }
        rects
    }

    fn pile_rects(&self, game: &RuleGame, zone: ZoneId) -> Vec<Rect> {
        let mut rects = self.own_rects(game, zone);
        let column = game.spec().zones[zone.index()].role == ZoneRole::Tableau;
        if column && !self.whole_faces() && self.fanned(game, zone) {
            let faces = || game.zone(zone).iter().map(|card| card.face_up);
            // The game may have moved on since this board was made.
            let steps = self.steps.closest(&rects, faces());
            steps.lay_out(&mut rects, faces());
        }
        rects
    }

    /// A pile spaced as if it were the only one on the table.
    fn own_rects(&self, game: &RuleGame, zone: ZoneId) -> Vec<Rect> {
        if let Some(free) = &self.free {
            let base = free.slots[zone.index()];
            let cards = game.zone(zone);
            if let Some(dial) = &free.dial {
                return dial.cards(zone.index(), cards.iter().map(|card| card.face_up));
            }
            if let Some(floors) = &free.floors {
                let faces = cards.iter().map(|card| card.face_up);
                if self.fanned(game, zone) {
                    return large_board::fan(base, floors[zone.index()], faces, self.corners);
                }
                return vec![base; cards.len()];
            }
            // Squeeze a long fan before the next row or the board bottom.
            let bottom = crate::board::TABLEAU_BOTTOM + crate::board::extra_height();
            let mut room = bottom - base.y - base.h;
            let fan_height = if game.spec().zones[zone.index()].role == ZoneRole::Cell {
                free.cell_fan_height.or(free.fan_height)
            } else {
                free.fan_height
            };
            let next = free.next_below(&base);
            // With nothing below it, a fan may use the table to its edge.
            if let (Some(height), Some(_)) = (fan_height, next) {
                room = room.min(height - base.h);
            }
            let fanned = self.fanned(game, zone);
            let spacing = crate::card_spacing::factor();
            let covered = &cards[..cards.len().saturating_sub(1)];
            let faces = covered.iter().filter(|card| card.face_up).count();
            let backs = covered.len() - faces;
            let mut hidden = free.step.0 * spacing;
            let mut open = free.step.1 * spacing;
            if next.is_none() && open > 0. && faces > 0 {
                // Room down to the edge of the table loosens the whole fan, once
                // its backs show as much as they need.
                let most = (room - backs as f32 * HIDDEN_STEP * spacing) / faces as f32;
                open = open.max((OPEN_STEP * crate::board::step_growth() * spacing).min(most));
            }
            // Show the backs of a fan too, as far as its faces leave room.
            if fan_height.is_some() && free.step.1 > 0. && backs > 0 {
                let left = room - faces as f32 * open;
                hidden = (left / backs as f32).clamp(LEAST_HIDDEN_STEP, HIDDEN_STEP * spacing);
            }
            if fanned && open > 0. && self.corners {
                // Not every table says how tall its fans may be.
                let room = next.map_or(room, |next| room.min(next - 4. - base.bottom()));
                if let Some(corner) = crate::board::corner_step(faces, backs, room, base.size()) {
                    open = open.max(corner);
                    let left = room - faces as f32 * open;
                    hidden = hidden.min(left.max(0.) / backs.max(1) as f32);
                }
            }
            let steps: Vec<f32> = cards
                .iter()
                .map(|card| match (fanned, card.face_up) {
                    (false, _) => 0.,
                    (true, true) => open,
                    (true, false) => hidden,
                })
                .collect();
            let spread: f32 = steps.iter().rev().skip(1).sum();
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
            Some(Zone::Column(column)) => self.layout.spaced_column(
                &Columns {
                    game,
                    ids: &self.tableau,
                },
                column,
                self.corners,
            ),
            Some(other) => {
                let count = game.zone(zone).len();
                self.layout
                    .slot(other)
                    .map_or(Vec::new(), |slot| vec![slot; count])
            }
            None => Vec::new(),
        }
    }

    /// Where a card of the waste's fan lies, apart from the stack.
    pub fn fanned_rect(&self, game: &RuleGame, zone: ZoneId, index: usize) -> Option<Rect> {
        self.waste_fan_of(zone)?;
        let first = game.zone(zone).len().saturating_sub(game.waste_fan());
        (index >= first)
            .then(|| self.card_rects(game, zone).get(index).copied())
            .flatten()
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
                // Only the top card of a fanned waste can be picked up.
                let index = if self.waste_fan_of(zone).is_some() {
                    rects.last().filter(|r| covers(r)).map(|_| rects.len() - 1)
                } else {
                    rects.iter().rposition(covers)
                };
                if let Some(index) = index {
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
        for &zone in &self.tableau {
            let rects = self.card_rects(game, zone);
            let index = if rects.is_empty() {
                self.slot(zone)
                    .filter(|slot| slot.contains(point))
                    .map(|_| 0)
            } else {
                rects.iter().rposition(|rect| rect.contains(point))
            };
            if let Some(index) = index.filter(|_| allows_input(zone)) {
                return Some(Hit { zone, index });
            }
        }
        let zone = (0..self.zones.len()).map(|i| ZoneId(i as u16)).find(|&z| {
            // A fanned waste is picked up by its top card, wherever that lies.
            let fanned = self
                .waste_fan_of(z)
                .and_then(|_| self.card_rects(game, z).pop());
            allows_input(z)
                && fanned
                    .or_else(|| self.slot(z))
                    .is_some_and(|r| r.contains(point))
        })?;
        Some(Hit {
            zone,
            index: game.zone(zone).len().saturating_sub(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::vec2;
    use solgame_core::engine::{registry, Action, Game as _};
    use solgame_core::Suit;

    fn generic(id: &str, seed: u64) -> RuleGame {
        registry::lookup_str(id).unwrap().start(seed).unwrap()
    }

    fn assert_rect(a: Rect, b: Rect) {
        assert_eq!((a.x, a.y, a.w, a.h), (b.x, b.y, b.w, b.h));
    }

    #[test]
    fn every_game_that_turns_several_cards_shows_them_clear_of_other_piles() {
        let mut games = 0;
        for entry in registry::entries() {
            let spec = entry.spec();
            let Some(draw) = spec.stock.map(|s| usize::from(s.draw)).filter(|&n| n > 1) else {
                continue;
            };
            let Some(waste) = spec.first_of(ZoneRole::Waste) else {
                continue;
            };
            games += 1;
            let id = spec.id.as_str();
            let mut game = entry.start(1).unwrap();
            game.apply(Action::Draw).unwrap();
            let board = GenericBoard::for_game(&game);
            let rects = board.card_rects(&game, waste);
            let fan = &rects[rects.len() - draw..];
            for pair in fan.windows(2) {
                let step = pair[1].point() - pair[0].point();
                assert!(step.x >= 20. || step.y >= 20., "{id}: {step}");
            }
            for card in fan {
                for other in (0..spec.zones.len()).map(|i| ZoneId(i as u16)) {
                    let clear = other == waste
                        || board
                            .slot(other)
                            .is_none_or(|slot| slot.intersect(*card).is_none());
                    assert!(clear, "{id}: the waste covers {other:?}");
                }
            }
            let corner = Vec2::new(4., 4.);
            assert_eq!(board.hit(&game, fan[0].point() + corner), None, "{id}");
            assert_eq!(
                board.hit(&game, fan[draw - 1].point() + corner),
                Some(Hit {
                    zone: waste,
                    index: rects.len() - 1
                }),
                "{id}"
            );
        }
        assert!(games > 10);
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
        for (column, zone) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
            let rects = board.card_rects(&game, zone);
            let expected = native.column(&game, column);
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
    fn every_grid_game_uses_a_larger_table_without_new_overlaps_or_oversized_cards() {
        let set = |x, width, extra| {
            crate::board::set_visible_span(x, width);
            crate::board::set_extra_height(extra);
        };
        let mut games = 0;
        for entry in solgame_core::engine::registry::entries() {
            let BoardProfile::Grid(grid) = entry.metadata().desktop.board else {
                continue;
            };
            if matches!(grid, Grid::Dial) {
                continue;
            }
            games += 1;
            let mut game = entry.start(9).unwrap();
            for _ in 0..8 {
                let Some(&action) = game.legal_actions().first() else {
                    break;
                };
                game.apply(action).unwrap();
            }
            let id = game.spec().id.as_str().to_owned();
            let zones: Vec<_> = (0..game.spec().zones.len())
                .map(|i| ZoneId(i as u16))
                .collect();
            set(0., 1000., 0.);
            let nominal = GenericBoard::for_game(&game);
            // Near-square, portrait, ultrawide, and a limited 4K window.
            for (x, width, extra) in [
                (0., 1000., 0.),
                (0., 1000., 156.),
                (0., 1000., 896.),
                (-312., 1624., 0.),
                (-384., 1768., 310.),
            ] {
                set(x, width, extra);
                let board = GenericBoard::for_game(&game);
                let slots: Vec<_> = zones.iter().map(|&z| board.slot(z).unwrap()).collect();
                let all = slots
                    .iter()
                    .copied()
                    .reduce(|a, b| a.combine_with(b))
                    .unwrap();
                assert!(
                    (all.center().x - (x + width / 2.)).abs() < 0.1,
                    "{id} centred"
                );
                for (i, &zone) in zones.iter().enumerate() {
                    let old = nominal.slot(zone).unwrap();
                    assert!(slots[i].w <= MAX_CARD_WIDTH.max(old.w) + 0.01, "{id}");
                    assert!(
                        (slots[i].h / slots[i].w - old.h / old.w).abs() < 0.001,
                        "{id}"
                    );
                    for rect in board.card_rects(&game, zone).into_iter().chain([slots[i]]) {
                        assert!(rect.x >= x - 0.1 && rect.right() <= x + width + 0.1, "{id}");
                        let bottom = crate::board::TABLEAU_BOTTOM + extra;
                        assert!(rect.y >= 80. && rect.bottom() <= bottom + 0.1, "{id}");
                    }
                    for j in 0..i {
                        let before = old.intersect(nominal.slot(zones[j]).unwrap());
                        if before.is_none_or(|r| r.w <= 0.1 || r.h <= 0.1) {
                            let now = slots[i].intersect(slots[j]);
                            assert!(now.is_none_or(|r| r.w <= 0.1 || r.h <= 0.1), "{id}");
                        }
                    }
                    let covered = !game.spec().zones[i].blocked_by.is_empty();
                    let accepts = desktop::accepts(
                        board.profile.focus,
                        game.spec(),
                        game.spec().zones[i].role,
                    );
                    if let (Some(top), false, true) =
                        (board.card_rects(&game, zone).last(), covered, accepts)
                    {
                        let point = top.center();
                        let was = {
                            set(0., 1000., 0.);
                            let top = *nominal.card_rects(&game, zone).last().unwrap();
                            let hit = nominal.hit(&game, top.center());
                            set(x, width, extra);
                            hit
                        };
                        assert_eq!(board.hit(&game, point), was, "{id} zone {i}");
                    }
                }
            }
        }
        set(0., 1000., 0.);
        assert!(games >= 70);
    }

    #[test]
    fn columns_under_a_wider_row_stand_in_the_middle_of_the_table() {
        for id in ["steps", "gypsy", "penguin", "canfield", "kansas", "cruel"] {
            let game = generic(id, 9);
            crate::board::at_nominal_size(|| {
                for width in [1000., 1800.] {
                    crate::board::set_visible_span((1000. - width) / 2., width);
                    let board = GenericBoard::for_game(&game);
                    let columns = game.spec().zones_of(ZoneRole::Tableau).into_iter();
                    let columns = columns.map(|zone| board.slot(zone).unwrap());
                    let all = columns.reduce(|a, b| a.combine_with(b)).unwrap();
                    assert!((all.center().x - 500.).abs() < 0.1, "{id}: {all:?}");
                }
            });
        }
    }

    #[test]
    fn piles_that_belong_together_stay_in_line_when_rows_are_centred() {
        let places = |id: &str, role| -> Vec<Rect> {
            let game = generic(id, 9);
            let board = GenericBoard::for_game(&game);
            let zones = game.spec().zones_of(role).into_iter();
            zones.map(|zone| board.slot(zone).unwrap()).collect()
        };
        // Homes over the columns they are built from, beside a stock.
        let homes = places("interregnum", ZoneRole::Foundation);
        let columns = places("interregnum", ZoneRole::Tableau);
        for (home, column) in homes.iter().zip(&columns) {
            assert!((home.x - column.x).abs() < 0.1);
        }
        // A cell locks the column under it.
        let cells = places("flipper", ZoneRole::Cell);
        let columns = places("flipper", ZoneRole::Tableau);
        for (cell, column) in cells.iter().zip(&columns) {
            assert!((cell.x - column.x).abs() < 0.1);
        }
        // Two rows of reserves form one block.
        let reserves = places("beleaguered-fortress", ZoneRole::Reserve);
        assert!((reserves[0].x - reserves[7].x).abs() < 0.1);
    }

    #[test]
    fn cells_and_homes_lie_over_the_middle_of_the_columns() {
        let game = generic("double-freecell-traditional", 9);
        let board = GenericBoard::for_game(&game);
        let places = |role| -> Vec<f32> {
            let zones = game.spec().zones_of(role);
            zones.iter().map(|&z| board.slot(z).unwrap().x).collect()
        };
        let columns = places(ZoneRole::Tableau);
        for role in [ZoneRole::Cell, ZoneRole::Foundation] {
            for (pile, column) in places(role).iter().zip(&columns[1..9]) {
                assert!((pile - column).abs() < 0.1, "{role:?}");
            }
        }
    }

    #[test]
    fn a_tall_window_gives_its_room_to_long_columns_and_not_to_the_rows_above() {
        let game = generic("double-freecell-traditional", 9);
        let column = game.spec().zones_of(ZoneRole::Tableau)[0];
        let cell = game.spec().zones_of(ZoneRole::Cell)[0];
        // The space above the columns in cards, and the height of a dealt column.
        let measure = |extra| {
            crate::board::set_extra_height(extra);
            let board = GenericBoard::for_game(&game);
            let (cell, slot) = (board.slot(cell).unwrap(), board.slot(column).unwrap());
            let last = *board.card_rects(&game, column).last().unwrap();
            crate::board::set_extra_height(0.);
            ((slot.y - cell.y) / slot.h, last.y - slot.y)
        };
        let (low, tall) = (measure(0.), measure(180.));
        assert!((low.0 - tall.0).abs() < 0.01, "{low:?} {tall:?}");
        // Ten covered cards, all with their whole index in sight.
        assert!(tall.1 >= 220., "{tall:?}");
        // In a window taller than wide they spread out over the empty table.
        let taller = measure(600.);
        assert!(taller.1 >= 340., "{taller:?}");
    }

    #[test]
    fn open_cards_spread_only_when_the_backs_show_enough() {
        let mut spread = 0;
        for id in ["kiev", "scorpion-ii", "double-russian-spider"] {
            let mut game = generic(id, 9);
            for step in 0..60 {
                let board = GenericBoard::for_game(&game);
                for zone in game.spec().zones_of(ZoneRole::Tableau) {
                    let faces = || game.zone(zone).iter().map(|card| card.face_up);
                    let steps = Steps::WIDEST.closest(&board.own_rects(&game, zone), faces());
                    if faces().any(|up| !up) && steps.open < f32::MAX && steps.open > 22.1 {
                        spread += 1;
                        assert!(steps.back >= HIDDEN_STEP - 0.1, "{id} {}", steps.back);
                    }
                }
                let actions = game.legal_actions();
                let Some(&action) = actions.get((step * 7) % actions.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
            }
        }
        assert!(spread > 100, "{spread}");
    }

    #[test]
    fn backs_in_a_fan_close_up_gradually_as_the_pile_grows() {
        let mut free = Free {
            slots: vec![Rect::new(0., 84., 86., 108.)],
            order: vec![ZoneId(0)],
            step: (0., 22.),
            fan_all: true,
            fan_height: Some(170.),
            cell_fan_height: None,
            dial: None,
            floors: None,
        };
        let game = generic("brunswick", 9);
        let spec = game.spec();
        // The longest opening pile with backs, given less and less room.
        let zone = (0..spec.zones.len())
            .map(|i| ZoneId(i as u16))
            .max_by_key(|&z| game.zone(z).iter().filter(|c| !c.face_up).count())
            .unwrap();
        free.slots = vec![free.slots[0]; spec.zones.len()];
        let mut board = GenericBoard::for_game(&game);
        let mut last = f32::MAX;
        for height in (108..=330).rev() {
            free.fan_height = Some(height as f32);
            board.free = Some(Free {
                slots: free.slots.clone(),
                order: free.order.clone(),
                dial: None,
                floors: None,
                ..free
            });
            let end = board.card_rects(&game, zone).last().unwrap().y;
            assert!(end <= last && (last == f32::MAX || last - end < 1.1));
            last = end;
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
    fn klondike_zones_land_on_the_layout_rectangles() {
        let layout = BoardLayout::KLONDIKE;
        let mut game = generic("klondike-draw1", 5);
        // Reach a position with hidden cards and a waste.
        for _ in 0..3 {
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
            let want = layout.column(&game, c);
            let got = board.card_rects(&game, id);
            assert_eq!(got.len(), want.len());
            for (a, b) in got.iter().zip(&want) {
                assert_rect(*a, *b);
            }
        }
    }

    #[test]
    fn freecell_zones_land_on_the_layout_rectangles() {
        let layout = BoardLayout::FREECELL;
        let game = generic("freecell", 7);
        let board = GenericBoard::new(&game, layout);
        let spec = game.spec();
        for (i, id) in spec.zones_of(ZoneRole::Cell).into_iter().enumerate() {
            assert_rect(board.slot(id).unwrap(), layout.slot(Zone::Cell(i)).unwrap());
        }
        for (c, id) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
            let want = layout.column(&game, c);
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

    /// Showing the cards' own corners may use spare room only: whatever the deck
    /// needs, no pile reaches further than the table lets it.
    #[test]
    fn decks_with_tall_corners_only_spend_spare_room() {
        let bottoms = |game: &RuleGame| -> Vec<Vec<Rect>> {
            let board = GenericBoard::for_game(game);
            (0..game.spec().zones.len())
                .map(|i| board.card_rects(game, ZoneId(i as u16)))
                .collect()
        };
        let mut wider = 0;
        for extra in [0., 300.] {
            crate::board::set_extra_height(extra);
            for entry in registry::entries() {
                let id = entry.id();
                let mut game = entry.start(5).unwrap();
                for step in 0..25 {
                    let labels = bottoms(&game);
                    for share in [0.24, 0.46] {
                        crate::board::set_index_strip(share, 2.);
                        let corners = bottoms(&game);
                        crate::board::clear_index_strip();
                        for (i, (new, old)) in corners.iter().zip(&labels).enumerate() {
                            let (Some(end), Some(first)) = (new.last(), new.first()) else {
                                continue;
                            };
                            let floor = crate::board::TABLEAU_BOTTOM + extra;
                            let limit = floor.max(old.last().unwrap().bottom());
                            assert!(end.bottom() <= limit + 0.1, "{id}: pile {i} at {end:?}");
                            let taller = end.y > old.last().unwrap().y + 0.1;
                            let covers = |other: &Rect| {
                                let pile = first.combine_with(*end);
                                pile.intersect(*other)
                                    .is_some_and(|r| r.w > 0.5 && r.h > 0.5)
                            };
                            let before = first.combine_with(*old.last().unwrap());
                            for (j, other) in labels.iter().enumerate() {
                                let Some(other) = other.first().filter(|_| i != j && taller) else {
                                    continue;
                                };
                                let already = before
                                    .intersect(*other)
                                    .is_some_and(|r| r.w > 0.5 && r.h > 0.5);
                                assert!(already || !covers(other), "{id}: pile {i} covers {j}");
                            }
                            wider += usize::from(taller);
                        }
                    }
                    let actions = game.legal_actions();
                    let Some(&action) = actions.get((step * 7) % actions.len().max(1)) else {
                        break;
                    };
                    game.apply(action).unwrap();
                }
            }
        }
        crate::board::set_extra_height(0.);
        assert!(wider > 1000, "only {wider} piles used the room");
    }

    #[test]
    fn a_table_that_shows_labels_is_spaced_as_if_corners_did_not_exist() {
        let mut tables = 0;
        for id in ["klondike-draw1", "yukon", "triple-klondike", "freecell"] {
            let mut game = generic(id, 4);
            for step in 0..60 {
                let columns = |game: &RuleGame| -> Vec<Vec<Rect>> {
                    let board = GenericBoard::for_game(game);
                    let zones = game.spec().zones_of(ZoneRole::Tableau);
                    zones.iter().map(|&z| board.card_rects(game, z)).collect()
                };
                let labels = columns(&game);
                crate::board::set_index_strip(0.45, 2.);
                let shows_labels = !GenericBoard::for_game(&game).corners;
                let corners = columns(&game);
                crate::board::clear_index_strip();
                if shows_labels {
                    tables += 1;
                    assert_eq!(corners, labels, "{id}");
                }
                let actions = game.legal_actions();
                let Some(&action) = actions.get((step * 11) % actions.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
            }
        }
        assert!(tables > 20, "{tables}");
    }

    #[test]
    fn all_columns_of_a_table_keep_the_same_distances() {
        for entry in registry::entries() {
            let mut game = entry.start(9).unwrap();
            for step in 0..20 {
                let board = GenericBoard::for_game(&game);
                if board.whole_faces() {
                    break;
                }
                let mut seen: [Option<f32>; 2] = [None; 2];
                for zone in game.spec().zones_of(ZoneRole::Tableau) {
                    let rects = board.card_rects(&game, zone);
                    for (pair, card) in rects.windows(2).zip(game.zone(zone)) {
                        let step = pair[1].y - pair[0].y;
                        let first = *seen[usize::from(card.face_up)].get_or_insert(step);
                        assert!((first - step).abs() < 0.01, "{}", entry.id());
                    }
                }
                let actions = game.legal_actions();
                let Some(&action) = actions.get((step * 5) % actions.len().max(1)) else {
                    break;
                };
                game.apply(action).unwrap();
            }
        }
    }
}
