use solgame_app::{generic_board::GenericBoard, generic_table::GenericTable, history::History};
use solgame_core::engine::{
    fan::{BEAR_RIVER, LA_BELLE_LUCIE, SCOTCH_PATIENCE, SUPER_FLOWER_GARDEN},
    save::SaveGame,
    Action, Game as _, ZoneId, ZoneRole,
};

fn move_one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, count: 1, to }
}

#[test]
fn shared_fan_profiles_open_their_own_table_and_expose_every_pile() -> std::io::Result<()> {
    for id in [
        LA_BELLE_LUCIE,
        SCOTCH_PATIENCE,
        SUPER_FLOWER_GARDEN,
        BEAR_RIVER,
    ] {
        let table = GenericTable::new(id, 0)?;
        let game = &table.game;
        let spec = game.spec();
        let fans = spec.zones_of(ZoneRole::Tableau);
        let homes = spec.zones_of(ZoneRole::Foundation);
        assert_eq!(game.deal_id().game.as_str(), id);
        assert_eq!(fans.len(), 18);
        let heights: Vec<_> = fans.iter().map(|&fan| game.zone(fan).len()).collect();
        let expected = if id == BEAR_RIVER {
            [vec![3; 15], vec![2; 3]].concat()
        } else {
            [vec![3; 17], vec![1]].concat()
        };
        assert_eq!(heights, expected);
        assert_eq!(homes.len(), 4);
        assert_eq!(
            homes
                .iter()
                .map(|&home| game.zone(home).len())
                .sum::<usize>(),
            usize::from(id == BEAR_RIVER)
        );
        assert_eq!(
            spec.manual_redeal_limit(),
            matches!(id, LA_BELLE_LUCIE | SUPER_FLOWER_GARDEN).then_some(2)
        );
        let board = GenericBoard::for_game(game);
        for &zone in fans.iter().chain(&homes) {
            assert!(game.zone(zone).iter().all(|card| card.face_up));
            let hit_rect = board
                .card_rects(game, zone)
                .last()
                .copied()
                .unwrap_or_else(|| board.slot(zone).expect("desktop pile has a slot"));
            assert_eq!(
                board.hit(game, hit_rect.center()).map(|hit| hit.zone),
                Some(zone)
            );
        }
    }
    Ok(())
}

#[test]
fn full_deck_fans_distinguish_suited_and_rank_only_moves() -> std::io::Result<()> {
    // All four variants share the engine but their links must not collapse into aliases.
    let mut witnesses = [false; 3];
    for seed in 0..64 {
        for (index, id) in [LA_BELLE_LUCIE, SCOTCH_PATIENCE, SUPER_FLOWER_GARDEN]
            .into_iter()
            .enumerate()
        {
            let table = GenericTable::new(id, seed)?;
            let game = &table.game;
            let fans = game.spec().zones_of(ZoneRole::Tableau);
            for &from in &fans {
                for &to in &fans {
                    if from == to {
                        continue;
                    }
                    let card = game.zone(from).last().unwrap().card;
                    let top = game.zone(to).last().unwrap().card;
                    let descends = card.rank.value() + 1 == top.rank.value();
                    let suited = card.suit == top.suit;
                    assert_eq!(
                        game.can_apply(move_one(from, to)),
                        descends && (index != 0 || suited),
                        "{id} seed {seed}: {from:?} to {to:?}"
                    );
                    witnesses[index] |= descends && !suited;
                }
            }
        }
    }
    assert!(witnesses.into_iter().all(|witness| witness));
    Ok(())
}

