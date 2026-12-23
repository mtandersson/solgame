use macroquad::math::vec2;
use solgame_app::{
    board::set_visible_span,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
    host::Projection,
};
use solgame_core::{
    engine::{assist, save::SaveGame, Action, Game as _, RuleGame, ZoneId, ZoneRole},
    Rank,
};
use std::sync::Arc;

fn mv(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}
fn hit(table: &GenericTable, zone: ZoneId, size: macroquad::math::Vec2) -> Spot {
    let projection = Projection::fit(size, vec2(1000., 685.), 0., 1., vec2(0., 0.));
    let bounds = projection.bounds();
    set_visible_span(bounds.x, bounds.w);
    let board = GenericBoard::for_game(&table.game);
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let device = projection.device(area.center());
    assert!(device.x > 0. && device.x < size.x && device.y > 0. && device.y < size.y);
    let point = board.hit(&table.game, projection.logical(device)).unwrap();
    assert_eq!(point.zone, zone);
    Spot {
        zone,
        index: point.index,
    }
}

#[test]
fn board_patience_keeps_initial_suited_rank_after_removing_the_seed() -> std::io::Result<()> {
    for size in [vec2(640., 360.), vec2(1280., 720.)] {
        let mut table = GenericTable::new("board-patience", 16)?;
        let initial = table.game.clone();
        let columns = initial.spec().zones_of(ZoneRole::Tableau);
        let homes = initial.spec().zones_of(ZoneRole::Foundation);
        assert_eq!(initial.initial_foundation_base(), Some(Rank::Five));
        assert_eq!(initial.zone(homes[3])[0].instance.0, 43);
        assert_eq!(
            columns
                .iter()
                .map(|&z| initial.zone(z).len())
                .collect::<Vec<_>>(),
            [6, 5, 5, 5, 5, 5, 5, 5, 5, 5]
        );
        assert_eq!(
            columns
                .iter()
                .map(|&z| initial.zone(z).last().unwrap().instance.0)
                .collect::<Vec<_>>(),
            [2, 38, 39, 26, 33, 16, 41, 30, 11, 50]
        );
        assert!(initial
            .view()
            .zones
            .iter()
            .all(|z| z.cards.iter().all(|c| c.face_up)));
        assert!(initial.spec().first_of(ZoneRole::Stock).is_none());
        for zone in initial.view().zones {
            hit(&table, zone.id, size);
        }
        assert!(initial.can_apply(mv(columns[1], columns[2])));
        assert!(initial.can_apply(mv(columns[2], columns[1])));
        assert!(assist::safe_foundation_action(&table.game).is_some());
        table.transfer(hit(&table, homes[3], size), hit(&table, columns[5], size));
        assert_eq!(table.game.move_count(), 1);
        assert!(homes.iter().all(|&z| table.game.zone(z).is_empty()));
        assert_eq!(table.game.initial_foundation_base(), Some(Rank::Five));
        assert!(!table.game.can_apply(mv(columns[0], homes[0])));
        assert!(!table.game.can_apply(mv(columns[7], homes[1])));
        assert!(table.game.can_apply(mv(columns[7], homes[2])));

        let history = History::new(std::env::temp_dir().join("solgame-board-patience-base"));
        let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
        let mut resumed = GenericTable::from_save(save, &history)?;
        assert_eq!(resumed.game, table.game);
        assert_eq!(resumed.game.initial_foundation_base(), Some(Rank::Five));
        resumed.transfer(
            hit(&resumed, columns[7], size),
            hit(&resumed, homes[2], size),
        );
        assert_eq!(resumed.game.move_count(), 2);
        resumed.undo();
        resumed.undo();
        assert_eq!(resumed.game, initial);
    }
    set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn initial_base_declarations_require_one_suited_opening_card() {
    let original = solgame_core::engine::supply::board_patience();
    let mut bad = original.as_ref().clone();
    bad.deal.remove(0);
    assert!(bad.validate().is_err());
    let mut bad = original.as_ref().clone();
    bad.deal.insert(
        1,
        solgame_core::engine::DealStep::OneEach {
            role: ZoneRole::Foundation,
            face_up: true,
        },
    );
    assert!(RuleGame::new(Arc::new(bad), 0).is_err());
}
