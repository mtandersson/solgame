//! Tables for three- and four-deck games: up to twenty columns under as many as
//! sixteen foundations.
//!
//! The rows follow from the piles a game has, so a new large game needs no
//! geometry of its own. Cards are as wide as the window lets the columns be.

use crate::board::{BoardLayout, MAX_PITCH, NARROW_CARD};
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, Layout, ZoneId, ZoneRole, ZoneSpec};

/// The first row of piles, below the toolbar.
pub const TOP: f32 = 84.;
/// Height of a card for its width.
pub(crate) const ASPECT: f32 = 1.26;
/// Share of the distance between two columns that the card covers.
const FILL: f32 = 0.91;
/// Widest card on a table of the nominal height, and at all.
pub(crate) const CARD_WIDTH: f32 = 86.;
pub(crate) const MAX_CARD_WIDTH: f32 = 100.;
const MARGIN: f32 = 20.;
/// Height kept free for the covered cards of a long column: eighteen, each
/// showing enough of itself to be read.
pub(crate) const LONG_COLUMN: f32 = 18. * 14.;
/// Cards give up at most this share of their width for it.
const LEAST_OF_WIDTH: f32 = 0.85;
/// Space between two rows of piles.
pub(crate) const ROW_GAP: f32 = 9.;

pub struct Piles {
    /// One rectangle per zone: its slot and first card.
    pub slots: Vec<Rect>,
    /// How far down the cards of each zone may reach.
    pub floors: Vec<f32>,
}

/// Evenly spaced places across the table.
#[derive(Clone, Copy)]
pub(crate) struct Row {
    left: f32,
    pub(crate) pitch: f32,
    pub(crate) card: f32,
}

