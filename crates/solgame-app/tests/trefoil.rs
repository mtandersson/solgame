use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        assist, fan::TREFOIL, save::SaveGame, Action, Game as _, IllegalMove, Outcome, ZoneId,
        ZoneRole,
    },
    Rank, Suit,
};

fn top(table: &GenericTable, board: &GenericBoard, id: u16) -> Spot {
    let zone = ZoneId(id);
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let found = board.hit(&table.game, area.center()).unwrap();
    assert_eq!(found.zone, zone);
    Spot {
        zone,
        index: found.index,
    }
}

fn action(from: u16, count: u8, to: u16) -> Action {
    Action::Move {
        from: ZoneId(from),
        count,
        to: ZoneId(to),
    }
}

fn transfer(table: &mut GenericTable, geometry: &GenericBoard, from: u16, to: u16) {
    let before = table.game.move_count();
    assert!(table.game.can_apply(action(from, 1, to)), "{from}->{to}");
    table.transfer(top(table, geometry, from), top(table, geometry, to));
    assert_eq!(table.game.move_count(), before + 1);
}

fn restore(table: &GenericTable) -> GenericTable {
    let history = History::new(std::env::temp_dir().join("solgame-trefoil-test"));
    let encoded = table.save().unwrap().encode().unwrap();
    let save = SaveGame::decode(&encoded).unwrap();
    GenericTable::from_save(save, &history).unwrap()
}

fn card_count(table: &GenericTable) {
    let mut ids = std::collections::BTreeSet::new();
    for card in table.game.view().zones.iter().flat_map(|z| z.cards) {
        assert!(card.face_up && ids.insert(card.instance.0));
    }
    assert_eq!(ids, (0..52).collect());
}

#[test]
fn trefoil_two_shuffles_only_when_stuck_keep_foundations_and_replay() -> std::io::Result<()> {
    let mut table = GenericTable::new(TREFOIL, 72)?;
    let spec = table.game.spec();
    assert_eq!(spec.zones_of(ZoneRole::Tableau).len(), 16);
    assert_eq!(spec.manual_redeal_limit(), Some(2));
    assert!(spec.first_of(ZoneRole::Waste).is_none());
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoStock));
    for (i, suit) in Suit::ALL.into_iter().enumerate() {
        let pile = table.game.zone(ZoneId(16 + i as u16));
        assert_eq!(pile.len(), 1);
        assert_eq!((pile[0].card.rank, pile[0].card.suit), (Rank::Ace, suit));
    }
    for i in 0..16 {
        assert_eq!(table.game.zone(ZoneId(i)).len(), 3);
    }
    card_count(&table);
    let geometry = GenericBoard::for_game(&table.game);
    assert!(table.game.check(action(5, 2, 11)).is_err());
    assert!(table.game.check(action(9, 1, 17)).is_err());
    assert_eq!(
        table.game.check(Action::Redeal),
        Err(IllegalMove::NotPlayable)
    );
    table.draw();
    assert_eq!(table.game.move_count(), 0);
    for (from, to) in [(9, 16), (5, 11), (10, 9)] {
        transfer(&mut table, &geometry, from, to);
    }
    assert_eq!(table.game.zone(ZoneId(11)).len(), 4);
    assert_eq!(table.game.legal_actions(), [Action::Redeal]);
    assert_eq!(assist::hints(&table.game), [Action::Redeal]);
    let before = table.game.clone();
    let button = top(&table, &geometry, 20);
    table.change_pile(table.ordinal(button) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, button);
    table.activate(table.focus);
    assert_eq!(table.game.redeals_used(), 1);
    let expected: &[&[usize]] = &[
        &[11, 28, 23],
        &[36, 4, 25],
        &[22, 49, 16],
        &[34, 10, 3],
        &[37, 8, 38],
        &[30, 14, 45],
        &[47, 31, 9],
        &[43, 48, 21],
        &[51, 40, 2],
        &[41, 35, 44],
        &[20, 7, 27],
        &[19, 18, 24],
        &[29, 46, 42],
        &[33, 15, 32],
        &[50, 12, 6],
        &[17, 5],
    ];
    for (i, ids) in expected.iter().enumerate() {
        assert_eq!(
            table
                .game
                .zone(ZoneId(i as u16))
                .iter()
                .map(|c| c.instance.0)
                .collect::<Vec<_>>(),
            *ids
        );
    }
    for i in 16..20 {
        assert_eq!(table.game.zone(ZoneId(i)), before.zone(ZoneId(i)));
    }
    let after = table.game.clone();
    assert_eq!(restore(&table).game.view(), after.view());
    table.undo();
    assert_eq!(table.game.redeals_used(), 0);
    assert_eq!(table.game.view(), before.view());
    table.redo();
    assert_eq!(table.game.view(), after.view());
    table.undo();
    table.draw();
    assert_eq!(table.game.view(), after.view());
    let mut saw_gap = false;
    for _ in 0..200 {
        if let (Some(from), Some(to)) = (
            (0..16).find(|&i| !table.game.zone(ZoneId(i)).is_empty()),
            (0..16).find(|&i| table.game.zone(ZoneId(i)).is_empty()),
        ) {
            assert!(table.game.check(action(from, 1, to)).is_err());
            saw_gap = true;
        }
        let Some(next) = table.game.legal_actions().first().copied() else {
            break;
        };
        match next {
            Action::Move { from, to, .. } => transfer(&mut table, &geometry, from.0, to.0),
            Action::Redeal => table.draw(),
            _ => panic!("unexpected action"),
        }
    }
    assert!(saw_gap);
    assert_eq!(table.game.redeals_used(), 2);
    assert_eq!(table.game.outcome(), Outcome::Stuck);
    assert_eq!(
        table.game.check(Action::Redeal),
        Err(IllegalMove::NoRedeals)
    );
    card_count(&table);
    Ok(())
}

