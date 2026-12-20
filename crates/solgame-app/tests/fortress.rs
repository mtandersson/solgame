use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist,
    klondike::ALASKA,
    save::SaveGame,
    streets_and_alleys::{FORTRESS, STREETS_AND_ALLEYS},
    Action, Game as _, ZoneId, ZoneRole,
};

fn action(from: u16, count: u8, to: u16) -> Action {
    Action::Move {
        from: ZoneId(from),
        count,
        to: ZoneId(to),
    }
}

fn hit(table: &GenericTable, board: &GenericBoard, id: u16) -> Spot {
    let zone = ZoneId(id);
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let target = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(target.zone, zone);
    Spot {
        zone,
        index: target.index,
    }
}

fn transfer(table: &mut GenericTable, board: &GenericBoard, from: u16, to: u16) {
    let before = table.game.move_count();
    assert!(table.game.can_apply(action(from, 1, to)), "{from} -> {to}");
    table.transfer(hit(table, board, from), hit(table, board, to));
    assert_eq!(table.game.move_count(), before + 1);
}

#[test]
fn fortress_opens_the_whole_deck_and_moves_only_suited_neighbors() -> std::io::Result<()> {
    let mut table = GenericTable::new(FORTRESS, 0)?;
    let spec = table.game.spec();
    assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), 4);
    assert!(!table.has_stock());
    assert!(table.game.check(Action::Draw).is_err());
    let heights = [6, 6, 5, 5, 5, 5, 5, 5, 5, 5];
    let tops = [36, 46, 0, 15, 9, 44, 24, 14, 40, 8];
    let mut ids = std::collections::BTreeSet::new();
    for (i, zone) in spec.zones_of(ZoneRole::Tableau).into_iter().enumerate() {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), heights[i]);
        assert_eq!(pile.last().unwrap().instance.0, tops[i]);
        assert!(pile.iter().all(|c| c.face_up && ids.insert(c.instance.0)));
    }
    assert_eq!(ids, (0..52).collect());
    let geometry = GenericBoard::for_game(&table.game);
    let down = action(7, 1, 3);
    assert!(assist::hints(&table.game).contains(&down));
    assert!(table.game.check(action(8, 1, 3)).is_err());
    transfer(&mut table, &geometry, 7, 3);
    assert!(!table.game.can_lift(ZoneId(3), 2));
    assert!(table.game.check(action(3, 2, 7)).is_err());
    table.undo();
    transfer(&mut table, &geometry, 3, 7);
    assert_eq!(table.game.zone(ZoneId(7)).last().unwrap().instance.0, 15);
    let wrap = GenericTable::new(FORTRESS, 4)?;
    assert_eq!(wrap.game.zone(ZoneId(7)).last().unwrap().instance.0, 12);
    assert_eq!(wrap.game.zone(ZoneId(8)).last().unwrap().instance.0, 0);
    assert!(wrap.game.check(action(7, 1, 8)).is_err());
    assert!(wrap.game.check(action(8, 1, 7)).is_err());
    assert_eq!(
        GenericTable::new(STREETS_AND_ALLEYS, 0)?
            .game
            .spec()
            .zones_of(ZoneRole::Tableau)
            .len(),
        8
    );
    assert!(GenericTable::new(ALASKA, 0)?
        .game
        .view()
        .zones
        .iter()
        .flat_map(|z| z.cards)
        .any(|c| !c.face_up));
    Ok(())
}

