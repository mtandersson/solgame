use macroquad::prelude::vec2;
use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        forty_thieves::{DIPLOMAT, LIMITED, LUCAS, MARIA, NAPOLEONS_SHOULDER},
        save::SaveGame,
        Action, Game as _, ZoneId, ZoneRole,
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

#[test]
fn desktop_opening_and_save_round_trip() -> std::io::Result<()> {
    for (id, columns, height, face_up, stock_size, aces) in [
        (LIMITED, 12, 3, 3, 68, 0),
        (LUCAS, 13, 3, 3, 57, 8),
        (MARIA, 9, 4, 4, 68, 0),
        (NAPOLEONS_SHOULDER, 12, 4, 4, 56, 0),
        (DIPLOMAT, 8, 4, 4, 72, 0),
    ] {
        let mut table = GenericTable::new(id, 17)?;
        let game = &table.game;
        assert_eq!(game.deal_id().game.as_str(), id);
        let board = GenericBoard::for_game(game);
        let tableau = game.spec().zones_of(ZoneRole::Tableau);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        assert_eq!(tableau.len(), columns);
        assert_eq!(homes.len(), 8);
        let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(game.zone(stock).len(), stock_size);
        assert!(game.zone(stock).iter().all(|card| !card.face_up));
        assert!(game.zone(waste).is_empty());
        assert_eq!(
            homes
                .iter()
                .map(|&pile| game.zone(pile).len())
                .sum::<usize>(),
            aces
        );
        for &pile in &homes {
            for card in game.zone(pile) {
                assert!(card.face_up);
                assert_eq!(card.card.rank, Rank::Ace);
            }
            top(&table, &board, pile);
        }
        let mut previous_edge = 0.;
        for &pile in &tableau {
            let cards = game.zone(pile);
            assert_eq!(cards.len(), height);
            assert!(cards[..height - face_up].iter().all(|card| !card.face_up));
            assert!(cards[height - face_up..].iter().all(|card| card.face_up));
            assert_eq!(top(&table, &board, pile).index, height - 1);
            let area = board.slot(pile).unwrap();
            assert!(area.x >= previous_edge && area.x + area.w <= 1000.);
            previous_edge = area.x + area.w;
        }
        assert_eq!(stock_size + columns * height + aces, 104);

        solgame_app::board::set_visible_span(-200., 1400.);
        let first = board.slot(tableau[0]).unwrap();
        let last = board.slot(tableau[columns - 1]).unwrap();
        assert!(first.x >= -200. && last.x + last.w <= 1200.);
        assert_eq!(top(&table, &board, tableau[columns - 1]).index, height - 1);
        solgame_app::board::set_visible_span(0., 1000.);

        let opening = game.clone();
        table.activate(top(&table, &board, stock));
        assert_eq!(table.game.zone(stock).len(), stock_size - 1);
        assert_eq!(table.game.zone(waste).len(), 1);
        assert!(table.game.zone(waste)[0].face_up);
        let played = table.game.clone();
        let history = History::new(std::env::temp_dir().join("solgame-classic-stock-history"));
        let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
        let mut resumed = GenericTable::from_save(saved, &history)?;
        assert_eq!(resumed.game, played);
        resumed.undo();
        assert_eq!(resumed.game, opening);
        resumed.redo();
        assert_eq!(resumed.game, played);

        for _ in 1..stock_size {
            table.activate(top(&table, &board, stock));
        }
        assert!(table.game.zone(stock).is_empty());
        if id == LUCAS {
            table.activate(top(&table, &board, stock));
            assert_eq!(table.game.zone(stock).len(), stock_size);
            assert_eq!(table.game.redeals_used(), 1);
            for _ in 0..stock_size {
                table.activate(top(&table, &board, stock));
            }
        }
        assert!(table.game.check(Action::Draw).is_err());
    }
    Ok(())
}

