use macroquad::math::{vec2, Vec2};
use solgame_app::{
    board::set_visible_span,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
    host::Projection,
};
use solgame_core::engine::{save::SaveGame, Action, Game as _, RuleGame, ZoneId, ZoneRole};

fn spot(table: &GenericTable, zone: ZoneId, screen: Vec2) -> Spot {
    let fit = Projection::fit(screen, vec2(1000., 685.), 0., 1., vec2(0., 0.));
    let bounds = fit.bounds();
    set_visible_span(bounds.x, bounds.w);
    let b = GenericBoard::for_game(&table.game);
    let area = b
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| b.slot(zone).unwrap());
    let device = fit.device(area.center());
    assert!(device.x > 0. && device.x < screen.x && device.y > 0. && device.y < screen.y);
    let reached = b.hit(&table.game, fit.logical(device)).unwrap();
    assert_eq!(reached.zone, zone);
    Spot {
        zone,
        index: reached.index,
    }
}
fn mv(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}
fn play(table: &mut GenericTable, from: ZoneId, to: ZoneId) {
    let screen = vec2(640., 360.);
    let count = table.game.move_count();
    table.transfer(spot(table, from, screen), spot(table, to, screen));
    assert_eq!(table.game.move_count(), count + 1);
}
fn draw(table: &mut GenericTable, stock: ZoneId) {
    let count = table.game.move_count();
    table.activate(spot(table, stock, vec2(640., 360.)));
    assert_eq!(table.game.move_count(), count + 1);
}
fn replay(table: &GenericTable, opening: &RuleGame) -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-classic-routes-batch"));
    let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(save, &history)?;
    assert_eq!(resumed.game, table.game);
    for _ in 0..table.game.move_count() {
        resumed.undo();
    }
    assert_eq!(resumed.game, *opening);
    set_visible_span(0., 1000.);
    Ok(())
}

#[test]
fn castle_of_indolence_reserves_and_homes_follow_rank_only_routes() -> std::io::Result<()> {
    let mut table = GenericTable::new("castle-of-indolence", 0)?;
    let initial = table.game.clone();
    let cols = initial.spec().zones_of(ZoneRole::Tableau);
    let reserves = initial.spec().zones_of(ZoneRole::Reserve);
    let homes = initial.spec().zones_of(ZoneRole::Foundation);
    assert_eq!(reserves.len(), 4);
    assert_eq!(homes.len(), 8);
    assert!(reserves
        .iter()
        .all(|&r| initial.zone(r).len() == 13 && !initial.can_lift(r, 2)));
    assert!(homes.iter().all(
        |&h| initial.zone(h).is_empty() && initial.spec().zones[h.index()].fixed_suit.is_none()
    ));
    assert_eq!(
        cols.iter()
            .map(|&z| initial.zone(z).len())
            .collect::<Vec<_>>(),
        [7, 7, 7, 7, 6, 6, 6, 6]
    );
    assert_eq!(
        reserves
            .iter()
            .map(|&z| initial.zone(z).last().unwrap().instance.0)
            .collect::<Vec<_>>(),
        [70, 56, 89, 31]
    );
    assert_eq!(
        cols.iter()
            .map(|&z| initial.zone(z).last().unwrap().instance.0)
            .collect::<Vec<_>>(),
        [57, 10, 98, 67, 19, 61, 79, 16]
    );
    assert!(initial
        .view()
        .zones
        .iter()
        .all(|z| z.cards.iter().all(|c| c.face_up)));
    assert!(initial.spec().first_of(ZoneRole::Stock).is_none());
    for screen in [vec2(640., 360.), vec2(1280., 720.)] {
        for zone in &initial.view().zones {
            spot(&table, zone.id, screen);
        }
    }
    assert_ne!(
        initial.zone(reserves[3]).last().unwrap().card.suit,
        initial.zone(cols[4]).last().unwrap().card.suit
    );
    play(&mut table, reserves[3], cols[4]);
    assert!(!table.game.can_apply(mv(cols[4], reserves[3])));
    replay(&table, &initial)
}