#[test]
fn bear_river_checks_shared_rank_and_destination_capacity_then_replays() -> std::io::Result<()> {
    for seed in 0..32 {
        let mut table = GenericTable::new(BEAR_RIVER, seed)?;
        let game = &table.game;
        let fans = game.spec().zones_of(ZoneRole::Tableau);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        let anchor = homes
            .iter()
            .find_map(|&home| game.zone(home).first())
            .expect("dealt foundation base")
            .card;
        for &from in &fans {
            let card = game.zone(from).last().unwrap().card;
            for &to in &homes {
                let spec = &game.spec().zones[to.index()];
                let expected = spec.fixed_suit == Some(card.suit)
                    && if game.zone(to).is_empty() {
                        card.rank == anchor.rank
                    } else {
                        card.rank.value() == anchor.rank.value() % 13 + 1
                    };
                assert_eq!(game.can_apply(move_one(from, to)), expected);
            }
            for &to in &fans {
                let pile = game.zone(to);
                let top = pile.last().unwrap().card;
                let expected = from != to
                    && pile.len() < 3
                    && card.suit == top.suit
                    && matches!(card.rank.value().abs_diff(top.rank.value()), 1 | 12);
                assert_eq!(game.can_apply(move_one(from, to)), expected);
            }
        }
        let Some(Action::Move { from, to, .. }) = game.legal_actions().into_iter().next() else {
            continue;
        };
        let board = GenericBoard::for_game(game);
        let top = |zone| {
            let index = game.zone(zone).len().saturating_sub(1);
            let area = board
                .card_rects(game, zone)
                .get(index)
                .copied()
                .unwrap_or_else(|| board.slot(zone).unwrap());
            let hit = board.hit(game, area.center()).unwrap();
            assert_eq!(hit.zone, zone);
            solgame_app::generic_table::Spot {
                zone,
                index: hit.index,
            }
        };
        let from = top(from);
        let to = top(to);
        let opening: Vec<_> = table
            .game
            .view()
            .zones
            .iter()
            .map(|z| z.cards.to_vec())
            .collect();
        table.transfer(from, to);
        assert_eq!(table.game.move_count(), 1);
        let played: Vec<_> = table
            .game
            .view()
            .zones
            .iter()
            .map(|z| z.cards.to_vec())
            .collect();
        assert!(table.game.undo());
        assert_eq!(
            table
                .game
                .view()
                .zones
                .iter()
                .map(|z| z.cards.to_vec())
                .collect::<Vec<_>>(),
            opening
        );
        assert!(table.game.redo());
        let history = History::new(std::env::temp_dir().join("solgame-bear-river-test"));
        let save = table.save().unwrap().encode().unwrap();
        let restored = GenericTable::from_save(SaveGame::decode(&save).unwrap(), &history)?;
        assert_eq!(
            restored
                .game
                .view()
                .zones
                .iter()
                .map(|z| z.cards.to_vec())
                .collect::<Vec<_>>(),
            played
        );
        return Ok(());
    }
    panic!("expected a seeded Bear River opening move");
}

fn transfer_by_slot(table: &mut GenericTable, from: u16, to: u16) {
    let board = GenericBoard::for_game(&table.game);
    let at = |zone| {
        let area = board
            .card_rects(&table.game, zone)
            .last()
            .copied()
            .unwrap_or_else(|| board.slot(zone).unwrap());
        let hit = board.hit(&table.game, area.center()).unwrap();
        assert_eq!(hit.zone, zone);
        solgame_app::generic_table::Spot {
            zone,
            index: hit.index,
        }
    };
    let (from, to) = (at(ZoneId(from)), at(ZoneId(to)));
    let count = table.game.move_count();
    table.transfer(from, to);
    assert_eq!(table.game.move_count(), count + 1);
}

#[test]
fn bear_river_only_refills_a_fan_that_started_short() -> std::io::Result<()> {
    let mut table = GenericTable::new(BEAR_RIVER, 1)?;
    // Empty fan 0 (three cards at opening) and fan 17 (two cards at opening).
    for (from, to) in [
        (0, 16),
        (3, 15),
        (0, 3),
        (0, 21),
        (11, 19),
        (17, 20),
        (17, 11),
    ] {
        transfer_by_slot(&mut table, from, to);
    }
    assert!(table.game.zone(ZoneId(0)).is_empty());
    assert!(table.game.zone(ZoneId(17)).is_empty());
    let card = *table.game.zone(ZoneId(1)).last().unwrap();
    assert!(!table.game.can_apply(move_one(ZoneId(1), ZoneId(0))));
    assert!(table.game.can_apply(move_one(ZoneId(1), ZoneId(17))));
    transfer_by_slot(&mut table, 1, 17);
    assert_eq!(table.game.zone(ZoneId(17)), &[card]);
    assert!(table.game.undo());
    assert!(table.game.zone(ZoneId(17)).is_empty());
    assert!(table.game.redo());
    assert_eq!(table.game.zone(ZoneId(17)), &[card]);
    Ok(())
}

