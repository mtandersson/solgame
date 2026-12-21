use macroquad::math::vec2;
use solgame_app::stock_display::StockDisplay;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        assist, monte_carlo::MONTE_CARLO, save::SaveGame, Action, Game as _, IllegalMove, ZoneId,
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

#[test]
fn monte_carlo_pairs_real_neighbors_and_allows_early_stable_fill() -> std::io::Result<()> {
    let mut table = GenericTable::new(MONTE_CARLO, 0)?;
    let spec = table.game.spec();
    let grid = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), MONTE_CARLO);
    assert_eq!((grid.len(), table.game.zone(stock).len()), (25, 27));
    assert!(StockDisplay::shows_fill_shortcut(&table.game));
    assert!(!table.game.can_apply(Action::Draw));
    assert_eq!(
        table.game.check(Action::Fill),
        Err(IllegalMove::NothingToFill)
    );
    for (i, &zone) in grid.iter().enumerate() {
        let pile = table.game.zone(zone);
        assert!(pile.len() == 1 && pile[0].face_up);
        assert_eq!(
            spec.zones[zone.index()].grid,
            ((i % 5) as u8, (i / 5) as u8)
        );
    }
    let ids = |t: &GenericTable| {
        grid.iter()
            .flat_map(|&z| t.game.zone(z))
            .map(|c| c.instance.0)
            .collect::<Vec<_>>()
    };
    let original = ids(&table);
    let pair = Action::Pair(grid[1], grid[7]);
    assert!(table.game.can_apply(pair)); // touching corners
    assert!(!table.game.can_apply(Action::Remove(grid[1])));
    assert!(!table.game.can_apply(Action::Pair(grid[1], grid[1])));
    table.activate(top(&table, &geometry, grid[1]));
    table.activate(top(&table, &geometry, grid[7]));
    assert_eq!(table.game.zone(discard).len(), 2);
    assert!(table.lift(top(&table, &geometry, grid[1])).is_none());
    assert!(!table.game.can_apply(Action::Pair(grid[1], grid[6])));
    assert!(table.game.can_apply(Action::Pair(grid[2], grid[6])));
    assert!(assist::hints(&table.game).contains(&Action::Fill));
    let before = table.game.clone();
    table.activate(top(&table, &geometry, stock));
    assert_eq!(table.game.zone(stock).len(), 25);
    for (zone, rank, suit) in [
        (grid[23], Rank::Eight, Suit::Diamonds),
        (grid[24], Rank::Eight, Suit::Hearts),
    ] {
        let card = table.game.zone(zone)[0];
        assert_eq!((card.card.rank, card.card.suit), (rank, suit));
        assert!(card.face_up);
    }
    let expected: Vec<_> = original
        .iter()
        .enumerate()
        .filter_map(|(i, &id)| (i != 1 && i != 7).then_some(id))
        .collect();
    assert_eq!(ids(&table)[..23], expected);
    let after = table.game.clone();
    assert_eq!(
        table.game.check(Action::Fill),
        Err(IllegalMove::NothingToFill)
    );
    table.draw();
    assert_eq!(table.game, after);
    assert_eq!(table.game.move_count(), 2);
    table.undo();
    assert_eq!(table.game, before);
    table.redo();
    assert_eq!(table.game, after);
    let history = History::new(std::env::temp_dir().join("solgame-monte-carlo-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    assert_eq!(saved.actions, [pair, Action::Fill]);
    assert_eq!(GenericTable::from_save(saved, &history)?.game, table.game);

    let seam = GenericTable::new(MONTE_CARLO, 1)?;
    assert_eq!(seam.game.zone(grid[9])[0].card.rank, Rank::Three);
    assert_eq!(seam.game.zone(grid[10])[0].card.rank, Rank::Three);
    assert_eq!(
        seam.game.check(Action::Pair(grid[9], grid[10])),
        Err(IllegalMove::DoesNotFit)
    );
    Ok(())
}

#[test]
fn monte_carlo_all_grid_targets_and_stock_are_hittable() -> std::io::Result<()> {
    let table = GenericTable::new(MONTE_CARLO, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    let discard = table.game.spec().first_of(ZoneRole::Discard).unwrap();
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..27 {
            let zone = ZoneId(n);
            let area = geometry.slot(zone).unwrap();
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            if zone == discard {
                assert!(geometry.hit(&table.game, area.center()).is_none());
            } else {
                assert_eq!(top(&table, &geometry, zone).zone, zone);
            }
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

#[test]
fn monte_carlo_save_appends_fill_to_existing_action_codes() -> std::io::Result<()> {
    let table = GenericTable::new(MONTE_CARLO, 0)?;
    let mut saved = table.save()?;
    saved.actions = vec![
        Action::Move {
            from: ZoneId(16),
            count: 1,
            to: ZoneId(15),
        },
        Action::Draw,
        Action::DealRow,
        Action::Remove(ZoneId(2)),
        Action::Pair(ZoneId(3), ZoneId(4)),
        Action::Fill,
    ];
    let bytes = saved.encode().unwrap();
    assert!(bytes.ends_with(&[1, 16, 0, 15, 0, 1, 2, 3, 4, 2, 0, 5, 3, 0, 4, 0, 6]));
    assert_eq!(SaveGame::decode(&bytes).unwrap(), saved);
    Ok(())
}

#[test]
fn monte_carlo_seed_0_wins_using_stockless_compaction() -> std::io::Result<()> {
    const WIN: &[Option<(usize, usize)>] = &[
        Some((1, 7)),
        Some((2, 6)),
        Some((3, 8)),
        Some((5, 10)),
        Some((11, 16)),
        None,
        Some((12, 18)),
        Some((15, 16)),
        None,
        Some((13, 17)),
        Some((14, 18)),
        None,
        Some((8, 13)),
        None,
        Some((11, 17)),
        None,
        Some((7, 13)),
        None,
        Some((2, 8)),
        Some((6, 7)),
        Some((23, 24)),
        None,
        Some((4, 9)),
        None,
        Some((1, 7)),
        None,
        Some((5, 11)),
        None,
        Some((1, 7)),
        Some((8, 14)),
        None,
        Some((1, 6)),
        None,
        Some((0, 5)),
        Some((1, 7)),
        Some((2, 6)),
        Some((3, 9)),
        Some((4, 8)),
    ];
    let mut table = GenericTable::new(MONTE_CARLO, 0)?;
    let spec = table.game.spec();
    let grid = spec.zones_of(ZoneRole::Tableau);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-monte-carlo-win"));
    let mut empty_fills = 0;
    for (turn, action) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 2 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
        }
        if let Some((a, b)) = *action {
            table.transfer(
                top(&table, &geometry, grid[a]),
                top(&table, &geometry, grid[b]),
            );
        } else if table.game.zone(stock).is_empty() {
            empty_fills += 1;
            assert!(table.game.can_apply(Action::Fill));
            assert!(StockDisplay::shows_fill_shortcut(&table.game));
            assert_eq!(
                StockDisplay::for_game(&table.game),
                Some(StockDisplay::Ready("Fill (D)"))
            );
            if empty_fills % 2 == 0 {
                table.draw();
            } else {
                table.activate(top(&table, &geometry, stock));
            }
            assert_eq!(
                table.game.check(Action::Fill),
                Err(IllegalMove::NothingToFill)
            );
            assert_eq!(
                StockDisplay::for_game(&table.game),
                Some(StockDisplay::Waiting("No fill"))
            );
            assert!(!StockDisplay::shows_fill_shortcut(&table.game));
        } else {
            table.activate(top(&table, &geometry, stock));
        }
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert_eq!(empty_fills, 5);
    assert!(table.game.is_won());
    assert!(grid.iter().all(|&zone| table.game.zone(zone).is_empty()));
    assert_eq!(table.game.zone(discard).len(), 52);
    Ok(())
}

#[test]
fn simple_carlo_removes_non_neighbors_and_compacts_automatically_through_end() -> std::io::Result<()>
{
    let mut table = GenericTable::new("simple-carlo", 0)?;
    let initial = table.game.clone();
    let cells = initial.spec().zones_of(ZoneRole::Tableau);
    let stock = initial.spec().first_of(ZoneRole::Stock).unwrap();
    let discard = initial.spec().first_of(ZoneRole::Discard).unwrap();
    assert_eq!(cells.len(), 25);
    assert_eq!(initial.zone(stock).len(), 27);
    assert!(initial.spec().first_of(ZoneRole::Waste).is_none());
    assert_eq!(initial.zone(cells[0])[0].instance.0, 35);
    assert_eq!(initial.zone(cells[22])[0].instance.0, 48);
    assert!(!initial.can_apply(Action::Fill));
    for size in [vec2(640., 360.), vec2(1280., 720.)] {
        let projection =
            solgame_app::host::Projection::fit(size, vec2(1000., 685.), 0., 1., vec2(0., 0.));
        let bounds = projection.bounds();
        board::set_visible_span(bounds.x, bounds.w);
        let b = GenericBoard::for_game(&table.game);
        for zone in &initial.view().zones {
            let at = projection.device(b.slot(zone.id).unwrap().center());
            assert!(at.x >= 0. && at.x < size.x && at.y >= 0. && at.y < size.y);
            assert_eq!(
                b.hit(&initial, projection.logical(at)).map(|hit| hit.zone),
                (![stock, discard].contains(&zone.id)).then_some(zone.id)
            );
        }
    }
    board::set_visible_span(0., 1000.);
    let b = GenericBoard::for_game(&table.game);
    let picked = top(&table, &b, cells[0]);
    let target = top(&table, &b, cells[22]);
    table.transfer(picked, target);
    let expected = cells
        .iter()
        .enumerate()
        .filter(|(i, _)| ![0, 22].contains(i))
        .map(|(_, &zone)| initial.zone(zone)[0].instance.0)
        .chain([20, 33])
        .collect::<Vec<_>>();
    assert_eq!(
        cells
            .iter()
            .map(|&zone| table.game.zone(zone)[0].instance.0)
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(table.game.zone(stock).len(), 25);
    assert_eq!(table.game.zone(discard).len(), 2);
    table.undo();
    assert_eq!(table.game, initial);
    table.redo();
    while !table.game.is_won() {
        let action = table
            .game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::Pair(..)))
            .expect("a pair remains");
        let Action::Pair(a, b) = action else {
            unreachable!()
        };
        let b_layout = GenericBoard::for_game(&table.game);
        let previous_count = table.game.move_count();
        table.transfer(top(&table, &b_layout, a), top(&table, &b_layout, b));
        assert_eq!(table.game.move_count(), previous_count + 1);
        assert!(!table.game.can_apply(Action::Fill));
        let packed = cells
            .iter()
            .filter(|&&zone| !table.game.zone(zone).is_empty())
            .count();
        assert!(cells[..packed]
            .iter()
            .all(|&zone| !table.game.zone(zone).is_empty()));
    }
    assert_eq!(table.game.move_count(), 26);
    assert_eq!(table.game.zone(discard).len(), 52);
    table.undo();
    assert_eq!(table.game.move_count(), 25);
    let history = History::new(std::env::temp_dir().join("solgame-simple-carlo-checkpoint"));
    let save = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(save, &history)?;
    assert_eq!(resumed.game, table.game);
    for _ in 0..25 {
        resumed.undo();
    }
    assert_eq!(resumed.game, initial);
    Ok(())
}