#[test]
fn four_seasons_has_a_seeded_rank_cross_and_one_stock_pass() -> std::io::Result<()> {
    for seed in [0, 3] {
        let mut table = GenericTable::new("four-seasons", seed)?;
        let initial = table.game.clone();
        let cols = initial.spec().zones_of(ZoneRole::Tableau);
        let homes = initial.spec().zones_of(ZoneRole::Foundation);
        let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = initial.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(initial.zone(stock).len(), 45);
        assert!(cols
            .iter()
            .all(|&col| initial.zone(col).len() == 1 && initial.zone(col)[0].face_up));
        for screen in [vec2(640., 360.), vec2(1280., 720.)] {
            for zone in &initial.view().zones {
                spot(&table, zone.id, screen);
            }
        }
        let base = homes.iter().flat_map(|&h| initial.zone(h)).next().unwrap();
        if seed == 0 {
            assert_eq!(base.instance.0, 35);
            assert_eq!(
                cols.iter()
                    .map(|&z| initial.zone(z)[0].instance.0)
                    .collect::<Vec<_>>(),
                [12, 29, 18, 43, 32]
            );
            assert_eq!(initial.zone(waste)[0].instance.0, 3);
            play(&mut table, cols[1], cols[3]);
            assert_eq!(table.game.zone(cols[3]).len(), 2);
            // The cross shows stacked cards like Accordion, but lifts the top only.
            play(&mut table, cols[3], cols[1]);
            assert_eq!(table.game.zone(cols[3]).len(), 1);
            assert_eq!(table.game.zone(cols[1])[0].instance.0, 29);
        } else {
            assert_eq!(base.instance.0, 9);
            assert_eq!(initial.zone(waste)[0].instance.0, 48);
            assert!(!initial.can_apply(mv(waste, homes[1])));
            play(&mut table, waste, homes[3]);
            assert!(!table.game.can_apply(mv(homes[3], cols[0])));
        }
        draw(&mut table, stock);
        assert_eq!(
            table.game.zone(waste).last().unwrap().instance.0,
            if seed == 0 { 51 } else { 40 }
        );
        while !table.game.zone(stock).is_empty() {
            draw(&mut table, stock);
        }
        assert!(!table.game.can_apply(Action::Draw));
        replay(&table, &initial)?;
    }
    Ok(())
}

#[test]
fn indian_different_suit_singles_open_waste_and_reversible_homes() -> std::io::Result<()> {
    let mut table = GenericTable::new("indian", 1)?;
    let initial = table.game.clone();
    let cols = initial.spec().zones_of(ZoneRole::Tableau);
    let homes = initial.spec().zones_of(ZoneRole::Foundation);
    let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
    let waste = initial.spec().first_of(ZoneRole::Waste).unwrap();
    assert_eq!(initial.zone(stock).len(), 73);
    assert_eq!(initial.zone(waste)[0].instance.0, 16);
    assert!(initial.zone(waste)[0].face_up);
    assert_eq!(cols.len(), 10);
    assert!(cols.iter().all(|&col| {
        let cards = initial.zone(col);
        cards.len() == 3 && !cards[0].face_up && cards[1..].iter().all(|c| c.face_up)
    }));
    assert_eq!(initial.zone(cols[0])[2].instance.0, 70);
    assert_eq!(initial.zone(cols[1])[2].instance.0, 32);
    assert_eq!(initial.zone(cols[9])[2].instance.0, 102);
    assert_eq!(initial.zone(cols[3])[2].instance.0, 103);
    assert!(!initial.can_apply(mv(cols[9], cols[3])));
    assert!(!initial.can_lift(cols[0], 2));
    assert_eq!(homes.len(), 8);
    assert!(homes.iter().all(|&home| initial.zone(home).is_empty()));
    for screen in [vec2(640., 360.), vec2(1280., 720.)] {
        for zone in &initial.view().zones {
            spot(&table, zone.id, screen);
        }
    }
    play(&mut table, cols[0], cols[1]);
    draw(&mut table, stock);
    assert_eq!(table.game.zone(waste).last().unwrap().instance.0, 3);
    replay(&table, &initial)?;
    let mut witnessed = false;
    for seed in 0..128 {
        let mut table = GenericTable::new("indian", seed)?;
        let opening = table.game.clone();
        let Some((from, home)) = cols.iter().find_map(|&from| {
            homes
                .iter()
                .copied()
                .find(|&home| opening.can_apply(mv(from, home)))
                .map(|home| (from, home))
        }) else {
            continue;
        };
        play(&mut table, from, home);
        let other = homes
            .iter()
            .copied()
            .find(|&target| table.game.can_apply(mv(home, target)))
            .unwrap();
        play(&mut table, home, other);
        if let Some(column) = cols
            .iter()
            .copied()
            .find(|&column| table.game.can_apply(mv(other, column)))
        {
            play(&mut table, other, column);
            replay(&table, &opening)?;
            witnessed = true;
            break;
        }
    }
    assert!(witnessed);
    Ok(())
}