#[test]
fn distinct_tableau_links_and_pack_limits() -> std::io::Result<()> {
    for (id, same_suit, other_same_colour, other_colour, groups) in [
        (LIMITED, true, false, false, false),
        (LUCAS, true, false, false, true),
        (MARIA, false, false, true, false),
        (NAPOLEONS_SHOULDER, true, true, true, false),
        (DIPLOMAT, true, true, true, false),
    ] {
        let mut witnessed = [false; 3];
        let mut witnessed_pack = false;
        for seed in 0..256 {
            let mut table = GenericTable::new(id, seed)?;
            let columns = table.game.spec().zones_of(ZoneRole::Tableau);
            for &from in &columns {
                let moving = table.game.zone(from).last().unwrap().card;
                for &to in &columns {
                    let onto = table.game.zone(to).last().unwrap().card;
                    if from == to || moving.rank as u8 + 1 != onto.rank as u8 {
                        continue;
                    }
                    let category = if moving.suit == onto.suit {
                        0
                    } else if moving.suit.is_red() == onto.suit.is_red() {
                        1
                    } else {
                        2
                    };
                    let single = Action::Move { from, to, count: 1 };
                    assert_eq!(
                        table.game.check(single).is_ok(),
                        [same_suit, other_same_colour, other_colour][category],
                        "{id}, seed {seed}, {moving:?} onto {onto:?}"
                    );
                    witnessed[category] = true;
                    if table.game.check(single).is_err() {
                        continue;
                    }
                    let mut moved = table.game.clone();
                    moved.apply(single).unwrap();
                    for &target in &columns {
                        if target == to {
                            continue;
                        }
                        let top_card = moved.zone(target).last().unwrap().card;
                        let link = if same_suit && !other_colour {
                            top_card.suit == onto.suit
                        } else if !same_suit {
                            top_card.suit.is_red() != onto.suit.is_red()
                        } else {
                            true
                        };
                        if !link || onto.rank as u8 + 1 != top_card.rank as u8 {
                            continue;
                        }
                        let pack = Action::Move {
                            from: to,
                            to: target,
                            count: 2,
                        };
                        assert_eq!(moved.check(pack).is_ok(), groups);
                        if !witnessed_pack && groups {
                            let board = GenericBoard::for_game(&table.game);
                            table.transfer(top(&table, &board, from), top(&table, &board, to));
                            assert_eq!(table.game, moved);
                            let pick = table.game.zone(to).len() - 2;
                            let area = board.card_rects(&table.game, to)[pick];
                            let hit = board
                                .hit(&table.game, vec2(area.x + area.w / 2., area.y + 2.))
                                .unwrap();
                            assert_eq!((hit.zone, hit.index), (to, pick));
                            table.transfer(
                                Spot {
                                    zone: to,
                                    index: pick,
                                },
                                top(&table, &board, target),
                            );
                            let mut expected = moved.clone();
                            expected.apply(pack).unwrap();
                            assert_eq!(table.game, expected);
                            table.undo();
                            assert_eq!(table.game, moved);
                            table.redo();
                            assert_eq!(table.game, expected);
                            table.undo();
                            table.undo();
                        }
                        witnessed_pack = true;
                    }
                }
            }
            if witnessed.into_iter().all(|seen| seen) && witnessed_pack {
                break;
            }
        }
        assert_eq!(witnessed, [true; 3], "{id}");
        assert!(witnessed_pack, "{id}");
    }
    Ok(())
}

#[test]
fn napoleon_vacancy_accepts_the_waste_but_not_another_tableau() -> std::io::Result<()> {
    use solgame_core::engine::RuleGame;
    fn empty_column(game: &mut RuleGame, source: ZoneId) -> bool {
        if game.zone(source).is_empty() {
            return true;
        }
        for action in game.legal_actions() {
            if !matches!(action, Action::Move { from, count: 1, .. } if from == source) {
                continue;
            }
            let mut next = game.clone();
            next.apply(action).unwrap();
            if empty_column(&mut next, source) {
                *game = next;
                return true;
            }
        }
        false
    }

    let (game, vacancy) = (0..256)
        .find_map(|seed| {
            let table = GenericTable::new(NAPOLEONS_SHOULDER, seed).unwrap();
            table
                .game
                .spec()
                .zones_of(ZoneRole::Tableau)
                .into_iter()
                .find_map(|source| {
                    let mut game = table.game.clone();
                    empty_column(&mut game, source).then_some((game, source))
                })
        })
        .expect("reachable opening with a cleared column");
    let other = game
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .find(|&zone| !game.zone(zone).is_empty())
        .unwrap();
    let waste = game.spec().first_of(ZoneRole::Waste).unwrap();
    let mut game = game;
    game.apply(Action::Draw).unwrap();
    let stock_card = game.zone(waste)[0].instance;
    assert!(game
        .check(Action::Move {
            from: other,
            to: vacancy,
            count: 1
        })
        .is_err());
    game.apply(Action::Move {
        from: waste,
        to: vacancy,
        count: 1,
    })
    .unwrap();
    assert_eq!(game.zone(vacancy)[0].instance, stock_card);
    assert!(game.zone(waste).is_empty());
    Ok(())
}

