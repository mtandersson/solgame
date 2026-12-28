use solgame_app::geometry::vec2;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist,
    fan::{LA_BELLE_LUCIE, THREE_SHUFFLES_AND_A_DRAW},
    save::SaveGame,
    Action, Game as _, ZoneId,
};

fn click(table: &mut GenericTable, zone: u16, index: usize) {
    let board = GenericBoard::for_game(&table.game);
    let zone = ZoneId(zone);
    let rect = board
        .card_rects(&table.game, zone)
        .get(index)
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    // The upper strip is not covered by the card above it.
    let hit = board
        .hit(&table.game, vec2(rect.center().x, rect.y + 3.))
        .unwrap();
    assert_eq!((hit.zone, hit.index), (zone, index));
    table.activate(Spot {
        zone: hit.zone,
        index: hit.index,
    });
}

#[test]
fn desktop_draws_bottom_card_exactly_once_and_saves_the_privilege() -> std::io::Result<()> {
    let mut table = GenericTable::new(THREE_SHUFFLES_AND_A_DRAW, 9)?;
    let fan = ZoneId(1);
    let home = ZoneId(18);
    let first = Action::ExtractBuried {
        from: fan,
        index: 0,
        to: home,
    };
    let second = Action::ExtractBuried {
        from: ZoneId(16),
        index: 1,
        to: ZoneId(19),
    };
    let wrong = Action::ExtractBuried {
        from: fan,
        index: 0,
        to: ZoneId(19),
    };
    let exposed = Action::ExtractBuried {
        from: fan,
        index: 2,
        to: home,
    };
    assert!(table.game.legal_actions().contains(&first));
    assert!(table.game.legal_actions().contains(&second));
    assert!(!table.game.can_apply(exposed));
    assert!(!GenericTable::new(LA_BELLE_LUCIE, 9)?.game.can_apply(first));
    let before = table.game.clone();
    assert!(table.execute(wrong).is_err());
    assert_eq!(table.game, before);
    click(&mut table, 1, 0);
    click(&mut table, 19, 0);
    assert_eq!(table.game, before);
    assert!(table.game.remaining_buried_draw());
    assert_eq!(
        table.selected,
        Some(Spot {
            zone: fan,
            index: 0
        })
    );
    click(&mut table, 18, 0);
    assert_eq!(table.game.zone(fan), &before.zone(fan)[1..]);
    assert_eq!(table.game.zone(home), &before.zone(fan)[..1]);
    assert_eq!(table.game.move_count(), 1);
    assert!(!table.game.remaining_buried_draw());
    assert!(!table.game.can_apply(second));
    assert_eq!(table.save()?.actions, [first]);

    table.undo();
    assert!(table.game.can_apply(second));
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert!(!table.game.can_apply(second));
    let checkpoint = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let history = History::new(std::env::temp_dir().join("solgame-buried-draw-test"));
    let resumed = GenericTable::from_save(checkpoint, &history)?;
    assert_eq!(resumed.game.view(), table.game.view());
    assert!(!resumed.game.remaining_buried_draw());
    assert!(!resumed.game.can_apply(second));
    Ok(())
}

#[test]
fn optional_draw_does_not_block_redeal() -> std::io::Result<()> {
    let mut table = GenericTable::new(THREE_SHUFFLES_AND_A_DRAW, 1)?;
    // The same ordinary route that blocks La Belle Lucie.
    for (from, to) in [
        (2, 18),
        (5, 20),
        (10, 19),
        (12, 19),
        (1, 16),
        (4, 5),
        (4, 9),
        (6, 16),
        (6, 21),
        (0, 21),
        (2, 6),
        (2, 20),
        (8, 5),
        (3, 8),
        (3, 19),
        (3, 21),
        (12, 9),
        (13, 14),
        (4, 13),
        (15, 8),
        (15, 10),
        (15, 13),
        (17, 8),
    ] {
        table
            .execute(Action::Move {
                from: ZoneId(from),
                count: 1,
                to: ZoneId(to),
            })
            .unwrap();
    }
    assert!(table.game.remaining_buried_draw());
    assert!(table
        .game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::ExtractBuried { .. })));
    assert!(table.game.can_apply(Action::Redeal));
    // The draw cannot be had again, so a hint keeps it for last.
    assert_eq!(assist::hints(&table.game)[0], Action::Redeal);
    table.draw();
    assert_eq!(table.game.redeals_used(), 1);
    assert!(table.game.remaining_buried_draw());
    Ok(())
}