#[test]
fn castle_homes_build_by_rank_even_across_suits_and_stay_put() -> std::io::Result<()> {
    use solgame_core::Rank;
    for seed in 0..128 {
        let mut table = GenericTable::new("castle-of-indolence", seed)?;
        let opening = table.game.clone();
        let homes = opening.spec().zones_of(ZoneRole::Foundation);
        let mut sources = opening.spec().zones_of(ZoneRole::Tableau);
        sources.extend(opening.spec().zones_of(ZoneRole::Reserve));
        if let Some((ace, two)) = sources.iter().find_map(|&ace| {
            let card = opening.zone(ace).last()?.card;
            if card.rank != Rank::Ace {
                return None;
            }
            sources
                .iter()
                .copied()
                .find(|&two| {
                    opening
                        .zone(two)
                        .last()
                        .is_some_and(|c| c.card.rank == Rank::Two && c.card.suit != card.suit)
                })
                .map(|two| (ace, two))
        }) {
            play(&mut table, ace, homes[0]);
            play(&mut table, two, homes[0]);
            assert!(sources
                .iter()
                .all(|&target| !table.game.can_apply(mv(homes[0], target))));
            return replay(&table, &opening);
        }
    }
    panic!("expected open Ace and opposite-suit Two");
}

#[test]
fn shared_empty_stack_geometry_retains_no_landing_accordion_piles() -> std::io::Result<()> {
    let mut table = GenericTable::new("accordion", 0)?;
    let action = table
        .game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Move { .. }))
        .expect("an opening Accordion merge");
    let Action::Move { from, to, .. } = action else {
        unreachable!()
    };
    play(&mut table, from, to);
    assert!(table.game.zone(from).is_empty());
    let board = GenericBoard::for_game(&table.game);
    assert!(!board.shows_empty(&table.game, from));
    Ok(())
}

fn packed(table: &mut GenericTable, from: ZoneId, to: ZoneId, count: u8) {
    let board = GenericBoard::for_game(&table.game);
    let at = spot(table, to, vec2(640., 360.));
    let rects = board.card_rects(&table.game, from);
    let index = rects.len() - usize::from(count);
    let rect = rects[index];
    let hit = board
        .hit(&table.game, vec2(rect.center().x, rect.y + 2.))
        .unwrap();
    assert_eq!((hit.zone, hit.index), (from, index));
    let before = table.game.move_count();
    table.transfer(Spot { zone: from, index }, at);
    assert_eq!(table.game.move_count(), before + 1);
}

#[test]
fn full_open_stock_run_games_have_distinct_openings_and_redeals() -> std::io::Result<()> {
    for (id, count, height, supply, tops, waste_id, draw_id, home_count) in [
        (
            "eight-times-eight",
            8,
            8,
            40,
            &[33, 23, 50, 52, 64, 2, 44, 53][..],
            None,
            14,
            8,
        ),
        (
            "single-rail",
            4,
            1,
            47,
            &[35, 12, 29, 18][..],
            Some(43),
            32,
            4,
        ),
    ] {
        let mut table = GenericTable::new(id, 0)?;
        let initial = table.game.clone();
        let cols = initial.spec().zones_of(ZoneRole::Tableau);
        let homes = initial.spec().zones_of(ZoneRole::Foundation);
        let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
        let waste = initial.spec().first_of(ZoneRole::Waste).unwrap();
        assert_eq!(cols.len(), count);
        assert!(
            cols.iter()
                .all(|&z| initial.zone(z).len() == height
                    && initial.zone(z).iter().all(|c| c.face_up))
        );
        assert_eq!(
            cols.iter()
                .map(|&z| initial.zone(z).last().unwrap().instance.0)
                .collect::<Vec<_>>(),
            tops
        );
        assert_eq!(initial.zone(stock).len(), supply);
        assert_eq!(homes.len(), home_count);
        assert!(homes
            .iter()
            .all(|&h| initial.zone(h).is_empty()
                && initial.spec().zones[h.index()].fixed_suit.is_some()));
        assert_eq!(
            initial.zone(waste).last().map(|card| card.instance.0),
            waste_id
        );
        for size in [vec2(640., 360.), vec2(1280., 720.)] {
            for z in &initial.view().zones {
                spot(&table, z.id, size);
            }
        }
        if id == "single-rail" {
            play(&mut table, waste, cols[3]);
        }
        draw(&mut table, stock);
        assert_eq!(table.game.zone(waste).last().unwrap().instance.0, draw_id);
        if id == "eight-times-eight" {
            draw(&mut table, stock);
            assert_eq!(table.game.zone(waste).last().unwrap().instance.0, 18);
            assert!(!initial
                .spec()
                .rules
                .iter()
                .any(|rule| rule.from == ZoneRole::Foundation));
        }
        while !table.game.zone(stock).is_empty() {
            draw(&mut table, stock);
        }
        if id == "eight-times-eight" {
            assert_eq!(table.game.zone(waste).len(), 40);
            for _ in 0..2 {
                draw(&mut table, stock);
                assert!(table.game.zone(waste).is_empty());
                assert_eq!(table.game.zone(stock).len(), 40);
                while !table.game.zone(stock).is_empty() {
                    draw(&mut table, stock);
                }
            }
        } else {
            assert!(!table.game.can_apply(Action::Draw));
        }
        replay(&table, &initial)?;
    }

    let mut table = GenericTable::new("eight-times-eight", 8)?;
    let initial = table.game.clone();
    let cols = initial.spec().zones_of(ZoneRole::Tableau);
    let cards = initial.zone(cols[3]);
    assert_eq!((cards[6].instance.0, cards[7].instance.0), (31, 4));
    assert_eq!(initial.zone(cols[6]).last().unwrap().instance.0, 97);
    packed(&mut table, cols[3], cols[6], 2);
    replay(&table, &initial)
}