impl Row {
    /// Centre `places` cards (fractions allowed) in `area`.
    pub(crate) fn fit(area: Rect, places: f32, widest: f32) -> Self {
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

    pub(crate) fn at(self, place: f32, y: f32) -> Rect {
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

/// Room for the cards of one draw beside the waste, in places of its row.
fn waste_fan(spec: &GameSpec, narrow: bool) -> f32 {
    match spec.stock.map_or(0, |stock| stock.draw.saturating_sub(1)) {
        0 => 0.,
        covered if narrow => 0.65 * f32::from(covered) - 0.2,
        covered => 0.28 * f32::from(covered) + 0.1,
    }
}

/// Places that the stock, the waste and the gap after them take beside the cells.
fn supplied(supply: &[usize], fan: f32) -> f32 {
    if supply.is_empty() {
        0.
    } else {
        supply.len() as f32 + fan + 0.3
    }
}

/// The stock and the piles it feeds, with room for one draw after each waste.
fn place_supply(
    spec: &GameSpec,
    supply: &[usize],
    fan: f32,
    at: impl Fn(f32) -> Rect,
    piles: &mut Piles,
) {
    let mut place = 0.;
    for &zone in supply {
        piles.slots[zone] = at(place);
        place += 1.;
        if spec.zones[zone].role == ZoneRole::Waste {
            place += fan;
        }
    }
}

/// Whether this cell needs the height of a column.
fn stands_beside(zone: &ZoneSpec) -> bool {
    zone.role == ZoneRole::Cell && (zone.opens_after.is_some() || zone.layout == Layout::FanDown)
}

/// More single reserve cards than this stand in two rows.
const BOUQUET_ROW: usize = 8;

pub fn arrange(spec: &GameSpec, area: Rect) -> Piles {
    let zones = |wanted: &dyn Fn(ZoneRole, Layout) -> bool| -> Vec<usize> {
        spec.zones
            .iter()
            .enumerate()
            .filter(|(_, zone)| wanted(zone.role, zone.layout))
            .map(|(i, _)| i)
            .collect()
    };
    // Foundations that show all their cards stand to the right of the columns.
    let (spread, homes): (Vec<_>, Vec<_>) = spec
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .partition(|home| spec.zones[home.index()].layout == Layout::FanDown);
    let cells: Vec<_> = spec
        .zones_of(ZoneRole::Cell)
        .into_iter()
        .filter(|cell| !stands_beside(&spec.zones[cell.index()]))
        .collect();
    let supply = zones(&|role, layout| {
        matches!(role, ZoneRole::Stock | ZoneRole::Waste)
            || (role == ZoneRole::Reserve && layout == Layout::Pile)
    });
    // A bouquet of single cards is too long for one row. Homes and cells stand beside it.
    let (bouquet, supply): (Vec<_>, Vec<_>) = supply.into_iter().partition(|&i| {
        spec.zones[i].role == ZoneRole::Reserve
            && spec.zones[i].capacity == Some(1)
            && spec.zones_of(ZoneRole::Reserve).len() > BOUQUET_ROW
    });
    let around: Vec<_> = homes.iter().chain(&cells).copied().collect();
    // Open reserves stand to the left of the columns they feed, and so do a pocket
    // and a cell that shows a pile of cards.
    let mut reserves = zones(&|role, layout| role == ZoneRole::Reserve && layout != Layout::Pile);
    reserves.extend((0..spec.zones.len()).filter(|&i| stands_beside(&spec.zones[i])));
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
    let apart = if spread.is_empty() || rows.is_empty() {
        0.
    } else {
        0.4
    };
    if !spread.is_empty() {
        rows.resize_with(rows.len().max(1), Vec::new);
    }
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let across = (spread.len() + columns).max(1) + reserves.len();
    let places = across as f32 + between + apart + beside;

    // All cards on the table are the same size: the largest at which the columns
    // and the rows above them fit.
    let with_room = |lines: usize, card: f32| {
        if rows.len() != 1 {
            return card;
        }
        let gaps = lines as f32 * ROW_GAP;
        let tallest = (area.h - gaps - LONG_COLUMN) / (lines + 1) as f32;
        card.min((tallest / ASPECT).max(card * LEAST_OF_WIDTH))
    };
    let mut above = Vec::new();
    if !bouquet.is_empty() {
        let mut long = bouquet.len().div_ceil(2) as f32;
        if !around.is_empty() {
            long += 0.4 + around.len().div_ceil(2) as f32;
        }
        let card = with_room(2, Row::fit(area, long.max(places), widest).card);
        above.push((2, long, 0., card));
    } else if !cells.is_empty() {
        // Cells and homes each get a row.
        let columns = Row::fit(area, places, widest);
        for narrow in [false, true] {
            // A stock and waste stand to the left of the cells.
            let fan = waste_fan(spec, narrow);
            let supplied = supplied(&supply, fan);
            let longest = (supplied + cells.len() as f32).max(homes.len() as f32);
            let card = Row::fit(area, longest, columns.card).card;
            let card = with_room(2, card);
            if narrow == (card <= NARROW_CARD) || narrow {
                above.push((1, longest, fan, card));
                break;
            }
        }
    } else if !homes.is_empty() || !supply.is_empty() {
        // Without columns there is room for a line for each kind of twelve homes.
        let most = if rows.is_empty() && homes.len() == 12 {
            3
        } else {
            2
        };
        for lines in [1, most] {
            // Narrow cards need more room beside the waste to show one draw.
            for narrow in [false, true] {
                let fan = waste_fan(spec, narrow);
                let gap = if supply.is_empty() { 0. } else { 0.3 };
                let long = supply.len() as f32 + fan + gap + homes.len().div_ceil(lines) as f32;
                let card = with_room(lines, Row::fit(area, long.max(places), widest).card);
                if narrow == (card <= NARROW_CARD) || narrow {
                    above.push((lines, long, fan, card));
                    break;
                }
            }
        }
    }
    // A second line of homes takes height from the columns, so it has to pay off.
    let (lines, long, fan, card) = above
        .into_iter()
        .reduce(|one, two| if two.3 > one.3 * 1.05 { two } else { one })
        .unwrap_or((1, 0., 0., widest));
    let columns = Row::fit(area, places, card);

    let mut y = area.y;
    if !bouquet.is_empty() {
        let row = Row::fit(area, long, columns.card);
        let (flowers, beside) = (bouquet.len().div_ceil(2), around.len().div_ceil(2));
        for line in 0..2 {
            let here = bouquet.iter().skip(line * flowers).take(flowers);
            for (i, &zone) in here.enumerate() {
                piles.slots[zone] = row.at(i as f32, y);
            }
            let here = around.iter().skip(line * beside).take(beside);
            for (i, zone) in here.enumerate() {
                piles.slots[zone.index()] = row.at(long - (beside - i) as f32, y);
            }
            y = row.below(y);
        }
    } else if !cells.is_empty() {
        let row = Row::fit(area, long, columns.card);
        for (line, before) in [(&cells, supplied(&supply, fan)), (&homes, 0.)] {
            let indent = (long - before - line.len() as f32) / 2.;
            if before > 0. {
                place_supply(
                    spec,
                    &supply,
                    fan,
                    |place| row.at(indent + place, y),
                    &mut piles,
                );
            }
            for (i, zone) in line.iter().enumerate() {
                piles.slots[zone.index()] = row.at(indent + before + i as f32, y);
            }
            y = row.below(y);
        }
    } else if long > 0. {
        // In line with the columns if they are at least as many.
        let (row, total) = if long <= places {
            (columns, places)
        } else {
            (Row::fit(area, long, columns.card), long)
        };
        place_supply(spec, &supply, fan, |place| row.at(place, y), &mut piles);
        let each = homes.len().div_ceil(lines).max(1);
        let first = if supply.is_empty() {
            (total - each as f32) / 2.
        } else {
            total - each as f32
        };
        let line = row.card * ASPECT + ROW_GAP / 2.;
        for (i, zone) in homes.iter().enumerate() {
            let place = first + (i % each) as f32;
            piles.slots[zone.index()] = row.at(place, y + (i / each) as f32 * line);
        }
        y = row.below(y + (homes.len().div_ceil(each).max(1) - 1) as f32 * line);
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
    // A foundation that waits for its column stands right over it.
    for home in &homes {
        if let Some(over) = spec.zones[home.index()].starts_over {
            piles.slots[over.column.index()].x = piles.slots[home.index()].x;
        }
    }
    let beside_columns = rows.iter().map(Vec::len).max().unwrap_or(0) as f32;
    for (i, home) in spread.iter().enumerate() {
        piles.slots[home.index()] = columns.at(first + beside_columns + apart + i as f32, y);
    }
    for ZoneId(zone) in removed {
        piles.slots[usize::from(zone)] = columns.at(places - 1., y);
    }
    piles
}

/// The cards of a column from `slot` down to `floor`, closest where they are
/// face down, with the player's card spacing.
pub fn fan(
    slot: Rect,
    floor: f32,
    faces: impl ExactSizeIterator<Item = bool>,
    corners: bool,
) -> Vec<Rect> {
    let faces: Vec<bool> = faces.collect();
    let covered = &faces[..faces.len().saturating_sub(1)];
    let open = covered.iter().filter(|&&up| up).count();
    let room = (floor - slot.bottom()).max(0.);
    let (face, back) = BoardLayout::KLONDIKE.overlap_steps(
        open,
        covered.len() - open,
        room,
        corners.then_some(slot.size()),
    );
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
    use solgame_core::engine::DealStep;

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
    fn all_cards_on_a_table_are_the_same_size() {
        for (width, extra) in [(1000., 0.), (1500., 0.), (1000., 500.), (1800., 400.)] {
            at_nominal_size(|| {
                set_visible_span((1000. - width) / 2., width);
                set_extra_height(extra);
                for entry in large() {
                    let board = GenericBoard::for_game(&entry.start(3).unwrap());
                    let sizes: Vec<_> = (0..entry.spec().zones.len())
                        .map(|i| board.slot(ZoneId(i as u16)).unwrap().size())
                        .collect();
                    for size in &sizes {
                        let same = (*size - sizes[0]).abs().max_element() < 0.01;
                        assert!(same, "{}: {sizes:?}", entry.id());
                    }
                }
            });
        }
    }

    #[test]
    fn a_long_column_stays_readable_in_a_small_window() {
        at_nominal_size(|| {
            for entry in large() {
                let board = GenericBoard::for_game(&entry.start(3).unwrap());
                let columns = entry.spec().zones_of(ZoneRole::Tableau);
                let slots: Vec<Rect> = columns.iter().map(|&z| board.slot(z).unwrap()).collect();
                if slots.is_empty() || slots.iter().any(|slot| slot.y != slots[0].y) {
                    continue; // No columns, or two rows of short ones.
                }
                let cards = fan(slots[0], 631., std::iter::repeat_n(true, 19), true);
                let step = cards[1].y - cards[0].y;
                assert!(step >= 12., "{}: {step}", entry.id());
            }
        });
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
                    if !game.can_apply(Action::Draw) {
                        // Some games open with a card to a foundation.
                        let opening = game.legal_actions()[0];
                        game.apply(opening).unwrap();
                    }
                    let stock = own.spec().first_of(ZoneRole::Stock).unwrap();
                    let draw = draw.min(game.zone(stock).len());
                    game.apply(Action::Draw).unwrap();
                    let board = GenericBoard::for_game(&game);
                    let waste = own.spec().first_of(ZoneRole::Waste).unwrap();
                    let cards = board.card_rects(&game, waste);
                    // The waste may have started with a card.
                    assert!(cards.len() >= draw, "{id}");
                    let cards = &cards[cards.len() - draw..];
                    for pair in cards.windows(2) {
                        assert!(pair[1].x - pair[0].x >= 20., "{id}: {pair:?}");
                    }
                    for i in 0..own.spec().zones.len() {
                        let zone = ZoneId(i as u16);
                        let slot = board.slot(zone).unwrap();
                        assert!(slot.w >= 40., "{id}: cards of {} units", slot.w);
                        let clear = cards.iter().all(|card| !card.overlaps(&slot));
                        assert!(zone == waste || clear, "{id}: waste covers {i}");
                    }
                }
            }
            assert!(tried >= 30, "only {tried} variants");
        });
    }

