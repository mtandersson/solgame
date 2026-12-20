use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        fan::{FAN, SHAMROCKS},
        save::SaveGame,
        Action, Game as _, ZoneId, ZoneRole,
    },
    Rank, Suit,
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
fn shamrocks_deal_stably_puts_every_king_first_without_changing_fan() -> std::io::Result<()> {
    for seed in 0..24 {
        let table = GenericTable::new(SHAMROCKS, seed)?;
        let ordinary = GenericTable::new(FAN, seed)?;
        let spec = table.game.spec();
        let geometry = GenericBoard::for_game(&table.game);
        let reference = GenericBoard::for_game(&ordinary.game);
        let fans = spec.zones_of(ZoneRole::Tableau);
        assert_eq!(fans.len(), 18);
        assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), 4);
        assert_eq!(table.game.deal_id().game.as_str(), SHAMROCKS);
        assert!(!table.has_stock());
        assert!(table.game.check(Action::Draw).is_err());
        let mut instances = std::collections::BTreeSet::new();
        for (i, &zone) in fans.iter().enumerate() {
            let cards = table.game.zone(zone);
            let mut expected = ordinary.game.zone(zone).to_vec();
            expected.sort_by_key(|card| card.card.rank != Rank::King);
            assert_eq!(cards, expected);
            assert_eq!(cards.len(), if i == 17 { 1 } else { 3 });
            assert!(cards
                .iter()
                .all(|card| card.face_up && instances.insert(card.instance.0)));
        }
        assert_eq!(instances.len(), 52);
        for n in 0..22 {
            let id = ZoneId(n);
            assert_eq!(geometry.slot(id), reference.slot(id));
            assert_eq!(top(&table, &geometry, id).zone, id);
        }
        if seed == 1 {
            let ids = |zone| {
                table
                    .game
                    .zone(zone)
                    .iter()
                    .map(|card| card.instance.0)
                    .collect::<Vec<_>>()
            };
            assert_eq!(ids(fans[5]), [25, 7, 11]);
            assert_eq!(ids(fans[11]), [38, 21, 43]);
        }
    }
    Ok(())
}

#[test]
fn shamrocks_builds_both_directions_but_seals_vacancies_and_limits_fan_size() -> std::io::Result<()>
{
    let mut table = GenericTable::new(SHAMROCKS, 1)?;
    let spec = table.game.spec();
    let fans = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let geometry = GenericBoard::for_game(&table.game);
    let ace = table.game.zone(fans[17])[0];
    assert_eq!((ace.card.rank, ace.card.suit), (Rank::Ace, Suit::Hearts));
    assert!(table.game.check(one(fans[17], bases[1])).is_err());
    table.activate(top(&table, &geometry, fans[17]));
    table.activate(top(&table, &geometry, bases[2]));
    assert_eq!(table.game.zone(bases[2]), &[ace]);
    assert!(table.game.zone(fans[17]).is_empty());
    assert!(table.game.check(one(fans[3], fans[17])).is_err());
    assert!(table.game.check(one(bases[2], fans[17])).is_err());
    table.undo();
    assert_eq!(table.game.zone(fans[17]), &[ace]);

    let two = *table.game.zone(fans[3]).last().unwrap();
    let three = *table.game.zone(fans[4]).last().unwrap();
    let four = *table.game.zone(fans[14]).last().unwrap();
    assert_eq!((two.card.rank, two.card.suit), (Rank::Two, Suit::Diamonds));
    assert_eq!(
        (three.card.rank, three.card.suit),
        (Rank::Three, Suit::Clubs)
    );
    assert_eq!(
        (four.card.rank, four.card.suit),
        (Rank::Four, Suit::Diamonds)
    );
    for col in [3, 4] {
        table.transfer(
            top(&table, &geometry, fans[col]),
            top(&table, &geometry, fans[17]),
        );
    }
    assert_eq!(table.game.zone(fans[17]), &[ace, two, three]);
    assert!(table.game.check(one(fans[14], fans[17])).is_err());
    assert!(table
        .lift(Spot {
            zone: fans[17],
            index: 1
        })
        .is_none());
    let state_before_descend = table.game.clone();
    assert_eq!(
        table.game.zone(fans[4]).last().unwrap().card.rank,
        Rank::Four
    );
    table.transfer(
        top(&table, &geometry, fans[17]),
        top(&table, &geometry, fans[4]),
    );
    assert_eq!(table.game.zone(fans[4]).last(), Some(&three));
    assert_eq!(table.game.zone(fans[17]), &[ace, two]);

    let history = History::new(std::env::temp_dir().join("solgame-shamrocks-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game, state_before_descend);
    restored.redo();
    assert_eq!(restored.game, table.game);

    let wrap = GenericTable::new(SHAMROCKS, 21)?;
    assert_eq!(
        wrap.game.zone(fans[10]).last().unwrap().card.rank,
        Rank::Ace
    );
    assert_eq!(wrap.game.zone(fans[17])[0].card.rank, Rank::King);
    assert!(wrap.game.check(one(fans[10], fans[17])).is_err());
    Ok(())
}

#[test]
fn shamrocks_seed_20_plays_all_cards_to_foundation() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (6, 18),
        (8, 20),
        (8, 19),
        (14, 19),
        (0, 6),
        (1, 17),
        (1, 21),
        (3, 0),
        (7, 17),
        (13, 1),
        (13, 19),
        (2, 1),
        (4, 13),
        (4, 18),
        (5, 18),
        (11, 18),
        (5, 18),
        (11, 19),
        (6, 19),
        (6, 18),
        (11, 21),
        (13, 21),
        (12, 21),
        (9, 21),
        (12, 19),
        (3, 19),
        (3, 20),
        (14, 18),
        (9, 18),
        (7, 18),
        (6, 18),
        (2, 18),
        (2, 18),
        (16, 20),
        (13, 20),
        (12, 20),
        (4, 20),
        (16, 21),
        (1, 21),
        (1, 19),
        (1, 20),
        (15, 20),
        (0, 7),
        (10, 0),
        (10, 19),
        (15, 19),
        (0, 19),
        (10, 19),
        (16, 19),
        (17, 5),
        (17, 20),
        (5, 20),
        (7, 20),
        (7, 20),
        (15, 20),
        (17, 21),
        (5, 21),
        (9, 21),
        (14, 21),
        (0, 21),
        (0, 18),
        (8, 21),
    ];
    let mut table = GenericTable::new(SHAMROCKS, 20)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-shamrocks-win-history"));
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
        }
        table.transfer(
            top(&table, &geometry, piles[from]),
            top(&table, &geometry, piles[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(table.game.is_won());
    assert!(piles[..18]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[18..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