#[test]
fn kingcell_uses_rank_only_packed_runs_limited_by_cells() -> std::io::Result<()> {
    let mut table = GenericTable::new("king-cell", 1)?;
    let initial = table.game.clone();
    let cols = initial.spec().zones_of(ZoneRole::Tableau);
    let cells = initial.spec().zones_of(ZoneRole::Cell);
    let homes = initial.spec().zones_of(ZoneRole::Foundation);
    assert_eq!(cells.len(), 4);
    assert_eq!(homes.len(), 4);
    assert!(cells
        .iter()
        .chain(&homes)
        .all(|&z| initial.zone(z).is_empty()));
    assert_eq!(
        cols.iter()
            .map(|&z| initial.zone(z).len())
            .collect::<Vec<_>>(),
        [7, 7, 7, 7, 6, 6, 6, 6]
    );
    assert!(initial
        .view()
        .zones
        .iter()
        .all(|z| z.cards.iter().all(|c| c.face_up)));
    assert_eq!(
        (
            initial.zone(cols[1])[5].instance.0,
            initial.zone(cols[1])[6].instance.0
        ),
        (17, 16)
    );
    assert_eq!(initial.zone(cols[4])[5].instance.0, 18);
    assert!(initial.spec().first_of(ZoneRole::Stock).is_none());
    for size in [vec2(640., 360.), vec2(1280., 720.)] {
        for z in &initial.view().zones {
            spot(&table, z.id, size);
        }
    }
    packed(&mut table, cols[1], cols[4], 2);
    replay(&table, &initial)?;
    let mut table = GenericTable::new("king-cell", 1)?;
    for (i, column) in [0, 2, 3, 5].into_iter().enumerate() {
        play(&mut table, cols[column], cells[i]);
    }
    assert!(!table.game.can_apply(Action::Move {
        from: cols[1],
        to: cols[4],
        count: 2
    }));
    replay(&table, &initial)
}

#[test]
fn final_batch_foundation_takebacks_use_declared_shared_routes() -> std::io::Result<()> {
    use solgame_core::Rank;
    for id in ["single-rail", "king-cell"] {
        let mut witnessed = false;
        for seed in 0..128 {
            let mut table = GenericTable::new(id, seed)?;
            let initial = table.game.clone();
            let cols = initial.spec().zones_of(ZoneRole::Tableau);
            let homes = initial.spec().zones_of(ZoneRole::Foundation);
            let mut sources = cols.clone();
            sources.extend(initial.spec().first_of(ZoneRole::Waste));
            let Some((from, home)) = sources.iter().find_map(|&from| {
                let top = initial.zone(from).last()?.card;
                if top.rank != Rank::Ace {
                    return None;
                }
                homes
                    .iter()
                    .copied()
                    .find(|&home| initial.can_apply(mv(from, home)))
                    .map(|home| (from, home))
            }) else {
                continue;
            };
            play(&mut table, from, home);
            if id == "king-cell" {
                let cells = initial.spec().zones_of(ZoneRole::Cell);
                play(&mut table, home, cells[0]);
                play(&mut table, cells[0], cells[1]);
            } else if let Some(to) = cols
                .iter()
                .copied()
                .find(|&to| table.game.can_apply(mv(home, to)))
            {
                play(&mut table, home, to);
            } else {
                continue;
            }
            replay(&table, &initial)?;
            witnessed = true;
            break;
        }
        assert!(witnessed, "{id}");
    }
    Ok(())
}
