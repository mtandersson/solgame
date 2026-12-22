use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist,
    save::SaveGame,
    supply::{AULD_LANG_SYNE, CARPET, CONGRESS, EAGLE_WING, ROYAL_EAST},
    Action, Game as _, ZoneId, ZoneRole,
};

fn role(table: &GenericTable, role: ZoneRole) -> Vec<ZoneId> {
    table.game.spec().zones_of(role)
}

fn spot(table: &GenericTable, zone: ZoneId) -> Spot {
    let board = GenericBoard::for_game(&table.game);
    let rect = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).expect("desktop slot"));
    let hit = board
        .hit(&table.game, rect.center())
        .expect("hittable slot");
    assert_eq!(
        (hit.zone, hit.index),
        (zone, table.game.zone(zone).len().saturating_sub(1))
    );
    Spot {
        zone,
        index: hit.index,
    }
}

fn action(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, count: 1, to }
}

fn transfer(table: &mut GenericTable, from: ZoneId, to: ZoneId) {
    let n = table.game.move_count();
    let (pick, target) = (spot(table, from), spot(table, to));
    table.transfer(pick, target);
    assert_eq!(table.game.move_count(), n + 1);
}

fn checkpoint(table: &GenericTable) -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-supply-patiences-test"));
    let encoded = table.save()?.encode().unwrap();
    let saved = SaveGame::decode(&encoded).unwrap();
    let restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game.deal_id(), table.game.deal_id());
    assert_eq!(restored.game.move_count(), table.game.move_count());
    assert_eq!(restored.game.view(), table.game.view());
    Ok(())
}

#[test]
fn the_five_supply_profiles_open_and_every_pile_can_be_hit() -> std::io::Result<()> {
    for (id, tableau, reserve_zones, reserve_cards, foundations, cards_home, stock) in [
        (CONGRESS, 8, 0, 0, 8, 0, 95),
        (CARPET, 0, 20, 20, 4, 4, 27),
        (ROYAL_EAST, 5, 0, 0, 4, 1, 45),
        (EAGLE_WING, 8, 1, 13, 4, 1, 29),
        (AULD_LANG_SYNE, 4, 0, 0, 4, 4, 44),
    ] {
        let table = GenericTable::new(id, 0)?;
        let game = &table.game;
        assert_eq!(game.deal_id().game.as_str(), id);
        let columns = role(&table, ZoneRole::Tableau);
        assert_eq!(columns.len(), tableau);
        assert!(columns
            .iter()
            .all(|&z| game.zone(z).len() == 1 && game.zone(z)[0].face_up));
        let reserve = role(&table, ZoneRole::Reserve);
        assert_eq!(reserve.len(), reserve_zones);
        assert_eq!(
            reserve.iter().map(|&z| game.zone(z).len()).sum::<usize>(),
            reserve_cards
        );
        let homes = role(&table, ZoneRole::Foundation);
        assert_eq!(homes.len(), foundations);
        assert_eq!(
            homes.iter().map(|&z| game.zone(z).len()).sum::<usize>(),
            cards_home
        );
        assert_eq!(game.zone(role(&table, ZoneRole::Stock)[0]).len(), stock);
        let waste = role(&table, ZoneRole::Waste);
        assert_eq!(waste.len(), usize::from(id != AULD_LANG_SYNE));
        if let Some(&waste) = waste.first() {
            assert_eq!(game.zone(waste).len(), 1);
        }
        for (left, width) in [(0., 1000.), (-280., 1560.)] {
            board::set_visible_span(left, width);
            for z in game.view().zones {
                spot(&table, z.id);
            }
        }
        board::set_visible_span(0., 1000.);
    }
    Ok(())
}

#[test]
fn congress_repairs_from_the_waste_then_from_the_stock_in_one_move_each() -> std::io::Result<()> {
    let mut table = GenericTable::new(CONGRESS, 0)?;
    let waste = role(&table, ZoneRole::Waste)[0];
    let stock = role(&table, ZoneRole::Stock)[0];
    let from_waste = *table.game.zone(waste).last().unwrap();
    let from_stock = table.game.zone(stock).last().unwrap().instance;
    transfer(&mut table, ZoneId(11), ZoneId(13));
    assert_eq!(table.game.zone(ZoneId(11)), &[from_waste]);
    assert!(table.game.zone(waste).is_empty());
    assert_eq!(table.game.zone(stock).len(), 95);
    transfer(&mut table, ZoneId(14), ZoneId(10));
    assert_eq!(table.game.zone(ZoneId(14))[0].instance, from_stock);
    assert!(table.game.zone(ZoneId(14))[0].face_up);
    assert!(!table.game.zone(stock).last().unwrap().face_up);
    assert_eq!(table.game.zone(stock).len(), 94);
    table.undo();
    assert_eq!(table.game.zone(stock).last().unwrap().instance, from_stock);
    table.redo();
    assert_eq!(table.game.move_count(), 2);
    checkpoint(&table)
}

