use solgame_app::generic_table::{GenericTable, Spot};
use solgame_core::engine::{
    save::SaveGame,
    spider::{RELAXED_SPIDER, WILL_O_THE_WISP},
    Action, Game as _, RuleGame, ZoneId, ZoneRole,
};

fn spot(game: &RuleGame, zone: ZoneId, count: usize) -> Spot {
    Spot {
        zone,
        index: game.zone(zone).len().saturating_sub(count),
    }
}

#[test]
fn opted_in_spider_variants_reveal_the_source_through_shared_transfer() -> std::io::Result<()> {
    let relaxed = [(4, 5), (7, 2), (7, 0), (7, 8), (7, 8), (7, 9)];
    let wisp = [(2, 0), (2, 1), (0, 1), (2, 3)];
    let cases: [(_, _, &[_], _, _, _); 2] = [
        (RELAXED_SPIDER, 5, &relaxed, 5, 1, 7),
        (WILL_O_THE_WISP, 3, &wisp, 3, 6, 2),
    ];
    for (id, seed, prefix, source, target, spare) in cases {
        let mut table = GenericTable::new(id, seed)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        for &(from, to) in prefix {
            table.transfer(
                spot(&table.game, columns[from], 1),
                spot(&table.game, columns[to], 1),
            );
        }
        assert_eq!(table.game.move_count(), prefix.len(), "{id} setup");
        let (from, to, spare) = (columns[source], columns[target], columns[spare]);
        let before = table.game.clone();
        let hidden = before.zone(from).len() - 3;
        assert!(!before.zone(from)[hidden].face_up);
        assert!(before.zone(spare).is_empty());
        assert_eq!(
            before.can_apply(Action::DealRow),
            id == RELAXED_SPIDER,
            "{id} stock policy with an empty column"
        );
        assert!(!before.can_apply(Action::Move { from, to, count: 2 }));
        let buffered = Action::CompoundMove { from, to, count: 2 };
        assert!(before.can_apply(buffered));
        assert!(!before.legal_actions().contains(&buffered));
        let bad = columns
            .iter()
            .copied()
            .find(|&col| {
                col != from
                    && col != to
                    && before.zone(col).last().is_some_and(|top| {
                        top.card.rank.value() != before.zone(from)[hidden + 1].card.rank.value() + 1
                    })
            })
            .unwrap();
        for rejected in [spare, bad] {
            table.transfer(spot(&table.game, from, 2), spot(&table.game, rejected, 1));
            assert_eq!(table.game, before, "{id} rejected drop changed state");
        }
        let mut proof = before.clone();
        for (from, to) in [(from, spare), (from, to), (spare, to)] {
            proof.apply(Action::Move { from, to, count: 1 }).unwrap();
        }
        table.transfer(spot(&table.game, from, 2), spot(&table.game, to, 1));
        assert_eq!(table.game.view(), proof.view(), "{id}");
        assert_eq!(table.game.move_count(), prefix.len() + 1);
        assert!(table.game.zone(from)[hidden].face_up);
        let saved = table.save()?;
        assert_eq!(saved.actions.last(), Some(&buffered));
        let replayed = SaveGame::decode(&saved.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap();
        assert_eq!(replayed, table.game);
        table.undo();
        assert_eq!(table.game.view(), before.view());
        assert_eq!(table.game.move_count(), prefix.len());
        table.redo();
        assert_eq!(table.game, replayed);
    }
    Ok(())
}
