//! Where a pyramid without side columns puts its piles. The pyramid scales with
//! the window height, so it has its own geometry instead of a fixed grid.
use macroquad::prelude::Rect;
use solgame_core::engine::{GameSpec, ZoneId, ZoneRole};
use solgame_core::pyramid::Position;

const CARD_WIDTH: f32 = 53.;
const CARD_HEIGHT: f32 = 70.;
const COL_STEP: f32 = 64.;
// Rows overlap by roughly half a card, as in classic Pyramid.
const ROW_STEP: f32 = 36.;
const CENTRE: f32 = 500.;
const TOP: f32 = 100.;

const PILE_Y: f32 = 119.;
const PILE_LEFT: f32 = 30.;
const PILE_RIGHT: f32 = 898.;
const PILE_GAP: f32 = 75.;

fn table_scale() -> f32 {
    1. + (crate::board::extra_height() / 375.).min(0.85)
}

fn pile_rect(x: f32, scale: f32) -> Rect {
    Rect::new(x, PILE_Y, CARD_WIDTH * scale, CARD_HEIGHT * scale)
}

pub fn stock_rect() -> Rect {
    pile_rect(PILE_LEFT, table_scale())
}

pub fn waste_rect() -> Rect {
    let scale = table_scale();
    pile_rect(PILE_LEFT + PILE_GAP * scale, scale)
}

pub fn removed_rect() -> Rect {
    let scale = table_scale();
    pile_rect(PILE_RIGHT - CARD_WIDTH * scale, scale)
}

pub fn pyramid_rects() -> impl Iterator<Item = (Position, Rect)> {
    // At nominal height retain the classic tight overlap. Uniform scaling
    // preserves card aspect and the parent/child-only overlap invariant.
    let extra = crate::board::extra_height();
    let scale = table_scale();
    let pile_height = 6. * ROW_STEP + CARD_HEIGHT;
    let top = TOP + (extra - pile_height * (scale - 1.)).max(0.) * 0.35;
    (0..solgame_core::pyramid::ROWS).flat_map(move |row| {
        (0..=row).map(move |col| {
            let position = Position::new(row, col).expect("position from valid row and column");
            let x = CENTRE + ((col as f32 - row as f32 * 0.5) * COL_STEP - CARD_WIDTH / 2.) * scale;
            let y = top + row as f32 * ROW_STEP * scale;
            (
                position,
                Rect::new(x, y, CARD_WIDTH * scale, CARD_HEIGHT * scale),
            )
        })
    })
}

/// Whether the first pyramid card is a tip rather than the end of a full row.
fn tip_first(spec: &GameSpec) -> bool {
    let cells = spec.zones_of(ZoneRole::Pyramid);
    let row = |zone: &ZoneId| spec.zones[zone.index()].grid.1;
    cells
        .get(1)
        .is_none_or(|second| row(second) != row(&cells[0]))
}