#[test]
fn trefoil_shared_board_hits_all_fans_bases_and_redeal_at_aspect_limits() -> std::io::Result<()> {
    let table = GenericTable::new(TREFOIL, 72)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(geometry.draw_order(&table.game).len(), 21);
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical = width / scale;
        let left = (1000. - logical) / 2.;
        board::set_visible_span(left, logical);
        board::set_extra_height((height / scale - 685.).max(0.));
        for id in 0..21 {
            let zone = ZoneId(id);
            let area = geometry
                .card_rects(&table.game, zone)
                .last()
                .copied()
                .unwrap_or_else(|| geometry.slot(zone).unwrap());
            let point = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(point.x > 0. && point.x < width && point.y > 0. && point.y < height);
            assert_eq!(top(&table, &geometry, id).zone, zone);
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

#[test]
fn trefoil_seed_zero_wins_in_the_shared_controller_after_redeal_and_checkpoint(
) -> std::io::Result<()> {
    const WIN: &[(u16, u16)] = &[
        (10, 2),
        (10, 16),
        (14, 19),
        (0, 2),
        (6, 0),
        (14, 17),
        (6, 14),
        (8, 14),
        (5, 8),
        (5, 18),
        (10, 18),
        (2, 18),
        (2, 18),
        (2, 18),
        (4, 16),
        (1, 18),
        (6, 19),
        (12, 0),
        (5, 14),
        (7, 14),
        (15, 3),
        (15, 7),
        (11, 15),
        (12, 15),
        (11, 2),
        (1, 13),
        (20, 20),
        (0, 16),
        (5, 17),
        (11, 10),
        (11, 19),
        (8, 19),
        (0, 16),
        (2, 8),
        (2, 16),
        (9, 11),
        (9, 5),
        (9, 16),
        (8, 16),
        (8, 16),
        (10, 16),
        (10, 16),
        (10, 19),
        (5, 19),
        (5, 19),
        (3, 5),
        (3, 17),
        (6, 17),
        (1, 17),
        (5, 17),
        (5, 17),
        (1, 3),
        (1, 17),
        (2, 17),
        (3, 17),
        (3, 17),
        (6, 17),
        (8, 19),
        (4, 19),
        (7, 19),
        (4, 16),
        (6, 18),
        (11, 18),
        (11, 18),
        (4, 18),
        (7, 18),
        (12, 19),
        (7, 19),
        (10, 18),
        (0, 16),
    ];
    let mut table = GenericTable::new(TREFOIL, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    for &(from, to) in &WIN[..WIN.len() - 1] {
        if from == 20 {
            assert_eq!(table.game.legal_actions(), [Action::Redeal]);
            table.activate(top(&table, &geometry, 20));
        } else {
            transfer(&mut table, &geometry, from, to);
        }
    }
    let mut restored = restore(&table);
    let &(from, to) = WIN.last().unwrap();
    transfer(&mut restored, &geometry, from, to);
    assert_eq!(restored.game.outcome(), Outcome::Won);
    assert_eq!(restored.game.redeals_used(), 1);
    assert_eq!(restored.observe_win().unwrap().moves, WIN.len() as u64);
    card_count(&restored);
    Ok(())
}