#[test]
fn carpet_repair_is_manual_and_must_land_in_an_empty_pocket() -> std::io::Result<()> {
    let mut table = GenericTable::new(CARPET, 0)?;
    let carpet = role(&table, ZoneRole::Reserve);
    let hole = carpet[16];
    let card = *table.game.zone(hole).last().unwrap();
    let homes = role(&table, ZoneRole::Foundation);
    let home = homes
        .into_iter()
        .find(|&z| table.game.spec().zones[z.index()].fixed_suit == Some(card.card.suit))
        .unwrap();
    let waste = role(&table, ZoneRole::Waste)[0];
    let top = *table.game.zone(waste).last().unwrap();
    assert!(!table.game.can_apply(action(waste, hole)));
    transfer(&mut table, hole, home);
    assert!(table.game.zone(hole).is_empty());
    assert_eq!(table.game.zone(waste), &[top]);
    assert!(!table.game.can_apply(action(carpet[0], hole)));
    transfer(&mut table, waste, hole);
    assert_eq!(table.game.zone(hole), &[top]);
    assert!(table.game.zone(waste).is_empty());
    checkpoint(&table)
}

#[test]
fn royal_east_wraps_down_from_ace_to_king_with_a_dealt_home_base() -> std::io::Result<()> {
    use solgame_core::Rank;
    let mut table = GenericTable::new(ROYAL_EAST, 5)?;
    let fans = role(&table, ZoneRole::Tableau);
    let homes = role(&table, ZoneRole::Foundation);
    let (from, to) = (fans[4], fans[1]);
    let king = table.game.zone(from)[0];
    assert_eq!(king.card.rank, Rank::King);
    assert_eq!(table.game.zone(to)[0].card.rank, Rank::Ace);
    assert_eq!(
        homes
            .iter()
            .find_map(|&z| table.game.zone(z).first())
            .unwrap()
            .card
            .rank,
        Rank::Jack
    );
    assert!(homes
        .iter()
        .filter(|&&z| table.game.zone(z).is_empty())
        .all(|&z| !table.game.can_apply(action(to, z))));
    transfer(&mut table, from, to);
    assert_eq!(table.game.zone(to).last(), Some(&king));
    assert!(table.game.zone(from).is_empty());
    checkpoint(&table)
}

#[test]
fn eagle_wing_only_turns_the_last_hidden_reserve_card_and_replays_it() -> std::io::Result<()> {
    let mut table = GenericTable::new(EAGLE_WING, 51)?;
    let reserve = role(&table, ZoneRole::Reserve)[0];
    assert_eq!(table.game.zone(reserve).len(), 13);
    let turn = Action::TurnLastReserve(reserve);
    assert!(!table.game.can_apply(turn));
    let mut checked_two = false;
    for (from, to) in [
        (14, 5),
        (11, 5),
        (7, 9),
        (-1, -1),
        (-1, -1),
        (-1, -1),
        (1, 2),
        (9, 2),
        (9, 2),
        (9, 7),
        (-1, -1),
        (1, 3),
        (11, 3),
        (12, 11),
        (12, 5),
        (1, 5),
        (-1, -1),
        (-1, -1),
        (-1, -1),
        (1, 4),
        (8, 4),
        (8, 4),
        (-1, -1),
        (-1, -1),
        (1, 4),
        (-1, -1),
        (-1, -1),
        (-1, -1),
        (-1, -1),
        (-1, -1),
        (1, 4),
        (7, 4),
        (7, 4),
        (8, 7),
    ] {
        if table.game.zone(reserve).len() == 2 && !checked_two {
            let reserve_spot = spot(&table, reserve);
            let count = table.game.move_count();
            table.activate(reserve_spot);
            assert_eq!(table.game.move_count(), count);
            assert!(!table.game.can_apply(turn));
            checked_two = true;
        }
        if from < 0 {
            table.execute(Action::Draw).unwrap();
        } else {
            table
                .execute(action(ZoneId(from as u16), ZoneId(to as u16)))
                .unwrap();
        }
        assert!(table.game.zone(reserve).iter().all(|card| !card.face_up));
    }
    assert!(checked_two);
    assert_eq!(table.game.zone(reserve).len(), 1);
    let last = table.game.zone(reserve)[0].instance;
    let reserve_spot = spot(&table, reserve);
    assert!(table.game.legal_actions().contains(&turn));
    table.activate(reserve_spot);
    assert_eq!(table.game.zone(reserve)[0].instance, last);
    assert!(table.game.zone(reserve)[0].face_up);
    assert_eq!(table.save()?.actions.last(), Some(&turn));
    assert!(!table.game.can_apply(turn));
    table.undo();
    assert!(!table.game.zone(reserve)[0].face_up);
    table.redo();
    assert!(table.game.zone(reserve)[0].face_up);
    checkpoint(&table)
}