/// Slots for pyramids of any size, upside down or side by side, as large as the
/// table allows. The other piles go into the corners that the pyramids leave.
pub fn arrange(spec: &GameSpec, area: Rect) -> Vec<Rect> {
    const ASPECT: f32 = 1.256;
    /// Between the middles of two cards, in card widths per grid step.
    const PITCH: f32 = 0.525;
    const LARGEST: f32 = 86.;
    const LARGEST_ON_TALL_TABLES: f32 = 100.;
    let cells = spec.zones_of(ZoneRole::Pyramid);
    let place = |zone: ZoneId| {
        let (column, row) = spec.zones[zone.index()].grid;
        (f32::from(column), f32::from(row) - 1.)
    };
    let most = |of: &dyn Fn((f32, f32)) -> f32| {
        cells.iter().map(|&zone| of(place(zone))).fold(0., f32::max)
    };
    let across = most(&|(column, _)| column) * PITCH + 1.;
    let down = most(&|(_, row)| row) * 0.5 + 1.;
    let growth = (area.h / 540.).max(1.);
    let card = (area.w / across)
        .min(area.h / down / ASPECT)
        .min((LARGEST * growth).min(LARGEST_ON_TALL_TABLES));
    let with_cards_of = |card: f32| -> Vec<Rect> {
        let size = (card, card * ASPECT);
        let left = area.x + (area.w - across * card) / 2.;
        let corner = if tip_first(spec) {
            area.y
        } else {
            area.bottom() - size.1
        };
        // The corners of the table, or without a stock those of the pyramids.
        let edge = match spec.first_of(ZoneRole::Stock) {
            Some(_) => area.right(),
            None => area.right() - (left - area.x),
        };
        let mut beside = area.x;
        // Opposite the stock: the removed cards, or the waste that the pyramid feeds.
        let opposite = spec
            .first_of(ZoneRole::Discard)
            .or_else(|| spec.first_of(ZoneRole::Waste));
        spec.zones
            .iter()
            .enumerate()
            .map(|(i, zone)| {
                let (x, y) = match zone.role {
                    ZoneRole::Pyramid => {
                        let (column, row) = place(ZoneId(i as u16));
                        (left + column * PITCH * card, area.y + row * 0.5 * size.1)
                    }
                    _ if opposite == Some(ZoneId(i as u16)) => (edge - card, corner),
                    _ => {
                        let x = beside;
                        beside += card * 1.1;
                        (x, corner)
                    }
                };
                Rect::new(x, y, size.0, size.1)
            })
            .collect()
    };
    // Piles beside the tip must not reach into the pyramid.
    std::iter::successors(Some(card), |card| Some(card * 0.97))
        .map(with_cards_of)
        .find(|slots| {
            !spec.zones.iter().zip(slots).any(|(pile, slot)| {
                pile.role != ZoneRole::Pyramid
                    && cells.iter().any(|cell| {
                        let shared = slot.intersect(slots[cell.index()]);
                        shared.is_some_and(|part| part.w > 0.1 && part.h > 0.1)
                    })
            })
        })
        .expect("small enough cards fit")
}