#[test]
fn fortress_empty_column_accepts_non_king_and_checkpoint_replays() -> std::io::Result<()> {
    let mut table = GenericTable::new(FORTRESS, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    for (from, to) in [(2, 10), (3, 7), (4, 9), (4, 10), (4, 11), (4, 6), (4, 5)] {
        transfer(&mut table, &geometry, from, to);
    }
    assert!(table.game.zone(ZoneId(4)).is_empty());
    assert!(table.game.check(action(7, 2, 4)).is_err());
    assert!(table.game.check(action(10, 1, 4)).is_err());
    let before_gap = table.game.clone();
    let from = hit(&table, &geometry, 0);
    let to = hit(&table, &geometry, 4);
    table.change_pile(table.ordinal(from) as i32 - table.ordinal(table.focus) as i32);
    table.activate(table.focus);
    table.change_pile(table.ordinal(to) as i32 - table.ordinal(table.focus) as i32);
    table.activate(table.focus);
    assert_eq!(table.game.zone(ZoneId(4))[0].instance.0, 36);
    let after_gap = table.game.clone();
    table.undo();
    assert_eq!(table.game.view(), before_gap.view());
    table.redo();
    assert_eq!(table.game.view(), after_gap.view());
    let encoded = table.save()?.encode().unwrap();
    let save = SaveGame::decode(&encoded).unwrap();
    assert_eq!(save.deal.game.as_str(), FORTRESS);
    let history = History::new(std::env::temp_dir().join("solgame-fortress-test"));
    let restored = GenericTable::from_save(save, &history)?;
    assert_eq!(restored.game.view(), table.game.view());
    Ok(())
}

#[test]
fn fortress_shared_board_has_only_playable_columns_and_foundations() -> std::io::Result<()> {
    let table = GenericTable::new(FORTRESS, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(geometry.draw_order(&table.game).len(), 14);
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for id in 0..14 {
            let zone = ZoneId(id);
            let area = geometry
                .card_rects(&table.game, zone)
                .last()
                .copied()
                .unwrap_or_else(|| geometry.slot(zone).unwrap());
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            assert_eq!(hit(&table, &geometry, id).zone, zone);
            assert!(area.bottom() < board::TABLEAU_BOTTOM + board::extra_height());
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

// A complete deal, replayed through the real shared board and controller.
#[test]
fn fortress_seed_5_solves_and_can_undo_the_win() -> std::io::Result<()> {
    const WIN: &[(u16, u16)] = &[
        (5, 6),
        (4, 1),
        (4, 0),
        (5, 10),
        (4, 2),
        (4, 5),
        (4, 3),
        (6, 4),
        (6, 5),
        (4, 5),
        (8, 2),
        (7, 4),
        (7, 8),
        (7, 2),
        (7, 5),
        (7, 5),
        (3, 7),
        (3, 2),
        (7, 2),
        (1, 7),
        (1, 3),
        (7, 3),
        (2, 7),
        (2, 7),
        (2, 7),
        (2, 7),
        (2, 7),
        (2, 7),
        (1, 7),
        (6, 5),
        (1, 6),
        (9, 6),
        (1, 6),
        (1, 7),
        (1, 0),
        (3, 1),
        (3, 1),
        (3, 1),
        (3, 2),
        (3, 12),
        (9, 10),
        (3, 10),
        (8, 3),
        (8, 3),
        (8, 3),
        (8, 12),
        (8, 4),
        (9, 8),
        (9, 12),
        (9, 12),
        (2, 9),
        (2, 9),
        (7, 12),
        (7, 12),
        (7, 12),
        (7, 12),
        (7, 12),
        (7, 12),
        (7, 12),
        (7, 12),
        (2, 7),
        (2, 10),
        (2, 11),
        (5, 11),
        (5, 11),
        (5, 11),
        (5, 11),
        (5, 11),
        (5, 11),
        (4, 10),
        (4, 10),
        (5, 11),
        (5, 10),
        (5, 12),
        (6, 2),
        (6, 2),
        (0, 4),
        (0, 5),
        (0, 5),
        (3, 10),
        (3, 10),
        (3, 10),
        (0, 4),
        (0, 1),
        (0, 3),
        (0, 13),
        (0, 10),
        (6, 2),
        (6, 13),
        (6, 10),
        (8, 10),
        (9, 11),
        (9, 11),
        (6, 11),
        (2, 13),
        (2, 13),
        (2, 13),
        (1, 13),
        (1, 13),
        (1, 13),
        (1, 13),
        (4, 13),
        (4, 13),
        (5, 0),
        (5, 13),
        (0, 13),
        (7, 11),
        (3, 11),
    ];
    let mut table = GenericTable::new(FORTRESS, 5)?;
    let geometry = GenericBoard::for_game(&table.game);
    for &(from, to) in WIN {
        transfer(&mut table, &geometry, from, to);
    }
    assert!(table.game.is_won());
    assert_eq!(table.observe_win().unwrap().moves, WIN.len() as u64);
    assert!(table
        .game
        .spec()
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .all(|z| table.game.zone(z).len() == 13));
    table.undo();
    assert!(!table.game.is_won());
    table.redo();
    assert!(table.game.is_won());
    Ok(())
}