#[test]
fn la_belle_lucie_redeal_retains_homes_and_replays_identically() -> std::io::Result<()> {
    let mut table = GenericTable::new(LA_BELLE_LUCIE, 1)?;
    assert!(!table.game.can_apply(Action::Redeal));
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
        transfer_by_slot(&mut table, from, to);
    }
    assert_eq!(table.game.legal_actions(), vec![Action::Redeal]);
    let homes = table.game.spec().zones_of(ZoneRole::Foundation);
    let snapshot = |table: &GenericTable| {
        table
            .game
            .view()
            .zones
            .iter()
            .map(|z| z.cards.to_vec())
            .collect::<Vec<_>>()
    };
    let before = snapshot(&table);
    table.draw();
    assert_eq!(table.game.redeals_used(), 1);
    let after = snapshot(&table);
    for home in homes {
        assert_eq!(before[home.index()], after[home.index()]);
    }
    assert_ne!(before, after);
    assert!(table.game.undo());
    assert_eq!(table.game.redeals_used(), 0);
    assert_eq!(snapshot(&table), before);
    assert!(table.game.redo());
    assert_eq!(table.game.redeals_used(), 1);
    assert_eq!(snapshot(&table), after);
    let history = History::new(std::env::temp_dir().join("solgame-belle-lucie-redeal-test"));
    let save = table.save().unwrap().encode().unwrap();
    let restored = GenericTable::from_save(SaveGame::decode(&save).unwrap(), &history)?;
    assert_eq!(restored.game.redeals_used(), 1);
    assert_eq!(snapshot(&restored), after);
    Ok(())
}

fn play_shared_fan(table: &mut GenericTable, from: ZoneId, to: ZoneId, count: usize) {
    use macroquad::math::vec2;
    use solgame_app::generic_table::Spot;
    let board = GenericBoard::for_game(&table.game);
    let at = |zone, count| {
        let rects = board.card_rects(&table.game, zone);
        let index = rects.len().saturating_sub(count);
        let rect = rects
            .get(index)
            .copied()
            .unwrap_or_else(|| board.slot(zone).unwrap());
        let target = if count == 1 {
            rect.center()
        } else {
            vec2(rect.center().x, rect.y + 2.)
        };
        let hit = board.hit(&table.game, target).unwrap();
        assert_eq!((hit.zone, hit.index), (zone, index));
        Spot { zone, index }
    };
    let before = table.game.move_count();
    table.transfer(at(from, count), at(to, 1));
    assert_eq!(table.game.move_count(), before + 1);
}

fn replay_shared_fan(
    table: &GenericTable,
    initial: &solgame_core::engine::RuleGame,
) -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-box-ceiling-free-fan"));
    let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(save, &history)?;
    assert_eq!(resumed.game, table.game);
    for _ in 0..table.game.move_count() {
        resumed.undo();
    }
    assert_eq!(resumed.game, *initial);
    Ok(())
}

