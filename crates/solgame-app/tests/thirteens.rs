use std::collections::BTreeSet;

use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    save::SaveGame, thirteens::THIRTEENS, Action, Game as _, IllegalMove, Outcome, ZoneId, ZoneRole,
};

const OPENING: [usize; 10] = [35, 12, 29, 18, 43, 32, 3, 51, 31, 49];
const STOCK_ORDER: [usize; 42] = [
    19, 47, 45, 39, 25, 2, 21, 27, 16, 41, 23, 11, 48, 37, 13, 20, 33, 17, 22, 42, 5, 26, 4, 28, 1,
    30, 38, 50, 7, 34, 6, 10, 0, 15, 9, 44, 24, 14, 40, 8, 36, 46,
];
const WIN: &[&[usize]] = &[
    &[1],
    &[7],
    &[1, 3],
    &[1, 8],
    &[1],
    &[0, 8],
    &[0, 9],
    &[1, 2],
    &[0, 2],
    &[0, 2],
    &[0, 4],
    &[0, 2],
    &[0, 7],
    &[0, 1],
    &[0, 4],
    &[4],
    &[1, 9],
    &[0, 1],
    &[0, 2],
    &[0, 4],
    &[0, 2],
    &[0, 3],
    &[0, 1],
    &[0, 2],
    &[1, 7],
    &[3, 6],
    &[4, 5],
    &[8, 9],
];

fn point_on(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let hit = board
        .hit(&table.game, board.slot(zone).unwrap().center())
        .unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

#[test]
fn thirteens_wins_through_click_keyboard_and_drag_and_restores_refills_atomically(
) -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-thirteens-{}", std::process::id()));
    let history = History::new(dir.join("history"));
    let mut table = GenericTable::new(THIRTEENS, 0)?;
    let tableau = table.game.spec().zones_of(ZoneRole::Tableau);
    let reserve = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let discard = table.game.spec().first_of(ZoneRole::Discard).unwrap();
    let game_board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), THIRTEENS);
    assert_eq!(
        (
            table.game.deal_id().rules_revision,
            table.game.deal_id().shuffle_revision
        ),
        (1, 1)
    );
    assert_eq!(tableau.len(), OPENING.len());
    for (&pile, id) in tableau.iter().zip(OPENING) {
        let cards = table.game.zone(pile);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].instance.0, id);
        assert!(cards[0].face_up);
    }
    assert!(table.game.zone(reserve).iter().all(|card| !card.face_up));
    assert_eq!(
        table
            .game
            .zone(reserve)
            .iter()
            .rev()
            .map(|card| card.instance.0)
            .collect::<Vec<_>>(),
        STOCK_ORDER
    );
    assert!(table.game.zone(discard).is_empty());
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoStock));
    assert!(!game_board.places_own_zones());
    for inert in [reserve, discard] {
        assert!(game_board
            .hit(&table.game, game_board.slot(inert).unwrap().center())
            .is_none());
        let spot = Spot {
            zone: inert,
            index: 0,
        };
        assert!(table.lift(spot).is_none());
        table.activate(spot);
        assert_ne!(table.focus.zone, inert);
    }
    let first = point_on(&table, &game_board, tableau[0]);
    let wrong = point_on(&table, &game_board, tableau[2]);
    assert!(!table.game.can_apply(Action::Pair(first.zone, wrong.zone)));
    assert_eq!(table.lift(first), Some((first.zone, first.index)));
    table.activate(first);
    table.activate(wrong);
    assert_eq!(table.selected, Some(first));
    table.draw();
    assert_eq!(table.selected, Some(first));
    assert_eq!(table.game.move_count(), 0);
    table.cancel();

    let king = point_on(&table, &game_board, tableau[1]);
    assert!(table.game.can_apply(Action::Remove(king.zone)));
    table.transfer(king, king);
    assert_eq!(table.game.move_count(), 0);
    assert!(table.selected.is_none());

    let mut removed = 0;
    for (i, slots) in WIN.iter().enumerate() {
        let previous = table.game.clone();
        let source = point_on(&table, &game_board, tableau[slots[0]]);
        if let [_, target] = *slots {
            let target = point_on(&table, &game_board, tableau[*target]);
            assert!(table.game.can_apply(Action::Pair(source.zone, target.zone)));
            if i % 2 == 0 {
                // A reversed drag records the same ordered pair as the engine.
                table.transfer(target, source);
            } else {
                table.activate(source);
                table.activate(target);
            }
        } else {
            assert!(table.game.can_apply(Action::Remove(source.zone)));
            let offset = table.ordinal(source) as i32 - table.ordinal(table.focus) as i32;
            table.change_pile(offset);
            assert_eq!(table.focus, source);
            table.activate(table.focus);
        }
        removed += slots.len();
        assert_eq!(table.game.move_count(), i + 1);
        assert_eq!(table.game.zone(discard).len(), removed);
        assert_eq!(
            table.game.zone(reserve).len(),
            42_usize.saturating_sub(removed)
        );
        assert!(table.selected.is_none());
        if removed <= 42 {
            assert!(tableau.iter().all(|&zone| {
                let cards = table.game.zone(zone);
                cards.len() == 1 && cards[0].face_up
            }));
        }
        if i == 2 {
            let saved = table.save()?;
            assert_eq!(
                saved.actions,
                [
                    Action::Remove(tableau[1]),
                    Action::Remove(tableau[7]),
                    Action::Pair(tableau[1], tableau[3])
                ]
            );
            let round_trip = SaveGame::decode(&saved.encode().unwrap()).unwrap();
            let resumed = GenericTable::from_save(round_trip, &history)?;
            assert_eq!(resumed.game, table.game);
            assert_eq!(resumed.save()?.attempt, saved.attempt);
            let refilled = table.game.clone();
            table = resumed;
            table.undo();
            assert_eq!(table.game, previous);
            table.redo();
            assert_eq!(table.game, refilled);
        }
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert_eq!(
        table
            .game
            .zone(discard)
            .iter()
            .map(|card| card.instance.0)
            .collect::<BTreeSet<_>>(),
        (0..52).collect()
    );
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, WIN.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    Ok(())
}

#[test]
fn thirteens_has_ten_hittable_slots_and_two_inert_piles_at_narrow_and_wide_sizes(
) -> std::io::Result<()> {
    let table = GenericTable::new(THIRTEENS, 0)?;
    let tableau = table.game.spec().zones_of(ZoneRole::Tableau);
    let reserve = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let discard = table.game.spec().first_of(ZoneRole::Discard).unwrap();
    let game_board = GenericBoard::for_game(&table.game);
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        let rects: Vec<_> = tableau
            .iter()
            .map(|&pile| game_board.slot(pile).unwrap())
            .collect();
        assert_eq!(rects.len(), 10);
        assert!(rects
            .windows(2)
            .all(|pair| pair[0].right() < pair[1].left()));
        for &zone in tableau.iter().chain(&[reserve, discard]) {
            let rect = game_board.slot(zone).unwrap();
            let physical = vec2((rect.center().x - left) * scale, rect.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            let pointer = vec2(physical.x / scale + left, physical.y / scale);
            assert_eq!(
                game_board.hit(&table.game, pointer).map(|hit| hit.zone),
                tableau.contains(&zone).then_some(zone)
            );
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}
