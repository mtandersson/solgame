use solgame_app::{generic_board::GenericBoard, generic_table::GenericTable, spec_game::SpecGame};
use solgame_core::{
    engine::{
        cell_games::DOUBLE_FREECELL_TRADITIONAL, save::SaveGame, Action, Game as _, MaxRun,
        ZoneRole,
    },
    Suit,
};

#[test]
fn traditional_double_freecell_uses_shared_board_and_checkpoint() -> std::io::Result<()> {
    let id = DOUBLE_FREECELL_TRADITIONAL;
    assert!(SpecGame::from_id(id).is_some());
    let mut table = GenericTable::new(id, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let cells = spec.zones_of(ZoneRole::Cell);
    let homes = spec.zones_of(ZoneRole::Foundation);
    let lengths: Vec<_> = cols.iter().map(|&z| table.game.zone(z).len()).collect();
    assert_eq!(lengths, [11, 11, 11, 11, 10, 10, 10, 10, 10, 10]);
    assert!(cols
        .iter()
        .all(|&z| table.game.zone(z).iter().all(|c| c.face_up)));
    assert_eq!(cells.len(), 8);
    assert!(cells
        .iter()
        .all(|z| spec.zones[z.index()].capacity == Some(1)));
    assert_eq!(homes.len(), 8);
    assert!(homes
        .iter()
        .all(|z| spec.zones[z.index()].capacity == Some(13)));
    for suit in Suit::ALL {
        assert_eq!(
            homes
                .iter()
                .filter(|z| spec.zones[z.index()].fixed_suit == Some(suit))
                .count(),
            2
        );
    }
    assert!(spec.zones_of(ZoneRole::Stock).is_empty());
    assert!(spec.rules.iter().any(|r| r.from == ZoneRole::Tableau
        && r.to == ZoneRole::Tableau
        && r.max_run == MaxRun::FreeCells));
    for (left, width) in [(0., 1000.), (-280., 1560.)] {
        solgame_app::board::set_visible_span(left, width);
        let board = GenericBoard::for_game(&table.game);
        for &zone in cols.iter().chain(&cells).chain(&homes) {
            let slot = board.slot(zone).unwrap();
            assert!(slot.x >= left && slot.right() <= left + width);
            let rect = board
                .card_rects(&table.game, zone)
                .last()
                .copied()
                .unwrap_or(slot);
            assert_eq!(board.hit(&table.game, rect.center()).unwrap().zone, zone);
        }
    }
    solgame_app::board::set_visible_span(0., 1000.);
    let before = table.game.clone();
    for (from, to) in [(cols[0], cells[7]), (cells[7], cells[0])] {
        table.execute(Action::Move { from, to, count: 1 }).unwrap();
    }
    let moved = table.game.clone();
    assert_eq!(
        SaveGame::decode(&table.save()?.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap(),
        moved
    );
    table.undo();
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.redo();
    table.redo();
    assert_eq!(table.game.view(), moved.view());
    Ok(())
}

#[test]
fn separate_homes_accept_both_copies_of_an_ace() -> std::io::Result<()> {
    for seed in 0..64 {
        let mut table = GenericTable::new(DOUBLE_FREECELL_TRADITIONAL, seed)?;
        let spec = table.game.spec();
        let cols = spec.zones_of(ZoneRole::Tableau);
        let cells = spec.zones_of(ZoneRole::Cell);
        let homes = spec.zones_of(ZoneRole::Foundation);
        for suit in Suit::ALL {
            let aces: Vec<_> = cols
                .iter()
                .filter_map(|&z| {
                    let pile = table.game.zone(z);
                    pile.iter()
                        .rev()
                        .position(|c| c.card.suit == suit && c.card.rank == solgame_core::Rank::Ace)
                        .map(|cover| (z, cover))
                })
                .collect();
            let [(a, ac), (b, bc)] = aces.as_slice() else {
                continue;
            };
            if ac + bc > cells.len() {
                continue;
            }
            let suit_homes: Vec<_> = homes
                .iter()
                .copied()
                .filter(|z| spec.zones[z.index()].fixed_suit == Some(suit))
                .collect();
            for (from, to) in std::iter::repeat_n(*a, *ac)
                .chain(std::iter::repeat_n(*b, *bc))
                .zip(cells)
            {
                table.execute(Action::Move { from, to, count: 1 }).unwrap();
            }
            table
                .execute(Action::Move {
                    from: *a,
                    to: suit_homes[0],
                    count: 1,
                })
                .unwrap();
            assert!(!table.game.can_apply(Action::Move {
                from: *b,
                to: suit_homes[0],
                count: 1
            }));
            table
                .execute(Action::Move {
                    from: *b,
                    to: suit_homes[1],
                    count: 1,
                })
                .unwrap();
            assert_eq!(table.game.zone(suit_homes[0]).len(), 1);
            assert_eq!(table.game.zone(suit_homes[1]).len(), 1);
            let restored = SaveGame::decode(&table.save()?.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap();
            assert_eq!(restored, table.game);
            return Ok(());
        }
    }
    panic!("expected reachable same-suit aces blocked by at most eight cards");
}
