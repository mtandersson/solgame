use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        fan::{BEAR_RIVER, FAN},
        save::SaveGame,
        Action, Game as _, IllegalMove, ZoneId, ZoneRole,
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
fn fan_plays_suited_singles_and_only_kings_fill_vacancies() -> std::io::Result<()> {
    let mut table = GenericTable::new(FAN, 1)?;
    let spec = table.game.spec();
    let fans = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), FAN);
    assert_eq!((fans.len(), bases.len()), (18, 4));
    assert!(!table.has_stock());
    assert!(spec.first_of(ZoneRole::Waste).is_none());
    assert!(table.game.check(Action::Draw).is_err());
    assert!(fans[..17]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 3));
    assert_eq!(table.game.zone(fans[17]).len(), 1);
    let dealt: Vec<_> = fans
        .iter()
        .flat_map(|&zone| table.game.zone(zone))
        .collect();
    assert!(dealt.iter().all(|card| card.face_up));
    assert_eq!(
        dealt
            .iter()
            .map(|card| card.instance.0)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        52
    );
    let ace = table.game.zone(fans[17])[0];
    assert_eq!((ace.card.rank, ace.card.suit), (Rank::Ace, Suit::Hearts));
    assert!(table.game.check(one(fans[17], bases[1])).is_err());
    table.activate(top(&table, &board, fans[17]));
    table.activate(top(&table, &board, bases[2]));
    assert_eq!(table.game.zone(bases[2]), &[ace]);
    assert!(table.game.zone(fans[17]).is_empty());
    assert!(table.game.check(one(bases[2], fans[17])).is_err());
    assert!(table.game.check(one(fans[0], fans[17])).is_err());
    let king = *table.game.zone(fans[5]).last().unwrap();
    assert_eq!(
        (king.card.rank, king.card.suit),
        (Rank::King, Suit::Diamonds)
    );
    let before = table.game.clone();
    table.transfer(top(&table, &board, fans[5]), top(&table, &board, fans[17]));
    assert_eq!(table.game.zone(fans[17]), &[king]);
    table.undo();
    assert_eq!(table.game, before);
    table.redo();
    assert_eq!(table.game.zone(fans[17]), &[king]);
    let seven = *table.game.zone(fans[0]).last().unwrap();
    assert_eq!(
        (seven.card.rank, seven.card.suit),
        (Rank::Seven, Suit::Hearts)
    );
    assert!(table.game.check(one(fans[16], fans[13])).is_err());
    let before_build = table.game.clone();
    table.transfer(top(&table, &board, fans[0]), top(&table, &board, fans[13]));
    assert_eq!(table.game.zone(fans[13]).last(), Some(&seven));
    let overlaid = Spot {
        zone: fans[13],
        index: 2,
    };
    assert!(table.lift(overlaid).is_none());
    assert!(table.game.zone(fans[13]).len() == 4);
    let history = History::new(std::env::temp_dir().join("solgame-fan-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game, before_build);
    restored.redo();
    assert_eq!(restored.game, table.game);
    Ok(())
}

#[test]
fn fan_places_every_pile_in_distinct_onscreen_slots() -> std::io::Result<()> {
    let table = GenericTable::new(FAN, 1)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.spec().zones.len(), 22);
    assert!(geometry.places_own_zones());
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..22 {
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
fn fan_seed_23_wins_and_long_fans_leave_the_next_row_hittable() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (0, 18),
        (1, 18),
        (11, 21),
        (8, 21),
        (3, 12),
        (6, 8),
        (6, 17),
        (3, 6),
        (3, 8),
        (10, 8),
        (9, 10),
        (13, 3),
        (13, 18),
        (8, 18),
        (8, 18),
        (8, 18),
        (8, 18),
        (4, 18),
        (8, 21),
        (0, 13),
        (1, 8),
        (2, 4),
        (5, 1),
        (5, 2),
        (5, 20),
        (1, 20),
        (1, 20),
        (11, 1),
        (16, 3),
        (16, 3),
        (16, 19),
        (15, 19),
        (15, 19),
        (15, 20),
        (13, 20),
        (13, 20),
        (9, 20),
        (9, 2),
        (14, 2),
        (0, 2),
        (14, 2),
        (14, 19),
        (17, 19),
        (17, 19),
        (12, 19),
        (12, 19),
        (11, 19),
        (12, 20),
        (4, 20),
        (4, 20),
        (3, 20),
        (3, 20),
        (3, 20),
        (4, 18),
        (7, 18),
        (7, 12),
        (7, 19),
        (10, 19),
        (10, 19),
        (8, 19),
        (10, 21),
        (12, 21),
        (12, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (1, 21),
        (2, 18),
        (6, 18),
        (6, 18),
    ];
    let mut table = GenericTable::new(FAN, 23)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let board = GenericBoard::for_game(&table.game);
    let mut found_compressed_fan = false;
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        table.transfer(
            top(&table, &board, piles[from]),
            top(&table, &board, piles[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
        for col in 0..9 {
            let cards = board.card_rects(&table.game, piles[col]);
            let lower = board.slot(piles[9 + col]).unwrap();
            if let Some(last) = cards.last() {
                assert!(last.y + last.h < lower.y);
            }
            if cards.len() >= 5 {
                found_compressed_fan = true;
            }
            assert_eq!(top(&table, &board, piles[9 + col]).zone, piles[9 + col]);
        }
    }
    assert!(found_compressed_fan);
    assert!(table.game.is_won());
    assert!(piles[..18]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[18..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}

#[test]
fn bear_river_parks_only_in_short_fans_for_shared_input_and_replay() -> std::io::Result<()> {
    let (from, to, short, long) = (ZoneId(15), ZoneId(14), ZoneId(16), ZoneId(1));
    let prefix = [
        (1, 15),
        (4, 18),
        (1, 18),
        (1, 4),
        (16, 19),
        (17, 20),
        (16, 21),
        (14, 19),
        (14, 20),
    ];
    let compound = Action::CompoundMove { from, to, count: 2 };
    for drag in [false, true] {
        let mut table = GenericTable::new(BEAR_RIVER, 60)?;
        for (src, dst) in prefix {
            table.execute(one(ZoneId(src), ZoneId(dst))).unwrap();
        }
        let before = table.game.clone();
        let before_count = before.move_count();
        assert!(short.index() > long.index());
        assert!(before.zone(long).is_empty() && before.zone(short).is_empty());
        assert_eq!(before.zone(to).len(), 1);
        assert_eq!(before.check(one(from, long)), Err(IllegalMove::DoesNotFit));
        assert_eq!(
            before.check(Action::CompoundMove {
                from,
                to: short,
                count: 2,
            }),
            Err(IllegalMove::RunTooLong)
        );
        assert!(!before.legal_actions().contains(&compound));
        let mut blocked = before.clone();
        blocked.apply(one(ZoneId(0), short)).unwrap();
        assert!(blocked.zone(long).is_empty());
        assert!(!blocked.can_lift_compound(from, 2));
        assert_eq!(blocked.check(compound), Err(IllegalMove::RunTooLong));

        let mut proof = before.clone();
        for action in [one(from, short), one(from, to), one(short, to)] {
            proof.apply(action).unwrap();
        }
        let board = GenericBoard::for_game(&table.game);
        let index = before.zone(from).len() - 2;
        let area = board.card_rects(&table.game, from)[index];
        let hit = board
            .hit(&table.game, vec2(area.x + 4., area.y + 4.))
            .unwrap();
        assert_eq!((hit.zone, hit.index), (from, index));
        let source = Spot { zone: from, index };
        let target = top(&table, &board, to);
        assert_eq!(table.lift(source), Some((from, index)));
        if drag {
            table.transfer(source, target);
        } else {
            table.activate(source);
            table.activate(target);
        }

        assert_eq!(table.game.view(), proof.view());
        assert_eq!(table.game.move_count(), before_count + 1);
        assert_eq!(table.game.zone(to).len(), 3);
        assert!(table.game.zone(long).is_empty() && table.game.zone(short).is_empty());
        let saved = table.save()?;
        assert_eq!(saved.actions.last(), Some(&compound));
        let history = History::new(std::env::temp_dir().join("solgame-bear-river-history"));
        let mut restored = GenericTable::from_save(
            SaveGame::decode(&saved.encode().unwrap()).unwrap(),
            &history,
        )?;
        assert_eq!(restored.game, table.game);
        restored.undo();
        assert_eq!(restored.game.view(), before.view());
        restored.redo();
        assert_eq!(restored.game.view(), proof.view());
    }
    Ok(())
}

#[test]
fn bear_river_compound_move_cannot_overfill_a_three_card_fan() -> std::io::Result<()> {
    let mut table = GenericTable::new(BEAR_RIVER, 2)?;
    for (from, to) in [
        (8, 15),
        (8, 19),
        (3, 18),
        (2, 3),
        (16, 8),
        (9, 20),
        (16, 20),
    ] {
        table.execute(one(ZoneId(from), ZoneId(to))).unwrap();
    }
    let (from, to, spare) = (ZoneId(8), ZoneId(2), ZoneId(16));
    let before = table.game.clone();
    assert!(before.zone(spare).is_empty() && before.can_lift_compound(from, 2));
    assert_eq!(before.zone(to).len(), 2);

    let mut proof = before.clone();
    proof.apply(one(from, spare)).unwrap();
    proof.apply(one(from, to)).unwrap();
    assert_eq!(proof.zone(to).len(), 3);
    assert_eq!(proof.check(one(spare, to)), Err(IllegalMove::DoesNotFit));
    let compound = Action::CompoundMove { from, to, count: 2 };
    assert_eq!(table.execute(compound), Err(IllegalMove::DoesNotFit));
    assert_eq!(table.game, before);
    Ok(())
}
