use macroquad::math::vec2;
use solgame_app::stock_display::StockDisplay;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist, fan::CRUEL, registry, save::SaveGame, Action, Game as _, IllegalMove, Outcome, ZoneId,
    ZoneRole,
};

fn top(t: &GenericTable, b: &GenericBoard, id: u16) -> Spot {
    let zone = ZoneId(id);
    let rect = b
        .card_rects(&t.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| b.slot(zone).unwrap());
    let hit = b.hit(&t.game, rect.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}
fn action(from: u16, count: u8, to: u16) -> Action {
    Action::Move {
        from: ZoneId(from),
        count,
        to: ZoneId(to),
    }
}
fn play(t: &mut GenericTable, b: &GenericBoard, from: u16, to: u16) {
    let n = t.game.move_count();
    assert!(t.game.can_apply(action(from, 1, to)), "{from}->{to}");
    t.transfer(top(t, b, from), top(t, b, to));
    assert_eq!(t.game.move_count(), n + 1);
}
fn restore(t: &GenericTable) -> GenericTable {
    let h = History::new(std::env::temp_dir().join("solgame-cruel-test"));
    let bytes = t.save().unwrap().encode().unwrap();
    GenericTable::from_save(SaveGame::decode(&bytes).unwrap(), &h).unwrap()
}
fn stream(t: &GenericTable) -> Vec<usize> {
    t.game
        .spec()
        .zones_of(ZoneRole::Tableau)
        .into_iter()
        .flat_map(|z| t.game.zone(z).iter().rev().map(|c| c.instance.0))
        .collect()
}

#[test]
fn cruel_preserves_top_first_order_and_allows_early_meaningful_redeal() -> std::io::Result<()> {
    let mut t = GenericTable::new(CRUEL, 3)?;
    let b = GenericBoard::for_game(&t.game);
    let spec = t.game.spec();
    assert!(spec.has_unlimited_redeal());
    assert_eq!(spec.manual_redeal_limit(), None);
    assert!(spec.first_of(ZoneRole::Waste).is_none());
    assert_eq!(t.game.zone(ZoneId(12))[0].instance.0, 0);
    assert_eq!(t.game.zone(ZoneId(13))[0].instance.0, 13);
    assert_eq!(t.game.zone(ZoneId(14))[0].instance.0, 26);
    assert_eq!(t.game.zone(ZoneId(15))[0].instance.0, 39);
    assert!((0..12).all(|id| t.game.zone(ZoneId(id)).len() == 4));
    assert_eq!(
        t.game
            .zone(ZoneId(0))
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        [9, 36, 29, 14]
    );
    assert_eq!(
        t.game
            .zone(ZoneId(1))
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        [6, 24, 48, 40]
    );
    assert_eq!(t.game.check(Action::Draw), Err(IllegalMove::NoStock));
    assert_eq!(t.game.check(Action::Redeal), Err(IllegalMove::NotPlayable));
    assert_eq!(
        StockDisplay::for_game(&t.game),
        Some(StockDisplay::Waiting("No change"))
    );
    assert!(t.game.check(action(0, 2, 13)).is_err());
    t.draw();
    assert_eq!(t.game.move_count(), 0);
    play(&mut t, &b, 0, 13);
    let before = t.game.clone();
    let ordered = stream(&t);
    assert!(t.game.can_apply(action(1, 1, 15)));
    assert!(t.game.legal_actions().contains(&Action::Redeal));
    assert!(assist::hints(&t.game).contains(&Action::Redeal));
    assert_eq!(
        StockDisplay::for_game(&t.game),
        Some(StockDisplay::Ready("Redeal (D)"))
    );
    let button = top(&t, &b, 16);
    t.change_pile(t.ordinal(button) as i32 - t.ordinal(t.focus) as i32);
    assert_eq!(t.focus, button);
    t.activate(t.focus);
    assert_eq!(
        t.game
            .zone(ZoneId(0))
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        [40, 9, 36, 29]
    );
    assert_eq!(stream(&t), ordered);
    for z in 12..16 {
        assert_eq!(t.game.zone(ZoneId(z)), before.zone(ZoneId(z)));
    }
    assert_eq!(t.game.zone(ZoneId(11)).len(), 3);
    assert_eq!(t.game.check(Action::Redeal), Err(IllegalMove::NotPlayable));
    assert!(!t.game.legal_actions().contains(&Action::Redeal));
    t.draw();
    assert_eq!(t.game.move_count(), 2);
    let after = t.game.clone();
    assert_eq!(restore(&t).game.view(), after.view());
    t.undo();
    assert_eq!(t.game.view(), before.view());
    t.redo();
    assert_eq!(t.game.view(), after.view());
    t.undo();
    t.draw();
    assert_eq!(t.game.view(), after.view());
    assert_eq!(t.game.redeals_used(), 0);
    Ok(())
}

#[test]
fn cruel_shared_board_registers_and_hits_all_piles_at_aspect_limits() -> std::io::Result<()> {
    let t = GenericTable::new(CRUEL, 3)?;
    assert_eq!(
        registry::lookup_str(CRUEL).unwrap().metadata().name,
        "Cruel"
    );
    let b = GenericBoard::for_game(&t.game);
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical = width / scale;
        let left = (1000. - logical) / 2.;
        board::set_visible_span(left, logical);
        board::set_extra_height((height / scale - 685.).max(0.));
        for id in 0..17 {
            let area = b.slot(ZoneId(id)).unwrap();
            let point = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(point.x > 0. && point.x < width && point.y > 0. && point.y < height);
            assert_eq!(top(&t, &b, id).zone, ZoneId(id));
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}

#[test]
fn cruel_seed_zero_wins_after_four_ordered_redeals_and_checkpoint() -> std::io::Result<()> {
    const O: &[(u16, u16)] = &[
        (10, 13),
        (4, 10),
        (7, 12),
        (9, 13),
        (16, 16),
        (11, 15),
        (4, 15),
        (16, 16),
        (4, 13),
        (6, 13),
        (0, 13),
        (16, 16),
        (3, 12),
        (1, 12),
        (6, 12),
        (2, 13),
        (6, 12),
        (16, 16),
        (3, 14),
        (5, 14),
        (0, 14),
        (6, 14),
        (4, 0),
        (2, 14),
        (4, 15),
        (3, 13),
        (2, 13),
        (4, 13),
        (7, 13),
        (7, 13),
        (2, 13),
        (1, 14),
        (1, 15),
        (6, 0),
        (6, 12),
        (7, 15),
        (2, 15),
        (8, 15),
        (5, 12),
        (8, 3),
        (8, 12),
        (7, 12),
        (0, 12),
        (0, 12),
        (0, 12),
        (4, 14),
        (6, 14),
        (0, 14),
        (3, 14),
        (3, 14),
        (1, 15),
        (3, 15),
        (1, 15),
        (5, 15),
        (5, 14),
        (0, 15),
    ];
    let mut t = GenericTable::new(CRUEL, 0)?;
    let b = GenericBoard::for_game(&t.game);
    let mut redeals = 0;
    let mut saw_gap = false;
    for &(from, to) in &O[..O.len() - 1] {
        if from == 16 {
            let before = stream(&t);
            assert!(t.game.can_apply(Action::Redeal));
            t.activate(top(&t, &b, 16));
            assert_eq!(stream(&t), before);
            redeals += 1;
        } else {
            play(&mut t, &b, from, to);
        }
        if let (Some(a), Some(z)) = (
            (0..12).find(|&id| !t.game.zone(ZoneId(id)).is_empty()),
            (0..12).find(|&id| t.game.zone(ZoneId(id)).is_empty()),
        ) {
            assert!(t.game.check(action(a, 1, z)).is_err());
            saw_gap = true;
        }
    }
    assert_eq!(redeals, 4);
    assert!(saw_gap);
    let mut restored = restore(&t);
    let &(from, to) = O.last().unwrap();
    play(&mut restored, &b, from, to);
    assert_eq!(restored.game.outcome(), Outcome::Won);
    assert_eq!(restored.observe_win().unwrap().moves, O.len() as u64);
    assert_eq!(restored.game.redeals_used(), 0);
    assert!((12..16).all(|id| restored.game.zone(ZoneId(id)).len() == 13));
    let ids = restored
        .game
        .view()
        .zones
        .iter()
        .flat_map(|z| z.cards)
        .map(|c| {
            assert!(c.face_up);
            c.instance.0
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids, (0..52).collect());
    Ok(())
}