    /// The smallest and largest tables of the player's own rules, in every shape.
    #[test]
    fn own_sizes_keep_every_pile_apart_and_the_draw_in_sight() {
        use solgame_core::engine::house_rules::HouseRules;
        use solgame_core::engine::{Action, Game as _};
        let mut tried = 0;
        for (width, extra) in [(1000., 0.), (1500., 0.), (1000., 500.)] {
            at_nominal_size(|| {
                set_visible_span((1000. - width) / 2., width);
                set_extra_height(extra);
                let table = Rect::new((1000. - width) / 2., 0., width, 631. + extra);
                for entry in entries() {
                    let own = HouseRules::of(entry.spec());
                    if own.columns.is_none() {
                        continue;
                    }
                    for (columns, cells, decks) in [(3, 0, 1), (16, 8, 4), (16, 0, 4), (8, 1, 2)] {
                        let rules = HouseRules {
                            columns: Some(columns),
                            cells: own.cells.map(|_| cells),
                            decks: own.decks.map(|_| decks),
                            draw: own.draw.map(|_| 5),
                            ..own
                        };
                        let Ok(variant) = rules.apply(entry.id().as_str()) else {
                            continue;
                        };
                        let id = variant.id();
                        let mut game = variant.start(3).unwrap();
                        if game.can_apply(Action::Draw) {
                            game.apply(Action::Draw).unwrap();
                        }
                        tried += 1;
                        let board = GenericBoard::for_game(&game);
                        let piles: Vec<Rect> = (0..variant.spec().zones.len())
                            .map(|i| {
                                let zone = ZoneId(i as u16);
                                let slot = board.slot(zone).unwrap();
                                let cards = board.card_rects(&game, zone);
                                cards.into_iter().fold(slot, |a, b| a.combine_with(b))
                            })
                            .collect();
                        for (i, pile) in piles.iter().enumerate() {
                            assert!(pile.w >= 41., "{id}: cards of {} units", pile.w);
                            assert!(
                                pile.x >= table.x
                                    && pile.right() <= table.right()
                                    && pile.bottom() <= table.bottom() + 0.01,
                                "{id}: {pile:?} leaves {table:?}"
                            );
                            for other in &piles[..i] {
                                assert!(!pile.overlaps(other), "{id}: {pile:?} covers {other:?}");
                            }
                        }
                    }
                }
            });
        }
        assert!(tried > 500, "only {tried}");
    }