#[test]
fn shared_stock_boards_hit_and_replay_at_two_window_sizes() -> std::io::Result<()> {
    use solgame_app::{board::set_visible_span, host::Projection};
    for screen in [vec2(640., 360.), vec2(1280., 720.)] {
        let projection = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
        let bounds = projection.bounds();
        set_visible_span(bounds.x, bounds.w);
        for (id, seed) in [
            ("floradora", 0),
            ("napoleons-square", 2),
            ("busy-aces", 0),
            ("famous-fifty", 0),
            ("streets", 0),
        ] {
            let mut table = GenericTable::new(id, seed)?;
            let initial = table.game.clone();
            let columns = initial.spec().zones_of(ZoneRole::Tableau);
            let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
            let board = GenericBoard::for_game(&table.game);
            let hit = |zone, index: usize| {
                let rects = board.card_rects(&table.game, zone);
                let rect = rects
                    .get(index)
                    .copied()
                    .unwrap_or_else(|| board.slot(zone).unwrap());
                let point = if index + 1 < rects.len() {
                    vec2(rect.center().x, rect.y + 2.)
                } else {
                    rect.center()
                };
                let device = projection.device(point);
                assert!(device.x >= 0. && device.x < screen.x);
                assert!(device.y >= 0. && device.y < screen.y);
                let found = board.hit(&table.game, projection.logical(device)).unwrap();
                assert_eq!((found.zone, found.index), (zone, index));
                Spot { zone, index }
            };
            let (source, target) = match id {
                "floradora" => {
                    let kings = initial.spec().zones_of(ZoneRole::Foundation)[8];
                    assert!(!board
                        .slot(stock)
                        .unwrap()
                        .overlaps(&board.slot(kings).unwrap()));
                    (hit(columns[0], 5), hit(kings, 0))
                }
                "napoleons-square" => {
                    hit(columns[11], 3);
                    (hit(columns[9], 2), hit(columns[3], 3))
                }
                "busy-aces" => {
                    hit(columns[11], 0);
                    (hit(columns[4], 0), hit(columns[5], 0))
                }
                "famous-fifty" => {
                    hit(columns[9], 4);
                    (hit(columns[4], 4), hit(columns[3], 4))
                }
                "streets" => {
                    hit(columns[9], 3);
                    (hit(columns[2], 3), hit(columns[0], 3))
                }
                _ => unreachable!(),
            };
            table.transfer(source, target);
            assert_eq!(table.game.move_count(), 1);
            let history = History::new(std::env::temp_dir().join("solgame-stock-home-test"));
            let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let mut resumed = GenericTable::from_save(save, &history)?;
            assert_eq!(resumed.game, table.game);
            resumed.undo();
            assert_eq!(resumed.game, initial);
        }
    }
    set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn staircase_and_waste_only_games_share_desktop_hits_and_checkpoints() -> std::io::Result<()> {
    use solgame_app::{board::set_visible_span, host::Projection};
    for screen in [vec2(640., 360.), vec2(1280., 720.)] {
        let projection = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
        let bounds = projection.bounds();
        set_visible_span(bounds.x, bounds.w);
        for id in ["trigon", "double-trigon", "eight-sages"] {
            let (mut table, from, to) = (0..128)
                .find_map(|seed| {
                    let table = GenericTable::new(id, seed).unwrap();
                    let game = &table.game;
                    let from_role = if id == "eight-sages" {
                        ZoneRole::Waste
                    } else {
                        ZoneRole::Tableau
                    };
                    let (from, to) = game.legal_actions().into_iter().find_map(|a| {
                        let Action::Move { from, to, count: 1 } = a else {
                            return None;
                        };
                        let zones = &game.spec().zones;
                        (zones[from.index()].role == from_role
                            && zones[to.index()].role == ZoneRole::Tableau)
                            .then_some((from, to))
                    })?;
                    Some((table, from, to))
                })
                .expect("a seeded opening has a qualifying move");
            let initial = table.game.clone();
            let board = GenericBoard::for_game(&table.game);
            for zone in &initial.view().zones {
                let point = board
                    .card_rects(&initial, zone.id)
                    .last()
                    .copied()
                    .unwrap_or_else(|| board.slot(zone.id).unwrap())
                    .center();
                let device = projection.device(point);
                assert!(
                    device.x >= 0. && device.x < screen.x && device.y >= 0. && device.y < screen.y,
                    "{id} {:?} {device:?}",
                    zone.id
                );
                assert_eq!(
                    board
                        .hit(&initial, projection.logical(device))
                        .unwrap()
                        .zone,
                    zone.id
                );
            }
            table.transfer(top(&table, &board, from), top(&table, &board, to));
            assert_eq!(table.game.move_count(), 1);
            let history = History::new(std::env::temp_dir().join("solgame-staircase-checkpoint"));
            let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let mut resumed = GenericTable::from_save(save, &history)?;
            assert_eq!(resumed.game, table.game);
            resumed.undo();
            assert_eq!(resumed.game, initial);
        }
    }
    set_visible_span(0., 1000.);
    Ok(())
}