#[test]
fn three_fan_variants_open_all_piles_and_project_the_desktop_hits() -> std::io::Result<()> {
    use macroquad::math::vec2;
    use solgame_app::{board::set_visible_span, host::Projection};
    for id in ["box-fan", "ceiling-fan", "free-fan"] {
        let table = GenericTable::new(id, 0)?;
        let game = &table.game;
        let spec = game.spec();
        let fans = spec.zones_of(ZoneRole::Tableau);
        let homes = spec.zones_of(ZoneRole::Foundation);
        let cells = spec.zones_of(ZoneRole::Cell);
        let expected = if id == "box-fan" {
            vec![3; 16]
        } else {
            [vec![3; 17], vec![1]].concat()
        };
        assert_eq!(
            fans.iter()
                .map(|&pile| game.zone(pile).len())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(game
            .view()
            .zones
            .iter()
            .all(|z| z.cards.iter().all(|c| c.face_up)));
        assert_eq!(cells.len(), if id == "free-fan" { 2 } else { 0 });
        assert!(cells.iter().all(
            |&cell| game.zone(cell).is_empty() && spec.zones[cell.index()].capacity == Some(1)
        ));
        assert_eq!(homes.len(), 4);
        for home in homes {
            assert_eq!(game.zone(home).len(), usize::from(id == "box-fan"));
            if let Some(card) = game.zone(home).first() {
                assert_eq!(card.card.rank, solgame_core::Rank::Ace);
                assert_eq!(Some(card.card.suit), spec.zones[home.index()].fixed_suit);
            }
        }
        assert!(spec.first_of(ZoneRole::Stock).is_none());
        for screen in [vec2(640., 360.), vec2(1280., 720.)] {
            let projection = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
            let bounds = projection.bounds();
            set_visible_span(bounds.x, bounds.w);
            let board = GenericBoard::for_game(game);
            for zone in &game.view().zones {
                let area = board
                    .card_rects(game, zone.id)
                    .last()
                    .copied()
                    .unwrap_or_else(|| board.slot(zone.id).unwrap());
                let device = projection.device(area.center());
                assert!(
                    device.x > 0. && device.x < screen.x && device.y > 0. && device.y < screen.y,
                    "{id} {:?} {device:?}",
                    zone.id
                );
                assert_eq!(
                    board.hit(game, projection.logical(device)).unwrap().zone,
                    zone.id
                );
            }
        }
    }
    set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn fan_single_colour_runs_and_free_cell_capacity_remain_distinct() -> std::io::Result<()> {
    for (id, legal, illegal) in [("box-fan", 9, 13), ("ceiling-fan", 10, 14)] {
        let mut table = GenericTable::new(id, 0)?;
        let initial = table.game.clone();
        let fans = initial.spec().zones_of(ZoneRole::Tableau);
        assert_eq!(initial.zone(fans[0]).last().unwrap().instance.0, 30);
        assert_eq!(initial.zone(fans[legal]).last().unwrap().instance.0, 44);
        assert_eq!(initial.zone(fans[3]).last().unwrap().instance.0, 7);
        assert_eq!(initial.zone(fans[illegal]).last().unwrap().instance.0, 8);
        assert!(!initial.can_apply(move_one(fans[3], fans[illegal])));
        assert!(fans.iter().all(|&fan| !initial.can_lift(fan, 2)));
        play_shared_fan(&mut table, fans[0], fans[legal], 1);
        replay_shared_fan(&table, &initial)?;
    }

    let mut table = GenericTable::new("free-fan", 321)?;
    let initial = table.game.clone();
    let fans = initial.spec().zones_of(ZoneRole::Tableau);
    let cells = initial.spec().zones_of(ZoneRole::Cell);
    let packed = Action::Move {
        from: fans[3],
        to: fans[1],
        count: 3,
    };
    assert_eq!(
        initial
            .zone(fans[3])
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        [3, 2, 1]
    );
    assert_eq!(initial.zone(fans[1]).last().unwrap().instance.0, 4);
    assert!(table.game.can_apply(packed));
    assert_eq!(initial.zone(fans[0]).last().unwrap().instance.0, 37);
    play_shared_fan(&mut table, fans[0], cells[0], 1);
    assert!(!table.game.can_apply(packed));
    play_shared_fan(&mut table, cells[0], cells[1], 1);
    assert!(!table.game.can_apply(packed));
    replay_shared_fan(&table, &initial)?;

    let mut table = GenericTable::new("free-fan", 321)?;
    play_shared_fan(&mut table, fans[3], fans[1], 3);
    replay_shared_fan(&table, &initial)
}

#[test]
fn new_fans_allow_legal_single_foundation_takeback() -> std::io::Result<()> {
    for id in ["box-fan", "ceiling-fan", "free-fan"] {
        let mut witnessed = false;
        for seed in 0..128 {
            let mut table = GenericTable::new(id, seed)?;
            let initial = table.game.clone();
            let homes = initial.spec().zones_of(ZoneRole::Foundation);
            let fans = initial.spec().zones_of(ZoneRole::Tableau);
            if id != "box-fan" {
                let Some((from, home)) = fans.iter().find_map(|&fan| {
                    let card = initial.zone(fan).last()?.card;
                    let home = homes.iter().copied().find(|zone| {
                        initial.spec().zones[zone.index()].fixed_suit == Some(card.suit)
                    })?;
                    initial
                        .can_apply(move_one(fan, home))
                        .then_some((fan, home))
                }) else {
                    continue;
                };
                play_shared_fan(&mut table, from, home, 1);
            }
            if let Some((home, fan)) = homes.iter().find_map(|&home| {
                fans.iter()
                    .copied()
                    .find(|&fan| table.game.can_apply(move_one(home, fan)))
                    .map(|fan| (home, fan))
            }) {
                play_shared_fan(&mut table, home, fan, 1);
                replay_shared_fan(&table, &initial)?;
                witnessed = true;
                break;
            }
        }
        assert!(witnessed, "{id}");
    }
    Ok(())
}
