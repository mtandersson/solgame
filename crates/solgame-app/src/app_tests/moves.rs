use super::*;

#[test]
fn shared_double_click_uses_exact_hit_and_independent_preferences() {
    for (home, tableau, expected) in [
        (Some(false), false, 0),
        (None, false, 1),
        (Some(true), true, 1),
        (Some(false), true, 1),
    ] {
        let mut t = GenericTable::new("klondike-draw1", 36).unwrap();
        let zones = t.game.spec().zones_of(ZoneRole::Tableau);
        let zone = zones[5];
        let board = GenericBoard::new(&t.game, generic_layout(&t));
        let point = board.card_rects(&t.game, zone).last().unwrap().center();
        let mut clicks = table_input::Clicks::default();
        let look = Appearance {
            double_foundation: home,
            double_tableau: tableau,
            right_foundation: Some(true),
            ..Appearance::default()
        };
        for at in [0., 0.15] {
            let spot = generic_hit(&t, point).unwrap();
            clicks.update(at, point, true, false);
            shared_click(&mut t, spot, point, &mut clicks, look);
        }
        assert_eq!(t.game.move_count(), expected);
        assert_eq!(
            t.game.zone(zones[1]).len(),
            if home == Some(false) && tableau { 3 } else { 2 }
        );
        if expected == 1 {
            t.undo();
            assert_eq!(t.game.zone(zone).len(), 6);
        }
    }
}

#[test]
fn shared_click_spends_buried_draw_on_the_exact_card() {
    use solgame_core::engine::fan::THREE_SHUFFLES_AND_A_DRAW;

    for input in InputStyle::ALL {
        let look = Appearance {
            input,
            ..Appearance::default()
        };
        let mut table = GenericTable::new(THREE_SHUFFLES_AND_A_DRAW, 9).unwrap();
        let board = GenericBoard::new(&table.game, generic_layout(&table));
        let from = ZoneId(1);
        let to = ZoneId(18);
        let ace = table.game.zone(from)[0];
        let card = board.card_rects(&table.game, from)[0];
        let buried_point = vec2(card.center().x, card.y + 3.);
        let target_point = board.slot(to).unwrap().center();
        let mut clicks = table_input::Clicks::default();
        let spot = generic_hit(&table, buried_point).unwrap();
        assert_eq!((spot.zone, spot.index), (from, 0));
        clicks.update(0., buried_point, true, false);
        shared_click(&mut table, spot, buried_point, &mut clicks, look);
        assert_eq!(table.selected, Some(spot));
        let target = generic_hit(&table, target_point).unwrap();
        assert_eq!(target.zone, to);
        clicks.update(1., target_point, true, false);
        shared_click(&mut table, target, target_point, &mut clicks, look);
        assert_eq!(table.game.zone(to), &[ace]);
        assert!(!table.game.remaining_buried_draw());
    }
}

#[cfg(test)]
#[test]
fn same_pile_king_drag_is_not_a_click_even_without_a_painted_held_card() {
    let table = GenericTable::new("thirteens", 0).unwrap();
    let start = vec2(100., 100.);
    assert!(generic_release_is_click(&table, Some(start), start, false));
    assert!(!generic_release_is_click(&table, Some(start), start, true));
    assert!(!generic_release_is_click(
        &table,
        Some(start),
        start + vec2(table_input::DRAG_DISTANCE + 1., 0.),
        false
    ));
}

#[cfg(test)]
#[test]
fn simple_simon_compound_move_uses_native_drag_and_enter_routes() {
    let (from, to, parked) = (ZoneId(0), ZoneId(8), ZoneId(9));
    let setup = EngineAction::Move {
        from: parked,
        to: from,
        count: 1,
    };
    let mixed = EngineAction::CompoundMove { from, to, count: 2 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new("simple-simon", 1).unwrap();
        active.execute(setup).unwrap();
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let source_cards = board.card_rects(&active.game, from);
        let start = source_cards[source_cards.len() - 2].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, target.zone), (from, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a visible mixed run should use the normal drag release"),
            }
        }
        assert_eq!(active.save().unwrap().actions, [setup, mixed]);
    }
}

