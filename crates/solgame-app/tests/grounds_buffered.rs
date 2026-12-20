use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::{
    save::SaveGame, spider::GROUNDS_FOR_A_DIVORCE, Action, Game as _, RuleGame, ZoneId, ZoneRole,
};

#[derive(Clone, Copy)]
struct Fixture {
    seed: u64,
    setup: &'static [(usize, usize, u8)],
    source: usize,
    spare: usize,
    target: usize,
}

fn spot(game: &RuleGame, zone: ZoneId, count: usize) -> Spot {
    Spot {
        zone,
        index: game.zone(zone).len().saturating_sub(count),
    }
}

#[test]
fn grounds_mixed_wrapped_and_nonwrapped_transfers_match_ordinary_moves() -> std::io::Result<()> {
    for case in [
        Fixture {
            seed: 12,
            setup: &[
                (8, 0, 1),
                (3, 1, 1),
                (3, 9, 1),
                (3, 4, 1),
                (3, 4, 1),
                (3, 7, 1),
            ],
            source: 0,
            spare: 3,
            target: 2,
        },
        Fixture {
            seed: 0,
            setup: &[(2, 4, 1), (3, 1, 2), (3, 1, 1), (3, 9, 1), (3, 6, 1)],
            source: 4,
            spare: 3,
            target: 7,
        },
    ] {
        let mut table = GenericTable::new(GROUNDS_FOR_A_DIVORCE, case.seed)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        for &(from, to, count) in case.setup {
            table
                .execute(Action::Move {
                    from: columns[from],
                    to: columns[to],
                    count,
                })
                .unwrap();
        }
        let (from, spare, to) = (
            columns[case.source],
            columns[case.spare],
            columns[case.target],
        );
        let before = table.game.clone();
        let top = before.zone(from);
        assert_ne!(top[top.len() - 2].card.suit, top[top.len() - 1].card.suit);
        if case.seed == 12 {
            use solgame_core::Rank;
            assert_eq!(top[top.len() - 2].card.rank, Rank::Ace);
            assert_eq!(top[top.len() - 1].card.rank, Rank::King);
        }
        let mut row = before.clone();
        let stock = row.spec().first_of(ZoneRole::Stock).unwrap();
        let stock_before = row.zone(stock).len();
        let gap_count = columns
            .iter()
            .filter(|&&col| row.zone(col).is_empty())
            .count();
        assert_eq!(gap_count, 1);
        row.apply(Action::DealRow).unwrap();
        assert!(row.zone(spare).is_empty());
        assert_eq!(row.zone(stock).len(), stock_before - 9);

        let buffered = Action::CompoundMove { from, to, count: 2 };
        assert!(!before.can_apply(Action::Move { from, to, count: 2 }));
        assert!(!before.can_apply(Action::CompoundMove {
            from,
            to: spare,
            count: 2
        }));
        assert!(!before.legal_actions().contains(&buffered));
        let mut proof = before.clone();
        for (src, dest) in [(from, spare), (from, to), (spare, to)] {
            proof
                .apply(Action::Move {
                    from: src,
                    to: dest,
                    count: 1,
                })
                .unwrap();
        }
        table.transfer(spot(&table.game, from, 2), spot(&table.game, spare, 1));
        assert_eq!(table.game, before);
        table.transfer(spot(&table.game, from, 2), spot(&table.game, to, 1));
        assert_eq!(table.game.view(), proof.view());
        assert_eq!(table.game.move_count(), case.setup.len() + 1);
        let saved = table.save()?;
        assert_eq!(saved.actions.last(), Some(&buffered));
        let replayed = SaveGame::decode(&saved.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap();
        assert_eq!(replayed, table.game);
        table.undo();
        assert_eq!(table.game.view(), before.view());
        table.redo();
        assert_eq!(table.game, replayed);
    }
    Ok(())
}
