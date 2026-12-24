mod shared;

use shared::top;
use std::collections::BTreeSet;

use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        assist, fourteen_out::FOURTEEN_OUT, save::SaveGame, Action, Game as _, Outcome, ZoneRole,
    },
    Rank,
};

#[test]
fn fourteen_out_wins_seed_two_through_twenty_six_pairs() -> std::io::Result<()> {
    const WIN: [(usize, usize); 26] = [
        (1, 8),
        (1, 8),
        (2, 8),
        (2, 5),
        (2, 5),
        (2, 3),
        (3, 10),
        (0, 10),
        (0, 4),
        (0, 1),
        (0, 8),
        (1, 11),
        (1, 6),
        (0, 6),
        (3, 9),
        (3, 7),
        (3, 5),
        (4, 11),
        (6, 10),
        (4, 6),
        (7, 10),
        (4, 7),
        (2, 7),
        (9, 11),
        (5, 9),
        (9, 11),
    ];
    let mut table = GenericTable::new(FOURTEEN_OUT, 2)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let board = GenericBoard::for_game(&table.game);
    let history = History::new(
        std::env::temp_dir().join(format!("solgame-fourteen-out-{}", std::process::id())),
    );
    assert_eq!(table.game.deal_id().game.as_str(), FOURTEEN_OUT);
    assert!(!table.has_stock());
    assert!(table.game.check(Action::Draw).is_err());
    let initial = table.game.clone();
    for (i, &column) in columns.iter().enumerate() {
        let pile = table.game.zone(column);
        assert!(pile.iter().all(|card| card.face_up));
        assert_eq!(pile.len(), if i < 4 { 5 } else { 4 });
    }
    let hints = assist::hints(&table.game);
    assert!(
        !hints.is_empty()
            && hints
                .iter()
                .all(|action| matches!(action, Action::Pair(..)))
    );
    let king = top(&table, &board, columns[9]);
    let ace = top(&table, &board, columns[7]);
    assert_eq!(table.game.zone(king.zone)[king.index].card.rank, Rank::King);
    assert_eq!(table.game.zone(ace.zone)[ace.index].card.rank, Rank::Ace);
    assert!(table.game.check(Action::Remove(king.zone)).is_err());
    table.activate(king);
    assert_eq!(table.game, initial);
    assert_eq!(table.selected, Some(king));
    table.draw();
    assert_eq!(table.selected, Some(king));
    table.transfer(king, king);
    assert_eq!(table.game, initial);
    assert!(table
        .lift(Spot {
            zone: king.zone,
            index: king.index - 1
        })
        .is_none());
    let invalid = [
        top(&table, &board, columns[0]),
        top(&table, &board, columns[6]),
    ];
    table.activate(invalid[0]);
    table.activate(invalid[1]);
    assert_eq!(table.selected, Some(invalid[0]));
    assert_eq!(table.game, initial);
    table.cancel();

    table.transfer(
        top(&table, &board, columns[5]),
        top(&table, &board, columns[11]),
    );
    assert_eq!(table.game.zone(discard).len(), 2);
    assert!(table
        .game
        .zone(discard)
        .iter()
        .all(|card| card.card.rank == Rank::Seven));
    table.change_pile(-2); // Pile 12 → 10, the King.
    assert_eq!(table.focus, king);
    table.activate(table.focus);
    table.change_pile(-2); // Pile 10 → 8, the Ace.
    assert_eq!(table.focus, ace);
    table.activate(table.focus);
    assert_eq!(table.game.zone(discard).len(), 4);
    table.undo();
    table.undo();
    assert_eq!(table.game, initial);

    for (step, (a, b)) in WIN.into_iter().enumerate() {
        let first = top(&table, &board, columns[a]);
        let second = top(&table, &board, columns[b]);
        if step % 2 == 0 {
            table.transfer(first, second);
        } else {
            table.activate(first);
            table.activate(second);
        }
        assert_eq!(table.game.move_count(), step + 1);
        assert_eq!(table.game.zone(discard).len(), 2 * (step + 1));
        if step == 12 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let mut resumed = GenericTable::from_save(saved, &history)?;
            assert_eq!(resumed.game, table.game);
            resumed.undo();
            assert_eq!(resumed.game.zone(discard).len(), 24);
            resumed.redo();
            assert_eq!(resumed.game, table.game);
            table = resumed;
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
    assert_eq!(win.moves, 26);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    Ok(())
}