#[cfg(test)]
#[test]
fn emperor_compound_uses_visible_drag_and_keyboard_with_exact_source_flip() -> std::io::Result<()> {
    use solgame_core::engine::{forty_thieves::EMPEROR, save::SaveGame, Event, ZoneRole};
    use solgame_core::{Rank, Suit};

    let history = History::new(std::env::temp_dir().join("solgame-emperor-compound-history"));
    let prep = [(2, 3), (0, 3), (0, 1), (0, 4), (9, 2), (9, 8), (0, 9)];
    let setup = |f, t| EngineAction::Move {
        from: f,
        count: 1,
        to: t,
    };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(EMPEROR, 25)?;
        let columns = active.game.spec().zones_of(ZoneRole::Tableau);
        let (from, to, buffer) = (columns[4], columns[3], columns[0]);
        for (f, t) in prep {
            active.execute(setup(columns[f], columns[t])).unwrap();
        }
        let before = active.game.clone();
        let old_save = active.save()?;
        let old_bytes = old_save.encode().unwrap();
        assert_eq!(before.deal_id().rules_revision, 1);
        assert!(old_bytes.ends_with(&[1, 10, 0, 19, 0, 1]));
        assert_eq!(
            SaveGame::decode(&old_bytes).unwrap().replay().unwrap(),
            before
        );
        let pile = before.zone(from);
        let at = pile.len() - 2;
        assert!(!pile[at - 1].face_up);
        assert_eq!(
            (pile[at].card.rank, pile[at].card.suit),
            (Rank::Four, Suit::Spades)
        );
        assert_eq!(
            (pile[at + 1].card.rank, pile[at + 1].card.suit),
            (Rank::Three, Suit::Diamonds)
        );
        assert!(before.zone(buffer).is_empty());
        assert_eq!(
            columns
                .iter()
                .filter(|&&id| before.zone(id).is_empty())
                .count(),
            1
        );
        assert!(!before.can_lift(from, 2));
        assert!(!before.can_lift_compound(from, 3));
        assert!(!before.can_apply(EngineAction::Move { from, to, count: 2 }));
        let compound = EngineAction::CompoundMove { from, to, count: 2 };
        assert!(before.can_apply(compound));
        assert!(!before.legal_actions().contains(&compound));
        // A different exposed run in the same legal position starts with
        // a red Queen, but the adjacent-rank King is also red.
        let wrong_from = columns[8];
        let wrong_to = columns[7];
        let wrong_pile = before.zone(wrong_from);
        let queen = wrong_pile[wrong_pile.len() - 2].card;
        let king = before.zone(wrong_to).last().unwrap().card;
        assert_eq!((queen.rank, queen.suit), (Rank::Queen, Suit::Hearts));
        assert_eq!((king.rank, king.suit), (Rank::King, Suit::Hearts));
        assert!(before.can_lift_compound(wrong_from, 2));
        assert!(!before.can_apply(EngineAction::CompoundMove {
            from: wrong_from,
            to: wrong_to,
            count: 2,
        }));
        assert!(!before.can_apply(EngineAction::CompoundMove {
            from,
            to: buffer,
            count: 2
        }));
        let mut no_buffer = before.clone();
        no_buffer.apply(setup(columns[1], buffer)).unwrap();
        assert!(!no_buffer.can_apply(compound));
        let mut primitive = before.clone();
        let _ = primitive.apply(setup(from, buffer)).unwrap();
        let middle = primitive.apply(setup(from, to)).unwrap();
        assert_eq!(
            middle,
            [
                Event::CardsMoved { from, to, count: 1 },
                Event::CardFlipped {
                    zone: from,
                    index: (at - 1) as u16,
                    face_up: true
                },
            ]
        );
        primitive.apply(setup(buffer, to)).unwrap();
        let mut atomic = before.clone();
        assert_eq!(
            atomic.apply(compound).unwrap(),
            [
                Event::CardsMoved { from, to, count: 2 },
                Event::CardFlipped {
                    zone: from,
                    index: (at - 1) as u16,
                    face_up: true
                },
            ]
        );
        for index in 0..before.spec().zones.len() {
            let zone = ZoneId(index as u16);
            assert_eq!(atomic.zone(zone), primitive.zone(zone));
        }

        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let start = board.card_rects(&active.game, from)[at].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, source.index, target.zone), (from, at, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a supported Emperor run should reach the shared drag release"),
            }
        }
        assert_eq!(active.game, atomic);
        let mut expected = old_save.actions;
        expected.push(compound);
        let bytes = active.save()?.encode().unwrap();
        assert!(bytes.ends_with(&[8, 14, 0, 13, 0, 2]));
        let saved = SaveGame::decode(&bytes).unwrap();
        assert_eq!(saved.actions, expected);
        let mut resumed = GenericTable::from_save(saved, &history)?;
        assert_eq!(resumed.game, active.game);
        resumed.undo();
        assert_eq!(resumed.game, before);
        assert!(!resumed.game.zone(from)[at - 1].face_up);
        resumed.redo();
        assert_eq!(resumed.game, atomic);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn maria_buffered_stack_uses_native_input_and_replays() -> std::io::Result<()> {
    use solgame_core::engine::{forty_thieves::MARIA, save::SaveGame, ZoneRole};
    use solgame_core::{Rank, Suit};

    let history = History::new(std::env::temp_dir().join("solgame-maria-buffered-history"));
    let step = |from, to| EngineAction::Move { from, to, count: 1 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(MARIA, 20)?;
        let columns = active.game.spec().zones_of(ZoneRole::Tableau);
        for to in [1, 0, 8, 7] {
            active.execute(step(columns[5], columns[to])).unwrap();
        }
        let (from, spare, to) = (columns[6], columns[5], columns[7]);
        let before = active.game.clone();
        let at = before.zone(from).len() - 2;
        for (c, rank, suit) in [
            (before.zone(from)[at].card, Rank::Jack, Suit::Hearts),
            (before.zone(from)[at + 1].card, Rank::Ten, Suit::Spades),
            (
                before.zone(to).last().unwrap().card,
                Rank::Queen,
                Suit::Spades,
            ),
        ] {
            assert_eq!((c.rank, c.suit), (rank, suit));
        }
        assert_eq!(
            columns
                .iter()
                .filter(|&&id| before.zone(id).is_empty())
                .count(),
            1
        );
        assert!(before.zone(spare).is_empty());
        let ordinary = EngineAction::Move { from, to, count: 2 };
        assert!(!before.can_apply(ordinary));
        let compound = EngineAction::CompoundMove { from, to, count: 2 };
        assert!(before.can_apply(compound));
        let mut proof = before.clone();
        for action in [step(from, spare), step(from, to), step(spare, to)] {
            proof.apply(action).unwrap();
        }
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let start = board.card_rects(&active.game, from)[at].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, source.index, target.zone), (from, at, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a supported Maria run should reach the shared drag release"),
            }
        }
        assert_eq!(active.game.view(), proof.view());
        let bytes = active.save()?.encode().unwrap();
        let save = SaveGame::decode(&bytes).unwrap();
        assert_eq!(save.actions.last(), Some(&compound));
        let mut resumed = GenericTable::from_save(save, &history)?;
        assert_eq!(resumed.game, active.game);
        resumed.undo();
        assert_eq!(resumed.game, before);
        resumed.redo();
        assert_eq!(resumed.game, active.game);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn castles_in_spain_uses_shared_drag_and_keyboard_with_source_reveal() -> std::io::Result<()> {
    use solgame_core::engine::{streets_and_alleys::CASTLES_IN_SPAIN, ZoneId};

    let (from, spare, to) = (ZoneId(5), ZoneId(10), ZoneId(12));
    let single = |from, to| EngineAction::Move { from, to, count: 1 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(CASTLES_IN_SPAIN, 50)?;
        for dest in [ZoneId(15), ZoneId(5), ZoneId(9), to] {
            active.execute(single(spare, dest)).unwrap();
        }
        let before = active.game.clone();
        let at = before.zone(from).len() - 2;
        assert!(!before.zone(from)[at - 1].face_up);
        let mut proof = before.clone();
        for action in [single(from, spare), single(from, to), single(spare, to)] {
            proof.apply(action).unwrap();
        }
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let start = board.card_rects(&active.game, from)[at].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, source.index, target.zone), (from, at, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a supported Castle run should reach the shared drag release"),
            }
        }
        assert_eq!(active.game.view(), proof.view());
        assert!(active.game.zone(from)[at - 1].face_up);
        assert_eq!(
            active.save()?.actions.last(),
            Some(&EngineAction::CompoundMove { from, to, count: 2 })
        );
        active.undo();
        assert_eq!(active.game.view(), before.view());
        active.redo();
        assert_eq!(active.game.view(), proof.view());
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn whitehead_uses_native_drag_and_enter_for_one_verified_buffered_move() -> std::io::Result<()> {
    use solgame_core::engine::save::SaveGame;
    use solgame_core::{Rank, Suit};

    let history = History::new(std::env::temp_dir().join("solgame-whitehead-buffered-history"));
    let step = |from, to| EngineAction::Move { from, to, count: 1 };

    for keyboard in [false, true] {
        let mut table = GenericTable::new("whitehead", 38)?;
        let columns = table.game.spec().zones_of(ZoneRole::Tableau);
        // From a genuine seeded deal, open the sole spare column by placing
        // the 10 of spades on the jack of clubs.
        table.transfer(column_spot(&table, 0, 0), column_spot(&table, 3, 3));
        assert_eq!(table.game.move_count(), 1);
        assert!(pile(&table, 0).is_empty());
        let before = table.game.clone();
        let source_column = before.zone(columns[3]);
        let index = source_column.len() - 2;
        let top = |column: usize| before.zone(columns[column]).last().unwrap().card;
        assert_eq!(
            (
                source_column[index].card.rank,
                source_column[index].card.suit
            ),
            (Rank::Jack, Suit::Clubs)
        );
        assert_eq!((top(3).rank, top(3).suit), (Rank::Ten, Suit::Spades));
        assert_eq!((top(4).rank, top(4).suit), (Rank::Queen, Suit::Clubs));
        assert_eq!(
            columns
                .iter()
                .filter(|&&id| before.zone(id).is_empty())
                .count(),
            1
        );

        let (from, to) = (columns[3], columns[4]);
        assert!(!before.can_apply(EngineAction::Move { from, to, count: 2 }));
        let compound = EngineAction::CompoundMove { from, to, count: 2 };
        assert!(before.can_apply(compound));
        assert!(!before.legal_actions().contains(&compound));
        assert!(!before.can_apply(EngineAction::CompoundMove {
            from,
            to: columns[0],
            count: 2,
        }));
        let spot = column_spot(&table, 3, index);
        assert!(!table.quick_move_at(spot, false, true));
        assert_eq!(table.game, before);

        let mut proof = before.clone();
        for action in [step(from, columns[0]), step(from, to), step(columns[0], to)] {
            proof.apply(action).unwrap();
        }
        let board = GenericBoard::new(&table.game, generic_layout(&table));
        let start = board.card_rects(&table.game, from)[index].point() + vec2(5., 5.);
        let end = board.card_rects(&table.game, to).last().unwrap().center();
        let source = generic_hit(&table, start).unwrap();
        let target = generic_hit(&table, end).unwrap();
        assert_eq!(source, spot);
        if keyboard {
            for at in [source, target] {
                table.focus = at;
                assert_eq!(
                    shared_keys(&mut table, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&table, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&table, p)
            }) {
                Some(Gesture::Transfer(source, target)) => table.transfer(source, target),
                _ => panic!("a Whitehead stack should reach the drag release"),
            }
        }
        assert_eq!(table.game.view(), proof.view());
        assert_eq!(table.game.move_count(), 2);
        let after = table.game.clone();
        let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
        assert_eq!(save.deal, before.deal_id());
        assert_eq!(save.actions.last(), Some(&compound));
        let mut resumed = GenericTable::from_save(save, &history)?;
        assert_eq!(resumed.game, after);
        resumed.undo();
        assert_eq!(resumed.game, before);
        resumed.redo();
        assert_eq!(resumed.game, after);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn wildflower_compound_drag_and_enter_keep_the_shared_replay_exact() -> std::io::Result<()> {
    use solgame_core::engine::{flower_garden::WILDFLOWER, save::SaveGame};
    // First 30 ordinary actions of the independently tested seed-7 win.
    let prefix = [
        (0, 1, 1),
        (0, 22, 1),
        (10, 22, 1),
        (5, 0, 1),
        (5, 22, 1),
        (4, 22, 1),
        (20, 22, 1),
        (8, 4, 1),
        (1, 4, 2),
        (1, 0, 1),
        (0, 3, 1),
        (2, 1, 1),
        (0, 2, 1),
        (0, 4, 1),
        (3, 4, 2),
        (0, 4, 1),
        (5, 0, 1),
        (5, 24, 1),
        (6, 24, 1),
        (13, 4, 1),
        (18, 4, 1),
        (1, 4, 1),
        (3, 1, 1),
        (3, 2, 1),
        (3, 22, 1),
        (19, 3, 1),
        (7, 3, 1),
        (0, 3, 1),
        (5, 0, 1),
        (5, 0, 1),
    ];
    let history = History::new(std::env::temp_dir().join("solgame-wildflower-compound-history"));
    let (from, to, buffer) = (ZoneId(2), ZoneId(0), ZoneId(5));
    let mixed = EngineAction::CompoundMove { from, to, count: 2 };
    for keyboard in [false, true] {
        let mut active = GenericTable::new(WILDFLOWER, 7)?;
        let mut piles = active.game.spec().zones_of(ZoneRole::Tableau);
        let bouquet = active.game.spec().zones_of(ZoneRole::Reserve);
        piles.extend(&bouquet);
        piles.extend(active.game.spec().zones_of(ZoneRole::Foundation));
        for (f, t, count) in prefix {
            active
                .execute(EngineAction::Move {
                    from: piles[f],
                    to: piles[t],
                    count,
                })
                .unwrap();
        }
        let previous = active.save()?;
        let old_bytes = previous.encode().unwrap();
        assert!(old_bytes.ends_with(&[1, 5, 0, 0, 0, 1]));
        assert_eq!(
            SaveGame::decode(&old_bytes).unwrap().replay().unwrap(),
            active.game
        );
        assert_eq!(active.game.deal_id().rules_revision, 1);
        assert!(!active
            .game
            .can_apply(EngineAction::Move { from, to, count: 2 }));
        assert!(active.game.can_apply(mixed));
        assert!(active.game.zone(buffer).is_empty());
        assert!(!active
            .game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, EngineAction::CompoundMove { .. })));
        let old = active.game.clone();
        let occupied_bouquet = bouquet
            .into_iter()
            .find(|&zone| !old.zone(zone).is_empty())
            .unwrap();
        for rejected in [
            EngineAction::CompoundMove {
                from,
                to: buffer,
                count: 2,
            },
            EngineAction::CompoundMove {
                from: occupied_bouquet,
                to,
                count: 1,
            },
            EngineAction::CompoundMove {
                from,
                to: occupied_bouquet,
                count: 2,
            },
        ] {
            assert!(active.execute(rejected).is_err());
            assert_eq!(active.game, old);
            assert_eq!(active.save()?.actions, previous.actions);
        }
        let mut primitive = old.clone();
        for (from, to) in [(from, buffer), (from, to), (buffer, to)] {
            primitive
                .apply(EngineAction::Move { from, to, count: 1 })
                .unwrap();
        }
        let board = GenericBoard::new(&active.game, generic_layout(&active));
        let source_cards = board.card_rects(&active.game, from);
        let start = source_cards[source_cards.len() - 2].point() + vec2(5., 5.);
        let end = board.card_rects(&active.game, to).last().unwrap().center();
        let source = generic_hit(&active, start).unwrap();
        let target = generic_hit(&active, end).unwrap();
        assert_eq!((source.zone, target.zone), (from, to));
        if keyboard {
            for spot in [source, target] {
                active.focus = spot;
                assert_eq!(
                    shared_keys(&mut active, |key| key == KeyCode::Enter, false),
                    PlayKeyEffect::ShowFocus
                );
            }
        } else {
            let lifted = generic_held(&active, source, start).unwrap();
            assert_eq!(lifted.rects().len(), 2);
            match release(Some((source, start)), end, Some(&lifted), |p| {
                generic_hit(&active, p)
            }) {
                Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                _ => panic!("a visible mixed run should use the normal drag release"),
            }
        }
        assert_eq!(active.game.view(), primitive.view());
        assert_eq!(active.game.move_count(), prefix.len() + 1);
        assert!(active.game.zone(buffer).is_empty());
        let saved = active.save()?;
        assert_eq!(saved.actions.last(), Some(&mixed));
        assert_eq!(&saved.actions[..prefix.len()], previous.actions.as_slice());
        let new_bytes = saved.encode().unwrap();
        assert!(new_bytes.ends_with(&[8, 2, 0, 0, 0, 2]));
        let mut restored =
            GenericTable::from_save(SaveGame::decode(&new_bytes).unwrap(), &history)?;
        assert_eq!(restored.game, active.game);
        restored.undo();
        assert_eq!(restored.game.view(), old.view());
        assert_eq!(restored.save()?.actions, previous.actions);
        restored.redo();
        assert_eq!(restored.game, active.game);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn mixed_spider_drags_and_enter_make_the_same_compound_move() {
    use solgame_app::history::History;
    use solgame_core::engine::Game as _;
    let prep = [
        (8, 4, 1),
        (8, 2, 1),
        (8, 4, 1),
        (8, 7, 1),
        (2, 3, 1),
        (8, 0, 1),
    ];
    let small = [(2, 3, 1), (0, 1, 1), (5, 3, 1)];
    let reveal = [(1, 3, 1), (1, 5, 1), (6, 1, 1), (6, 2, 1), (0, 6, 1)];
    let cases: [(_, _, &[_], _, _, _); 4] = [
        ("spider-2suit", 695, &prep, 4, 0, 8),
        ("spider-4suit", 695, &prep, 4, 0, 8),
        ("spiderette", 10, &small, 3, 1, 0),
        ("spiderette", 1, &reveal, 5, 2, 0),
    ];
    let history = History::new(
        std::env::temp_dir().join(format!("solgame-spider-compound-{}", std::process::id())),
    );
    for (id, seed, prefix, from, to, buffer) in cases {
        for keyboard in [false, true] {
            let mut active = GenericTable::new(id, seed).unwrap();
            for &(f, t, n) in prefix {
                carry(&mut active, f, n, t);
            }
            assert_eq!(active.game.move_count(), prefix.len());
            let old = active.game.clone();
            let mut primitive = old.clone();
            let columns = old.spec().zones_of(ZoneRole::Tableau);
            for (f, t) in [(from, buffer), (from, to), (buffer, to)] {
                primitive
                    .apply(EngineAction::Move {
                        from: columns[f],
                        count: 1,
                        to: columns[t],
                    })
                    .unwrap();
            }
            let index = pile(&active, from).len() - 2;
            let source = column_spot(&active, from, index);
            let target = column_spot(&active, to, pile(&active, to).len() - 1);
            let board = GenericBoard::new(&active.game, generic_layout(&active));
            let start = board.card_rects(&active.game, columns[from])[index].point() + vec2(5., 5.);
            let end = board
                .card_rects(&active.game, columns[to])
                .last()
                .unwrap()
                .center();
            assert_eq!(generic_hit(&active, start), Some(source));
            if keyboard {
                for spot in [source, target] {
                    active.focus = spot;
                    active.activate(spot);
                }
            } else {
                let held = generic_held(&active, source, start).unwrap();
                assert_eq!(held.rects().len(), 2);
                match release(Some((source, start)), end, Some(&held), |point| {
                    generic_hit(&active, point)
                }) {
                    Some(Gesture::Transfer(source, target)) => active.transfer(source, target),
                    _ => panic!("a visible mixed stack should reach the transfer"),
                }
            }
            for zone in &columns {
                assert_eq!(active.game.zone(*zone), primitive.zone(*zone), "{id}");
            }
            assert_eq!(active.game.move_count(), prefix.len() + 1);
            let saved = active.save().unwrap();
            assert!(matches!(
                saved.actions.last(),
                Some(EngineAction::CompoundMove { count: 2, .. })
            ));
            let mut resumed = GenericTable::from_save(saved, &history).unwrap();
            resumed.undo();
            assert_eq!(resumed.game.view(), old.view());
            resumed.redo();
            assert_eq!(resumed.game.view(), active.game.view());
        }
    }
}

#[cfg(test)]
#[test]
fn four_suit_drag_uses_the_registered_generic_run_predicate() {
    let mut table = GenericTable::new("spider-4suit", 42).unwrap();
    let only = column_spot(&table, 1, 5);
    assert!(generic_held(&table, only, Vec2::ZERO).is_some());
    carry(&mut table, 1, 1, 3);
    let mixed = column_spot(&table, 3, 5);
    assert!(generic_held(&table, mixed, Vec2::ZERO).is_none());
    carry(&mut table, 3, 2, 2);
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(pile(&table, 3).len(), 7);

    let mut table = GenericTable::new("spider-4suit", 0).unwrap();
    carry(&mut table, 3, 1, 1);
    let suited = column_spot(&table, 1, 5);
    assert!(generic_held(&table, suited, Vec2::ZERO).is_some());
    carry(&mut table, 1, 2, 4);
    let target = pile(&table, 4);
    assert_eq!(target.len(), 7);
    assert_eq!(target[5].card.suit, target[6].card.suit);
    assert_eq!(target[5].card.rank.value(), target[6].card.rank.value() + 1);
    assert_eq!(table.game.move_count(), 2);
}

#[test]
fn single_click_moves_once_preserves_ambiguity_and_undo() {
    let look = Appearance {
        single: true,
        ..Appearance::default()
    };
    let mut clicks = table_input::Clicks::default();
    let mut t = GenericTable::new("klondike-draw1", 5).unwrap();
    let original = t.game.clone();
    let spot = column_spot(&t, 2, 2);
    let p = GenericBoard::new(&t.game, generic_layout(&t)).card_rects(&t.game, spot.zone)
        [spot.index]
        .center();
    clicks.update(0., p, true, false);
    shared_click(&mut t, spot, p, &mut clicks, look);
    assert_eq!(t.game.move_count(), 1);
    clicks.update(0.1, p, true, false);
    assert!(clicks.repeats_move(0.1, p));
    assert!(!clicks.is_click());
    t.undo();
    assert_eq!(t.game.move_count(), 0);
    for i in 0..original.spec().zones.len() {
        let z = ZoneId(i as u16);
        assert_eq!(original.zone(z), t.game.zone(z));
    }
    let mut f = GenericTable::new("freecell", 5).unwrap();
    let spot = column_spot(&f, 3, 6);
    let point = GenericBoard::new(&f.game, generic_layout(&f)).card_rects(&f.game, spot.zone)
        [spot.index]
        .center();
    clicks.update(1., point, true, false);
    shared_click(&mut f, spot, point, &mut clicks, look);
    assert_eq!(f.selected, Some(spot));
    assert_eq!(f.game.move_count(), 0);
}

#[test]
fn single_click_shared_uses_only_exact_legal_target() {
    let mut t = GenericTable::new("klondike-draw1", 5).unwrap();
    let zone = t.game.spec().zones_of(ZoneRole::Tableau)[2];
    let point = GenericBoard::new(&t.game, generic_layout(&t))
        .card_rects(&t.game, zone)
        .last()
        .unwrap()
        .center();
    let mut clicks = table_input::Clicks::default();
    clicks.update(0., point, true, false);
    let spot = generic_hit(&t, point).unwrap();
    shared_click(
        &mut t,
        spot,
        point,
        &mut clicks,
        Appearance {
            single: true,
            ..Appearance::default()
        },
    );
    assert_eq!(t.game.move_count(), 1);
    assert!(t.selected.is_none());
}

/// Midnight Clover: the second press on the same fan raises the card, and a press
/// on another fan gives the choice up without blocking the clicks after it.
#[test]
fn shared_click_raises_a_covered_card_in_its_own_fan() {
    for input in InputStyle::ALL {
        let look = Appearance {
            input,
            ..Appearance::default()
        };
        let id = solgame_core::engine::registry::lookup_str("midnight-clover").unwrap();
        let mut table = GenericTable::new(id.id().as_str(), 3).unwrap();
        let board = GenericBoard::new(&table.game, generic_layout(&table));
        let mut clicks = table_input::Clicks::default();
        let mut press = |table: &mut GenericTable, zone: u16, index: usize, now: f64| {
            let card = board.card_rects(&table.game, ZoneId(zone))[index];
            let point = vec2(card.center().x, card.y + 3.);
            let spot = generic_hit(table, point).unwrap();
            assert_eq!((spot.zone, spot.index), (ZoneId(zone), index));
            clicks.update(now, point, true, false);
            shared_click(table, spot, point, &mut clicks, look);
        };
        let fan = table.game.zone(ZoneId(0)).to_vec();
        press(&mut table, 0, 0, 0.);
        press(&mut table, 1, 2, 5.);
        assert_eq!(table.selected, None);
        press(&mut table, 0, 0, 10.);
        assert!(table.selected.is_some() && table.game.remaining_buried_draw());
        press(&mut table, 0, 2, 15.);
        assert_eq!(table.game.zone(ZoneId(0)), [fan[1], fan[2], fan[0]]);
        assert!(!table.game.remaining_buried_draw());
    }
}

#[cfg(screen_reader)]
#[test]
fn rejected_click_after_tab_is_announced_even_on_the_same_pile() {
    let mut table = GenericTable::new("klondike-draw1", 42).unwrap();
    shared_keys(&mut table, |k| k == KeyCode::Tab, false);
    assert!(table.take_command());
    let focus = table.focus;
    assert_eq!(table.announcement(), "Waste, empty");
    let board = GenericBoard::new(&table.game, generic_layout(&table));
    let point = board.slot(focus.zone).unwrap().center();
    let mut clicks = table_input::Clicks::default();
    for at in [0., 1.] {
        clicks.update(at, point, true, false);
        let spot = generic_hit(&table, point).unwrap();
        shared_click(&mut table, spot, point, &mut clicks, Appearance::default());
        assert_eq!(table.focus, focus);
        assert!(table.take_command());
        assert_eq!(
            said(table.message, table.announcement()),
            "No face-up card here. Waste, empty"
        );
        assert!(!table.take_command());
    }
}

#[test]
fn a_press_on_an_empty_place_puts_the_next_card_there() {
    let mut table = GenericTable::new("poker-squares", 3).unwrap();
    let zones = table.game.spec().zones_of(ZoneRole::Tableau);
    let waste = table.game.spec().first_of(ZoneRole::Waste).unwrap();
    for zone in [zones[12], zones[3]] {
        let card = table.game.zone(waste)[0].card;
        table.activate(solgame_app::generic_table::Spot { zone, index: 0 });
        assert_eq!(table.game.zone(zone)[0].card, card);
        assert_eq!(table.game.zone(waste).len(), 1);
    }
    // A card that has its place stays there.
    let taken = table.game.zone(zones[12])[0].card;
    for zone in [zones[12], zones[0]] {
        table.activate(solgame_app::generic_table::Spot { zone, index: 0 });
    }
    assert_eq!(table.game.zone(zones[12])[0].card, taken);
    assert_eq!(table.game.move_count(), 3);
}

#[test]
fn two_presses_swap_two_cards_of_a_square() {
    let mut table = GenericTable::new("poker-shuffle", 3).unwrap();
    let zones = table.game.spec().zones_of(ZoneRole::Tableau);
    let card = |table: &GenericTable, zone| table.game.zone(zone)[0].card;
    let before = (card(&table, zones[2]), card(&table, zones[20]));
    for zone in [zones[2], zones[20]] {
        table.activate(solgame_app::generic_table::Spot { zone, index: 0 });
    }
    assert_eq!((card(&table, zones[20]), card(&table, zones[2])), before);
    assert_eq!(table.game.move_count(), 1);
}

#[test]
fn a_card_that_can_leave_in_two_ways_asks_for_a_second_press() {
    let press = |table: &mut GenericTable, zone| {
        table.activate(solgame_app::generic_table::Spot { zone, index: 0 });
    };
    let mut tried = 0;
    for seed in 1..40 {
        let mut table = GenericTable::new("push-pin", seed).unwrap();
        let actions = table.game.legal_actions();
        let pair = actions.iter().find_map(|action| match *action {
            EngineAction::Pair(a, b) if actions.contains(&EngineAction::Remove(a)) => Some((a, b)),
            _ => None,
        });
        let Some((a, b)) = pair else { continue };
        tried += 1;
        press(&mut table, a);
        assert_eq!(table.game.move_count(), 0);
        press(&mut table, a);
        assert_eq!(cards_in(&table, ZoneRole::Discard), 1);
        table.undo();
        press(&mut table, a);
        press(&mut table, b);
        assert_eq!(cards_in(&table, ZoneRole::Discard), 2);
        table.undo();
        // The same holds where cards are only dragged, or move with one click.
        for input in [InputStyle::Drag, Appearance::default().input] {
            let look = Appearance {
                input,
                single: true,
                ..Appearance::default()
            };
            let board = GenericBoard::new(&table.game, generic_layout(&table));
            let point = board.slot(a).unwrap().center();
            let mut clicks = table_input::Clicks::default();
            for (at, removed) in [(0., 0), (2., 1)] {
                clicks.update(at, point, true, false);
                let spot = generic_hit(&table, point).unwrap();
                shared_click(&mut table, spot, point, &mut clicks, look);
                assert_eq!(cards_in(&table, ZoneRole::Discard), removed);
            }
            table.undo();
        }
    }
    assert!(tried > 0);
}

#[test]
fn games_with_pairs_and_moves_take_both_by_presses_and_by_dragging() {
    let spot = |table: &GenericTable, zone| solgame_app::generic_table::Spot {
        zone,
        index: table.game.zone(zone).len().saturating_sub(1),
    };
    let mut done = [0; 3];
    for (id, seed) in (1..=40).flat_map(|seed| [("camelot", seed), ("crispy", seed)]) {
        let mut table = GenericTable::new(id, seed).unwrap();
        for step in 0..60_usize {
            let actions = table.game.legal_actions();
            let leaves = |a: &&EngineAction| !matches!(a, EngineAction::Fill);
            let plays: Vec<_> = actions.iter().filter(leaves).copied().collect();
            let Some(&action) = plays.get(step * 31 % plays.len().max(1)) else {
                if actions.is_empty() {
                    break;
                }
                table.draw();
                continue;
            };
            let mut expected = table.game.clone();
            expected.apply(action).unwrap();
            let (from, to) = match action {
                EngineAction::Move { from, to, .. } => (from, Some(to)),
                EngineAction::Pair(a, b) => (a, Some(b)),
                EngineAction::Remove(a) => (a, None),
                other => panic!("{other:?}"),
            };
            done[to.map_or(0, |to| 1 + usize::from(table.game.zone(to).is_empty()))] += 1;
            let ends = (spot(&table, from), to.map(|to| spot(&table, to)));
            let hit = generic_hit(&table, {
                let board = GenericBoard::new(&table.game, generic_layout(&table));
                board.slot(to.unwrap_or(from)).unwrap().center()
            });
            assert_eq!(hit.map(|spot| spot.zone), Some(to.unwrap_or(from)), "{id}");
            if let (Some(to), true) = (ends.1, step % 2 == 0) {
                table.transfer(ends.0, to);
            } else {
                table.activate(ends.0);
                ends.1.into_iter().for_each(|to| table.activate(to));
            }
            assert!(
                table.game.view() == expected.view(),
                "{id} {step} {action:?} {}",
                table.message
            );
        }
    }
    assert!(done.iter().all(|&count| count > 0), "{done:?}");
}

#[test]
fn a_column_drops_onto_the_card_that_only_it_covers() {
    let mut dropped = 0;
    for (id, seed) in (1..=30).flat_map(|seed| [("love-a-duck", seed), ("sarlacc", seed)]) {
        let mut table = GenericTable::new(id, seed).unwrap();
        for step in 0..40_usize {
            let actions = table.game.legal_actions();
            let drop = actions.iter().find_map(|action| match *action {
                EngineAction::Move { from, to, .. }
                    if table.game.spec().zones[to.index()].role == ZoneRole::Tableau
                        && table.game.is_covered(to) =>
                {
                    Some((*action, from, to))
                }
                _ => None,
            });
            if let Some((action, from, to)) = drop {
                let mut expected = table.game.clone();
                expected.apply(action).unwrap();
                let board = GenericBoard::new(&table.game, generic_layout(&table));
                // The strip that shows above the column which lies on it.
                let hit = |zone, last: bool| {
                    let rects = board.card_rects(&table.game, zone);
                    let rect = if last {
                        rects[rects.len() - 1]
                    } else {
                        rects[0]
                    };
                    let inside = [0.2, 0.5, 0.8].map(|x| rect.point() + vec2(rect.w * x, 6.));
                    let mut hits = inside.iter().filter_map(|&at| generic_hit(&table, at));
                    hits.find(|hit| hit.zone == zone).unwrap()
                };
                let (from, to) = (hit(from, false), hit(to, true));
                if step % 2 == 0 {
                    table.transfer(from, to);
                } else {
                    table.activate(from);
                    table.activate(to);
                }
                assert_eq!(table.game, expected, "{id}");
                dropped += 1;
            } else if let Some(&action) = actions.get(step * 31 % actions.len().max(1)) {
                table.execute(action).unwrap();
            }
        }
    }
    assert!(dropped > 10, "{dropped}");
}

fn cards_in(table: &GenericTable, role: ZoneRole) -> usize {
    let zone = table.game.spec().first_of(role).unwrap();
    table.game.zone(zone).len()
}

/// Drag along the arrow of a hint. Nothing if the drag plays that hint.
fn drag_along(table: &mut GenericTable, hint: EngineAction) -> Option<&'static str> {
    let layout = generic_layout(table);
    let spots = crate::ui::table::hint_rects(&table.game, layout, None, hint);
    let (first, last) = (spots[0], spots[spots.len() - 1]);
    let (from, index) = match hint {
        EngineAction::Move { from, count, .. } | EngineAction::CompoundMove { from, count, .. } => {
            (from, table.game.zone(from).len() - usize::from(count))
        }
        EngineAction::ExtractBuried { from, index, .. } => (from, index.into()),
        _ => unreachable!("{hint:?} has no arrow"),
    };
    let points = [
        first.center(),
        first.point() + vec2(5., 5.),
        vec2(first.center().x, first.y + 3.),
        vec2(first.right() - 5., first.center().y),
    ];
    let on_card = |&p: &Vec2| {
        generic_hit(table, p).filter(|spot| {
            // Any card of a pile that moves as a whole will do.
            let picked = table.lift(*spot).map_or(spot.index, |(_, first)| first);
            spot.zone == from && picked == index
        })
    };
    let Some((press, spot)) = points.iter().find_map(|p| Some((*p, on_card(p)?))) else {
        return Some("the card cannot be pressed");
    };
    let mut held = generic_held(table, spot, press);
    // The next card of Clock stays hidden, so it is not seen under the pointer.
    if held.is_none() && table.game.spec().clock.is_none() {
        return Some("the card cannot be lifted");
    }
    let end = last.center();
    if let Some(held) = &mut held {
        held.follow(end);
    }
    let drop = release(Some((spot, press)), end, held.as_ref(), |p| {
        generic_drop(table, held.as_ref(), p)
    });
    let Some(Gesture::Transfer(from, to)) = drop else {
        return Some("the drop finds no pile");
    };
    let mut expected = table.game.clone();
    expected.apply(hint).unwrap();
    table.transfer(from, to);
    let zones = 0..expected.spec().zones.len();
    let same = zones
        .map(|zone| ZoneId(zone as u16))
        .all(|zone| table.game.zone(zone) == expected.zone(zone));
    (!same).then_some("the drop does not play the hint")
}

#[test]
fn a_drag_in_clock_plays_only_on_the_right_pile() {
    let mut table = GenericTable::new("clock", 5).unwrap();
    let [EngineAction::Move { from, to, .. }] = table.game.legal_actions()[..] else {
        panic!("one forced move")
    };
    let spot = |zone| GenericSpot { zone, index: 0 };
    let zones = 0..table.game.spec().zones.len() as u16;
    let wrong = zones.map(ZoneId).find(|&z| z != from && z != to).unwrap();
    table.transfer(spot(from), spot(wrong));
    table.transfer(spot(wrong), spot(to));
    assert_eq!(table.game.move_count(), 0);
    table.transfer(spot(from), spot(to));
    assert_eq!(table.game.move_count(), 1);
}

#[test]
fn a_click_that_slips_still_plays_where_one_click_is_the_whole_move() {
    let at = vec2(100., 100.);
    for (id, slip, click) in [
        ("lincoln-greens", 10., true),
        ("lincoln-greens", 40., false),
        ("freecell", 10., false),
    ] {
        let table = GenericTable::new(id, 1).unwrap();
        let end = at + vec2(slip, 0.);
        assert_eq!(generic_release_is_click(&table, Some(at), end, true), click);
    }
}

#[test]
fn every_arrow_of_a_hint_can_be_followed_with_a_drag() {
    use solgame_core::engine::{assist, registry};
    let mut wrong = std::collections::BTreeMap::new();
    let mut drags = 0;
    for entry in registry::entries() {
        let id = entry.id().as_str();
        let mut table = GenericTable::new(id, 5).unwrap();
        for _ in 0..40 {
            let hints = assist::hints(&table.game);
            for &hint in &hints {
                let arrow = match hint {
                    // A card that stays on its own pile is marked without one.
                    EngineAction::Move { from, to, .. }
                    | EngineAction::CompoundMove { from, to, .. }
                    | EngineAction::ExtractBuried { from, to, .. } => from != to,
                    _ => false,
                };
                if arrow {
                    drags += 1;
                    let moves = table.game.move_count();
                    if let Some(why) = drag_along(&mut table, hint) {
                        wrong.entry((id, why)).or_insert(hint);
                    }
                    while table.game.move_count() > moves {
                        table.undo();
                    }
                }
            }
            let Some(&next) = hints.first() else { break };
            table.execute(next).unwrap();
        }
    }
    assert!(drags > 10_000, "{drags}");
    assert!(wrong.is_empty(), "{} of {drags}: {wrong:#?}", wrong.len());
}