#[test]
fn auld_lang_syne_only_builds_homes_and_has_eleven_stock_rows() -> std::io::Result<()> {
    let mut table = GenericTable::new(AULD_LANG_SYNE, 1)?;
    let columns = role(&table, ZoneRole::Tableau);
    let homes = role(&table, ZoneRole::Foundation);
    let stock = role(&table, ZoneRole::Stock)[0];
    let card = table.game.zone(columns[2])[0];
    let home = homes
        .into_iter()
        .find(|&z| table.game.zone(z)[0].card.suit != card.card.suit)
        .unwrap();
    assert!(!table.game.can_apply(action(columns[2], columns[0])));
    transfer(&mut table, columns[2], home);
    assert!(table.game.zone(columns[2]).is_empty());
    assert!(!table.game.can_apply(action(columns[0], columns[2])));
    for remaining in (0..11).rev().map(|row| row * 4) {
        let target = spot(&table, stock);
        table.activate(target);
        assert_eq!(table.game.zone(stock).len(), remaining);
    }
    assert_eq!(table.game.zone(columns[2]).len(), 11);
    assert!(!table.game.can_apply(Action::DealRow));
    assert!(!table.game.can_apply(Action::Redeal));
    checkpoint(&table)
}

#[test]
fn carpet_auto_and_finish_use_a_complete_visible_reserve_line() -> std::io::Result<()> {
    let mut table = GenericTable::new(CARPET, 0)?;
    let reserve = role(&table, ZoneRole::Reserve);
    let stock = role(&table, ZoneRole::Stock)[0];
    let waste = role(&table, ZoneRole::Waste)[0];
    assert!(assist::finish_plan(&table.game).is_none());
    for _ in 0..128 {
        if table.game.zone(stock).is_empty() {
            break;
        }
        let next = reserve
            .iter()
            .find_map(|&z| assist::foundation_action(&table.game, z))
            .or_else(|| assist::foundation_action(&table.game, waste))
            .or_else(|| {
                reserve
                    .iter()
                    .copied()
                    .map(|z| action(waste, z))
                    .find(|&a| table.game.can_apply(a))
            })
            .unwrap_or(Action::Draw);
        table.execute(next).unwrap();
    }
    assert!(table.game.zone(stock).is_empty());
    let before = table.game.clone();
    let moves = table.game.move_count();
    let plan = assist::finish_plan(&table.game).expect("a complete visible line");
    let sources: Vec<_> = plan
        .iter()
        .map(|a| match *a {
            Action::Move { from, count: 1, .. } => from,
            _ => panic!("a foundation-only finish"),
        })
        .collect();
    assert_eq!(
        sources,
        [
            waste,
            reserve[11],
            reserve[5],
            reserve[9],
            reserve[0],
            reserve[7]
        ]
    );
    table.inherit_autoplay(true, true);
    table.advance_autoplay(1., false);
    table.advance_autoplay(2., false);
    assert_eq!(table.game.move_count(), moves + 2);
    assert!(table.game.zone(reserve[11]).is_empty());
    table.undo();
    table.undo();
    assert_eq!(table.game.view(), before.view());
    table.toggle_finish();
    assert_eq!(table.finish_remaining(), plan.len());
    for _ in &plan {
        table.tick_finish();
    }
    assert!(table.game.is_won());
    assert!(!table.is_finishing());
    Ok(())
}

#[test]
fn finish_waits_with_no_complete_line_or_a_hidden_reserve() -> std::io::Result<()> {
    for id in [CARPET, EAGLE_WING] {
        let mut table = GenericTable::new(id, 0)?;
        let stock = role(&table, ZoneRole::Stock)[0];
        let draws = table.game.zone(stock).len();
        for _ in 0..draws {
            table.execute(Action::Draw).unwrap();
        }
        assert!(table.game.zone(stock).is_empty());
        let reserve = role(&table, ZoneRole::Reserve);
        assert_eq!(
            reserve
                .iter()
                .any(|&z| table.game.zone(z).iter().any(|c| !c.face_up)),
            id == EAGLE_WING
        );
        // Put away the single cards that are safe now; no finish is left to find.
        while let Some(action) = assist::safe_foundation_action(&table.game) {
            table.execute(action).unwrap();
        }
        let before = table.game.clone();
        assert!(assist::finish_plan(&table.game).is_none());
        table.inherit_autoplay(true, true);
        table.advance_autoplay(1., false);
        table.toggle_finish();
        assert!(!table.is_finishing());
        assert_eq!(table.game.view(), before.view());
    }
    Ok(())
}
