use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        golf::{GOLF_NON_WRAPPING, GOLF_RUSH},
        registry,
        save::SaveGame,
        Action, Game as _, Outcome, ZoneId, ZoneRole,
    },
    Rank,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn golf_rush_wins_the_open_staircase_and_keeps_unused_stock() -> std::io::Result<()> {
    // Seven indicates a stock draw; all other entries select a column.
    const WIN: [usize; 49] = [
        7, 2, 7, 7, 0, 7, 7, 2, 7, 7, 7, 4, 7, 5, 7, 4, 7, 7, 5, 7, 4, 7, 6, 6, 7, 6, 5, 6, 3, 1,
        4, 2, 6, 7, 7, 3, 5, 6, 7, 7, 1, 4, 5, 5, 7, 7, 3, 6, 3,
    ];
    let mut table = GenericTable::new(GOLF_RUSH, 1)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), GOLF_RUSH);
    assert!(!board.places_own_zones());
    assert_eq!(
        (
            columns.len(),
            table.game.zone(stock).len(),
            table.game.zone(waste).len()
        ),
        (7, 23, 1)
    );
    for (i, &zone) in columns.iter().enumerate() {
        let pile = table.game.zone(zone);
        assert!(pile.iter().all(|card| card.face_up));
        assert_eq!(pile.len(), i + 1);
        assert_eq!(top(&table, &board, zone).index, i);
    }
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    assert!(table.game.zone(waste)[0].face_up);
    assert!(table.game.check(one(columns[2], columns[4])).is_err());
    assert!(table.game.check(one(waste, columns[0])).is_err());
    assert!(table
        .lift(Spot {
            zone: columns[2],
            index: 1
        })
        .is_none());
    let original = registry::lookup_str(GOLF_NON_WRAPPING).unwrap().start(1);
    let original = original.unwrap();
    assert_eq!(
        original
            .spec()
            .zones_of(ZoneRole::Tableau)
            .iter()
            .map(|&z| original.zone(z).len())
            .collect::<Vec<_>>(),
        vec![5; 7]
    );

    let mut before_last = None;
    let mut checkpoint = None;
    for (step, &movement) in WIN.iter().enumerate() {
        if step + 1 == WIN.len() {
            before_last = Some(table.game.clone());
            checkpoint = Some(SaveGame::decode(&table.save()?.encode().unwrap()).unwrap());
        }
        let target = table.game.zone(waste).last().unwrap().card.rank;
        match step {
            1 => {
                assert_eq!(target, Rank::King);
                assert_eq!(
                    table.game.zone(columns[movement]).last().unwrap().card.rank,
                    Rank::Queen
                );
            }
            3 => {
                assert_eq!(target, Rank::King);
                assert_eq!(
                    table.game.zone(columns[2]).last().unwrap().card.rank,
                    Rank::Ace
                );
                assert!(table.game.check(one(columns[2], waste)).is_err());
            }
            6 => {
                assert!(table.game.zone(columns[0]).is_empty());
                assert!(table.game.check(one(columns[1], columns[0])).is_err());
            }
            33 => {
                assert_eq!(target, Rank::Ace);
                assert_eq!(
                    table.game.zone(columns[5]).last().unwrap().card.rank,
                    Rank::King
                );
                assert!(table.game.check(one(columns[5], waste)).is_err());
            }
            36 => {
                assert_eq!(target, Rank::Queen);
                assert_eq!(
                    table.game.zone(columns[movement]).last().unwrap().card.rank,
                    Rank::King
                );
            }
            _ => {}
        }
        if movement == 7 {
            table.activate(top(&table, &board, stock));
        } else {
            table.transfer(
                top(&table, &board, columns[movement]),
                top(&table, &board, waste),
            );
        }
        assert_eq!(table.game.move_count(), step + 1);
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert_eq!(table.game.zone(stock).len(), 2);
    assert_eq!(table.game.zone(waste).len(), 50);
    assert!(columns.iter().all(|&zone| table.game.zone(zone).is_empty()));

    let history = History::new(
        std::env::temp_dir().join(format!("solgame-golf-rush-{}", std::process::id())),
    );
    let mut resumed = GenericTable::from_save(checkpoint.unwrap(), &history)?;
    assert_eq!(resumed.game, before_last.unwrap());
    assert_eq!(resumed.game.outcome(), Outcome::Playing);
    let last = columns[*WIN.last().unwrap()];
    resumed.transfer(top(&resumed, &board, last), top(&resumed, &board, waste));
    assert_eq!(resumed.game, table.game);
    resumed.undo();
    assert_eq!(resumed.game.outcome(), Outcome::Playing);
    resumed.redo();
    assert_eq!(resumed.game.outcome(), Outcome::Won);
    let win = resumed.observe_win().unwrap();
    assert_eq!(win.moves, WIN.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    Ok(())
}