    #[test]
    fn opening_columns_show_the_index_of_every_open_card() {
        at_nominal_size(|| {
            for entry in large() {
                let game = entry.start(3).unwrap();
                let board = GenericBoard::for_game(&game);
                // Where a rank ends each column, chance makes one of them very long.
                let by_rank = |step: &DealStep| matches!(step, DealStep::PilesByRank { .. });
                let least = if entry.spec().deal.iter().any(by_rank) {
                    12.
                } else {
                    16.
                };
                for zone in entry.spec().zones_of(ZoneRole::Tableau) {
                    let faces = game.zone(zone).iter().map(|card| card.face_up);
                    for (pair, up) in board.card_rects(&game, zone).windows(2).zip(faces) {
                        let step = pair[1].y - pair[0].y;
                        assert!(!up || step >= least, "{}: {step}", entry.id());
                    }
                }
            }
        });
    }

    #[test]
    fn a_very_long_column_is_squeezed_but_never_leaves_its_row() {
        let slot = Rect::new(20., 150., 55., 69.);
        let faces: Vec<bool> = (0..40).map(|i| i >= 15).collect();
        let cards = fan(slot, 631., faces.into_iter(), true);
        assert_eq!(cards.len(), 40);
        assert!(cards.windows(2).all(|pair| pair[1].y > pair[0].y));
        assert!(cards.last().unwrap().bottom() <= 631.01);
        assert!(fan(slot, 631., std::iter::empty(), true).is_empty());
    }
}
