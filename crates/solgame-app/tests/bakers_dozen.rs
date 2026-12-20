use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        bakers_dozen::BAKERS_DOZEN, freecell::BAKERS, save::SaveGame, Action, Game as _, ZoneId,
        ZoneRole,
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
fn bakers_dozen_deals_stable_kings_and_builds_singles_in_any_suit() -> std::io::Result<()> {
    let mut table = GenericTable::new(BAKERS_DOZEN, 0)?;
    let traditional_bakers_game = GenericTable::new(BAKERS, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let geometry = GenericBoard::for_game(&table.game);
    assert_ne!(
        table.game.deal_id().game,
        traditional_bakers_game.game.deal_id().game
    );
    assert_eq!((cols.len(), bases.len()), (13, 4));
    assert!(!table.has_stock());
    assert!(table.game.check(Action::Draw).is_err());
    let mut unique = std::collections::BTreeSet::new();
    for &zone in &cols {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 4);
        assert!(pile
            .iter()
            .all(|card| card.face_up && unique.insert(card.instance.0)));
        assert!(pile
            .iter()
            .skip_while(|card| card.card.rank == Rank::King)
            .all(|card| card.card.rank != Rank::King));
    }
    assert_eq!(unique.len(), 52);
    for (col, ids) in [(1, [12, 25, 17, 6]), (10, [38, 19, 37, 8])] {
        let card_ids: Vec<_> = table
            .game
            .zone(cols[col])
            .iter()
            .map(|card| card.instance.0)
            .collect();
        assert_eq!(card_ids, ids);
    }
    let topcard = |zone| table.game.zone(zone).last().unwrap().card;
    assert_eq!(
        (topcard(cols[5]).rank, topcard(cols[5]).suit),
        (Rank::Ten, Suit::Clubs)
    );
    assert_eq!(
        (topcard(cols[11]).rank, topcard(cols[11]).suit),
        (Rank::Jack, Suit::Hearts)
    );
    assert!(table.game.check(one(cols[0], cols[10])).is_err());
    assert!(table
        .game
        .check(Action::Move {
            from: cols[5],
            to: cols[11],
            count: 2
        })
        .is_err());

    let before = table.game.clone();
    table.transfer(
        top(&table, &geometry, cols[5]),
        top(&table, &geometry, cols[11]),
    );
    assert_eq!(
        table.game.zone(cols[11]).last().unwrap().card.suit,
        Suit::Clubs
    );
    assert!(table
        .lift(Spot {
            zone: cols[11],
            index: 3
        })
        .is_none());
    let after_build = table.game.clone();
    let history = History::new(std::env::temp_dir().join("solgame-bakers-dozen-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, after_build);
    resumed.undo();
    assert_eq!(resumed.game, before);
    resumed.redo();
    assert_eq!(resumed.game, after_build);
    table.undo();
    for target in [5, 5, 8, 2] {
        table.transfer(
            top(&table, &geometry, cols[0]),
            top(&table, &geometry, cols[target]),
        );
    }
    assert!(table.game.zone(cols[0]).is_empty());
    assert!(table.game.check(one(cols[5], cols[0])).is_err());
    assert!(table.game.check(one(cols[3], bases[1])).is_err());
    table.activate(top(&table, &geometry, cols[3]));
    table.activate(top(&table, &geometry, bases[0]));
    assert_eq!(
        table.game.zone(bases[0]).last().unwrap().card.rank,
        Rank::Ace
    );
    assert!(table.game.check(one(bases[0], cols[0])).is_err());
    Ok(())
}

#[test]
fn bakers_dozen_compact_board_keeps_every_column_and_foundation_accessible() -> std::io::Result<()>
{
    let table = GenericTable::new(BAKERS_DOZEN, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert!(!geometry.places_own_zones());
    for (width, height) in [(590_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..17 {
            let zone = ZoneId(n);
            let area = geometry.slot(zone).unwrap();
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            assert_eq!(top(&table, &geometry, zone).zone, zone);
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

#[test]
fn bakers_dozen_seed_29_plays_all_cards_to_foundation() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (8, 14),
        (10, 13),
        (1, 0),
        (0, 5),
        (5, 8),
        (2, 11),
        (2, 14),
        (5, 14),
        (5, 14),
        (11, 14),
        (0, 5),
        (3, 4),
        (3, 16),
        (10, 16),
        (4, 3),
        (4, 1),
        (1, 7),
        (6, 7),
        (8, 5),
        (8, 16),
        (8, 16),
        (0, 16),
        (5, 6),
        (9, 3),
        (3, 7),
        (6, 5),
        (7, 3),
        (11, 4),
        (11, 15),
        (5, 15),
        (5, 15),
        (5, 15),
        (12, 15),
        (4, 15),
        (12, 16),
        (4, 16),
        (10, 16),
        (7, 16),
        (7, 16),
        (1, 16),
        (10, 14),
        (9, 14),
        (3, 9),
        (7, 0),
        (0, 8),
        (3, 12),
        (6, 4),
        (7, 3),
        (7, 13),
        (4, 13),
        (4, 13),
        (2, 13),
        (2, 13),
        (6, 13),
        (6, 15),
        (7, 14),
        (9, 13),
        (9, 13),
        (9, 15),
        (3, 15),
        (3, 13),
        (1, 13),
        (0, 13),
        (5, 13),
        (12, 14),
        (12, 15),
        (0, 15),
        (11, 15),
        (1, 15),
        (11, 14),
        (8, 14),
        (8, 14),
        (4, 14),
        (12, 16),
        (3, 16),
    ];
    let mut table = GenericTable::new(BAKERS_DOZEN, 29)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-bakers-dozen-win"));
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
    assert!(piles[..13]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[13..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