/// Slot and draw order of every zone, for the games this geometry fits: a
/// pairing pyramid with a stock, a waste and a removed pile. Stock and waste
/// draw first, then the pyramid row by row, so lower cards cover upper ones.
pub fn layout(spec: &GameSpec) -> Option<(Vec<Rect>, Vec<ZoneId>)> {
    let cells = spec.zones_of(ZoneRole::Pyramid);
    if spec.pair.is_none()
        || cells.len() != solgame_core::pyramid::CELLS
        || !tip_first(spec)
        || spec.first_of(ZoneRole::Tableau).is_some()
        || spec.zones_of(ZoneRole::Waste).len() > 1
    {
        return None;
    }
    let piles = [
        (spec.first_of(ZoneRole::Stock)?, stock_rect()),
        (spec.first_of(ZoneRole::Waste)?, waste_rect()),
    ];
    let removed = (spec.first_of(ZoneRole::Discard)?, removed_rect());
    let places = piles
        .into_iter()
        .chain(cells.into_iter().zip(pyramid_rects().map(|(_, rect)| rect)))
        .chain([removed]);
    let mut slots = vec![Rect::new(0., 0., 0., 0.); spec.zones.len()];
    let order = places
        .map(|(zone, rect)| {
            slots[zone.index()] = rect;
            zone
        })
        .collect();
    Some((slots, order))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generic_board::{GenericBoard, Hit};
    use crate::generic_table::GenericTable;
    use macroquad::prelude::vec2;
    use solgame_core::engine::pyramid::PYRAMID;

    #[test]
    fn component_rects_fit_default_viewport_and_do_not_overlap() {
        let mut rects: Vec<_> = pyramid_rects().map(|(_, rect)| rect).collect();
        assert_eq!(rects.len(), 28);
        rects.extend([stock_rect(), waste_rect()]);
        for rect in &rects {
            assert!(rect.x >= 0. && rect.x + rect.w <= 1000.);
            assert!(rect.y >= 87. && rect.y + rect.h < 626.);
        }
        // Same-row cards and the stock/waste slots never overlap; rows do.
        let flat: Vec<_> = pyramid_rects().collect();
        for (i, (_, ra)) in flat.iter().enumerate() {
            assert!(flat
                .iter()
                .skip(i + 1)
                .all(|(_, rb)| ra.y != rb.y || !ra.overlaps(rb)));
        }
        for slot in [stock_rect(), waste_rect()] {
            assert!(flat.iter().all(|(_, r)| !r.overlaps(&slot)));
        }
    }

    #[test]
    fn the_shared_board_places_every_zone_of_a_pyramid_deal() {
        let table = GenericTable::new(PYRAMID, 42).unwrap();
        let spec = table.game.spec();
        let board = GenericBoard::for_game(&table.game);
        assert_eq!(board.draw_order(&table.game).len(), spec.zones.len());
        for (zone, (_, rect)) in spec.zones_of(ZoneRole::Pyramid).iter().zip(pyramid_rects()) {
            assert_eq!(board.slot(*zone), Some(rect));
        }
        for (role, rect) in [
            (ZoneRole::Stock, stock_rect()),
            (ZoneRole::Waste, waste_rect()),
            (ZoneRole::Discard, removed_rect()),
        ] {
            assert_eq!(board.slot(spec.first_of(role).unwrap()), Some(rect));
        }
        // The bottom row covers the rows above, so it takes the click.
        let bottom = spec.zones_of(ZoneRole::Pyramid)[27];
        let rect = board.slot(bottom).unwrap();
        assert_eq!(
            board.hit(&table.game, vec2(rect.x + 5., rect.y + 5.)),
            Some(Hit {
                zone: bottom,
                index: 0
            })
        );
    }
    use crate::history::History;
    use crate::resume::Store;
    use crate::spec_game::SpecGame;
    use solgame_core::engine::{Action, Game as _, Outcome};
    use std::io;

    fn zone(table: &GenericTable, role: ZoneRole) -> ZoneId {
        table.game.spec().first_of(role).unwrap()
    }

    /// Press one pile: a pyramid card by its index, 28 for the waste, or `D`.
    fn press(table: &mut GenericTable, token: &str) {
        let zone = if token == "D" {
            zone(table, ZoneRole::Stock)
        } else {
            match token.parse::<usize>().unwrap() {
                28 => zone(table, ZoneRole::Waste),
                i => table.game.spec().zones_of(ZoneRole::Pyramid)[i],
            }
        };
        let spot = table.at(table.ordinal(crate::generic_table::Spot { zone, index: 0 }));
        table.activate(spot);
    }

    fn play(table: &mut GenericTable, moves: &str) {
        for token in moves.split_whitespace() {
            let before = table.game.move_count();
            for press_token in token.split('+') {
                press(table, press_token);
            }
            assert_eq!(table.game.move_count(), before + 1, "{token}");
        }
    }

    fn temp(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("solgame-{name}-{}", std::process::id()))
    }

    #[test]
    fn a_resumed_pyramid_win_is_counted_once() -> io::Result<()> {
        const WIN: &str = "23+25 24+26 18+19 13 D D 27+28 20+28 D D D D D 28 D 17+28 12 8+28 D 22+28 D D 16+28 D 11+28 D D D D D D D 7+28 4 D D D 21+28 14+15 9+10 D 6+28 3+5 2+28 1+28 D";
        let root = temp("pyramid-win");
        let history = History::new(root.join("history"));
        let store = Store::new(root.join("save"));
        std::fs::create_dir_all(&root)?;
        let mut table = GenericTable::new(PYRAMID, 48)?;
        play(&mut table, WIN);
        assert_eq!(table.observe_win(), None);
        let save = table.save()?;
        store.save_generic(&save)?;
        let Some(loaded) = store.load()? else {
            panic!("missing save")
        };
        let mut resumed = GenericTable::from_save(loaded, &history)?;
        play(&mut resumed, "0+28");
        assert_eq!(resumed.game.outcome(), Outcome::Won);
        let win = resumed.observe_win().unwrap();
        assert_eq!(win.deal.variant, SpecGame::from_game_id(PYRAMID).unwrap());
        assert_eq!(win.deal.seed, 48);
        assert_eq!(win.moves, save.actions.len() as u64 + 1);
        assert!(history.record(win)?);
        assert_eq!(resumed.observe_win(), None);
        resumed.undo();
        assert_eq!(resumed.observe_win(), None);
        play(&mut resumed, "0+28");
        assert!(!history.record(win)?);
        assert!(GenericTable::from_save(save, &history).is_err());
        std::fs::remove_dir_all(root)
    }

    #[test]
    fn pyramid_auto_waits_for_the_stock_and_then_finishes() {
        const PREFIX: &str = "24 25+26 18+21 D D 23+28 D D 19+28 D 22+28 15+16 D D 13+28 D D D 27+28 D D 20+28 14+28 D 10+28 D 28 D D D 28 D D D D 17+28 11+12 6+28 8+9 D D 7+28 4+5 2 D";
        let mut table = GenericTable::new(PYRAMID, 3466).unwrap();
        let (moves, last) = PREFIX.rsplit_once(' ').unwrap();
        assert_eq!(last, "D");
        play(&mut table, moves);
        let before = table.game.move_count();
        table.toggle_autoplay();
        table.advance_autoplay(0., false);
        table.advance_autoplay(10., false);
        assert!(table.autoplay_enabled());
        assert_eq!(table.game.move_count(), before);
        play(&mut table, "D");
        for now in 1..20 {
            table.advance_autoplay(20. + 10. * f64::from(now), false);
        }
        assert_eq!(table.game.outcome(), Outcome::Won);
    }

    #[test]
    fn pyramid_auto_refuses_a_legal_move_when_the_line_does_not_win() {
        const LOST: &str = "D D 28 D 28 D D 23+28 D 26+28 D D 21+28 D 24+28 D D D 25+28 D 28 D D D 22+28 16 D D D D 18+28 D D D D";
        let mut table = GenericTable::new(PYRAMID, 1).unwrap();
        play(&mut table, LOST);
        let initial = table.game.clone();
        assert!(initial
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::Pair(..) | Action::Remove(_))));
        table.toggle_autoplay();
        for now in [0., 1., 5.] {
            table.advance_autoplay(now, false);
            assert_eq!(table.game, initial);
        }
    }

    #[test]
    fn a_stuck_pyramid_deal_never_produces_a_win() {
        let mut stuck = (0..4096)
            .find_map(|seed| {
                let mut table = GenericTable::new(PYRAMID, seed).unwrap();
                for _ in 0..24 {
                    press(&mut table, "D");
                }
                (table.game.outcome() == Outcome::Stuck).then_some(table)
            })
            .unwrap();
        assert_eq!(stuck.observe_win(), None);
        stuck.undo();
        assert_eq!(stuck.observe_win(), None);
    }

    #[test]
    fn pyramid_announces_the_stock_a_draw_and_the_waste() {
        let mut table = GenericTable::new(PYRAMID, 5).unwrap();
        assert_eq!(table.announcement(), "Stock, 24 cards");
        press(&mut table, "D");
        let said = table.announcement();
        assert!(said.starts_with("Drew "), "{said}");
        assert!(said.ends_with("Stock, 23 cards"), "{said}");
    }
    #[test]
    fn removing_a_pair_names_both_cards() {
        use solgame_core::engine::Game as _;
        let (mut game, a, b) = (0..256)
            .find_map(|seed| {
                let game = GenericTable::new(PYRAMID, seed).unwrap().game;
                let pair = game.legal_actions().into_iter().find_map(|action| {
                    let Action::Pair(a, b) = action else {
                        return None;
                    };
                    Some((a, b))
                });
                pair.map(|(a, b)| (game, a, b))
            })
            .unwrap();
        let top = |zone| game.zone(zone).last().unwrap().card;
        let names = [top(a), top(b)];
        let events = game.apply(Action::Pair(a, b)).unwrap();
        let said = crate::announcer::move_phrase(&game, &events).unwrap();
        for card in names {
            let name = crate::announcer::card_name(card);
            assert_eq!(said.matches(&name).count(), 1, "{said}");
        }
    }
}
