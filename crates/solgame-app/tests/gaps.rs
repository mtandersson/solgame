use macroquad::math::vec2;
use solgame_app::stock_display::{StockAmount, StockAmounts, StockDisplay};
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        assist, gaps::GAPS, save::SaveGame, Action, Game as _, IllegalMove, Outcome, ZoneId,
        ZoneRole,
    },
    Rank, Suit,
};

fn spot(i: u16) -> Spot {
    Spot {
        zone: ZoneId(i),
        index: 0,
    }
}

fn action(from: u16, to: u16) -> Action {
    Action::Move {
        from: ZoneId(from),
        to: ZoneId(to),
        count: 1,
    }
}

fn holes(table: &GenericTable) -> Vec<u16> {
    (0..52)
        .filter(|&i| table.game.zone(ZoneId(i)).is_empty())
        .collect()
}

fn identities(table: &GenericTable) {
    let ids = table
        .game
        .view()
        .zones
        .iter()
        .flat_map(|zone| zone.cards)
        .map(|card| {
            assert!(card.face_up);
            card.instance.0
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids, (0..52).collect());
    assert_eq!(holes(table).len(), 4);
}

fn transfer(table: &mut GenericTable, from: u16, to: u16) {
    let before = table.game.move_count();
    assert!(table.game.can_apply(action(from, to)), "{from} -> {to}");
    table.transfer(spot(from), spot(to));
    assert_eq!(table.game.move_count(), before + 1);
}

fn restore(table: &GenericTable) -> GenericTable {
    let encoded = table.save().unwrap().encode().unwrap();
    GenericTable::from_save(
        SaveGame::decode(&encoded).unwrap(),
        &History::new(std::env::temp_dir().join("solgame-gaps-test")),
    )
    .unwrap()
}

#[test]
fn gaps_checks_rank_suit_left_edge_and_real_input() -> std::io::Result<()> {
    let mut table = GenericTable::new(GAPS, 0)?;
    identities(&table);
    let game = &table.game;
    assert_eq!(holes(&table), [13, 24, 31, 42]);
    let aces = game.spec().first_of(ZoneRole::Discard).unwrap();
    assert_eq!(game.zone(aces).len(), 4);
    assert!(game.zone(aces).iter().all(|c| c.card.rank == Rank::Ace));
    assert!(!game.can_lift(aces, 1));
    assert_eq!(game.zone(ZoneId(30))[0].card.suit, Suit::Clubs);
    assert_eq!(game.zone(ZoneId(30))[0].card.rank, Rank::Six);
    assert!(game.can_apply(action(40, 31)));
    assert!(game.check(action(5, 31)).is_err());
    assert!(game.check(action(40, 30)).is_err());
    assert!(game.check(action(40, 13)).is_err());
    assert!(game.can_apply(action(34, 13)));
    assert!(matches!(
        game.check(Action::Redeal),
        Err(IllegalMove::NotPlayable)
    ));
    assert!(game.check(Action::Draw).is_err());
    table.draw();
    assert_eq!(table.game.move_count(), 0);

    let geometry = GenericBoard::for_game(&table.game);
    let hit = |table: &GenericTable, index| {
        let area = geometry.slot(ZoneId(index)).unwrap();
        let card = geometry.hit(&table.game, area.center()).unwrap();
        Spot {
            zone: card.zone,
            index: card.index,
        }
    };
    assert!(geometry
        .hit(&table.game, geometry.slot(aces).unwrap().center())
        .is_none());
    table.transfer(hit(&table, 40), hit(&table, 31));
    assert_eq!(table.game.move_count(), 1);
    table.change_pile(table.ordinal(spot(34)) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, spot(34));
    table.activate(table.focus);
    table.change_pile(table.ordinal(spot(13)) as i32 - table.ordinal(table.focus) as i32);
    table.activate(table.focus);
    assert_eq!(table.game.move_count(), 2);
    assert_eq!(table.game.zone(ZoneId(13))[0].card.rank, Rank::Two);
    identities(&table);
    Ok(())
}

#[test]
fn gaps_only_redeals_when_stuck_and_keeps_only_correct_prefixes() -> std::io::Result<()> {
    let mut table = GenericTable::new(GAPS, 45668)?;
    let count = |t: &GenericTable| StockAmounts::for_game(&t.game).current;
    assert_eq!(count(&table), Some(StockAmount::Redeals(2)));
    assert_eq!(
        StockDisplay::for_game(&table.game),
        Some(StockDisplay::Waiting("Play cards"))
    );
    for [from, to] in [
        [17, 0],
        [16, 11],
        [25, 16],
        [28, 17],
        [1, 25],
        [37, 1],
        [19, 28],
        [10, 32],
        [13, 10],
        [31, 13],
        [21, 31],
        [23, 21],
        [42, 23],
        [38, 34],
        [39, 37],
        [8, 39],
        [3, 8],
        [40, 3],
        [41, 40],
        [35, 41],
        [43, 42],
        [49, 43],
        [51, 35],
        [2, 38],
        [36, 2],
        [44, 36],
        [45, 44],
        [47, 45],
        [15, 47],
        [48, 15],
        [16, 48],
        [17, 49],
        [50, 16],
        [18, 50],
    ] {
        transfer(&mut table, from, to);
    }
    assert_eq!(holes(&table), [17, 18, 19, 51]);
    assert_eq!(table.game.legal_actions(), [Action::Redeal]);
    assert_eq!(
        StockDisplay::for_game(&table.game),
        Some(StockDisplay::Ready("Redeal (D)"))
    );
    assert_eq!(assist::hints(&table.game), [Action::Redeal]);
    let before = table.game.clone();
    table.toggle_autoplay();
    table.advance_autoplay(0., false);
    assert_eq!(table.game, before);
    assert!(table.autoplay_enabled());
    assert_eq!(table.game.redeals_used(), 0);
    table.toggle_autoplay();
    let geometry = GenericBoard::for_game(&table.game);
    let control = geometry
        .hit(&table.game, geometry.slot(ZoneId(52)).unwrap().center())
        .unwrap();
    table.activate(Spot {
        zone: control.zone,
        index: control.index,
    });
    assert_eq!(table.game.redeals_used(), 1);
    assert_eq!(count(&table), Some(StockAmount::Redeals(1)));
    assert_eq!(holes(&table), [3, 14, 26, 51]);
    for fixed in [0, 1, 2, 13].into_iter().chain(39..52) {
        assert_eq!(table.game.zone(ZoneId(fixed)), before.zone(ZoneId(fixed)));
    }
    identities(&table);
    let after = table.game.clone();
    let restored = restore(&table);
    assert_eq!(restored.game.view(), after.view());
    assert_eq!(restored.game.redeals_used(), 1);
    assert_eq!(count(&restored), Some(StockAmount::Redeals(1)));
    table.undo();
    assert_eq!(count(&table), Some(StockAmount::Redeals(2)));
    assert_eq!(table.game.view(), before.view());
    assert_eq!(table.game.redeals_used(), 0);
    table.redo();
    assert_eq!(table.game.view(), after.view());
    table.undo();
    table.draw();
    assert_eq!(table.game.view(), after.view());

    for _ in 0..2000 {
        if table.game.redeals_used() == 2 && table.game.legal_actions().is_empty() {
            break;
        }
        let next = table.game.legal_actions()[0];
        match next {
            Action::Move { from, to, .. } => transfer(&mut table, from.0, to.0),
            Action::Redeal => {
                let ready = Some(StockDisplay::Ready("Redeal (D)"));
                let exhausted = Some(StockDisplay::Exhausted("No redeals"));
                assert_eq!(StockDisplay::for_game(&table.game), ready);
                table.draw();
                assert_eq!(table.game.redeals_used(), 2);
                assert_eq!(count(&table), Some(StockAmount::Redeals(0)));
                assert_eq!(count(&restore(&table)), Some(StockAmount::Redeals(0)));
                // The appearance changes immediately, not when the board is lost.
                assert_eq!(StockDisplay::for_game(&table.game), exhausted);
                assert_eq!(StockDisplay::for_game(&restore(&table).game), exhausted);
                table.undo();
                assert_eq!(StockDisplay::for_game(&table.game), ready);
                assert_eq!(count(&table), Some(StockAmount::Redeals(1)));
                table.redo();
                assert_eq!(count(&table), Some(StockAmount::Redeals(0)));
                assert_eq!(StockDisplay::for_game(&table.game), exhausted);
            }
            _ => panic!("unexpected action"),
        }
    }
    assert_eq!(table.game.redeals_used(), 2);
    assert_eq!(table.game.outcome(), Outcome::Stuck);
    assert_eq!(
        table.game.check(Action::Redeal),
        Err(IllegalMove::NoRedeals)
    );
    let before = table.game.move_count();
    table.draw();
    assert_eq!(table.game.move_count(), before);
    identities(&table);
    Ok(())
}

#[test]
fn gaps_shared_board_fits_and_seeded_redeal_win_survives_checkpoint() -> std::io::Result<()> {
    let mut table = GenericTable::new(GAPS, 22)?;
    for (width, height) in [(640., 800.), (1000., 700.), (1900., 700.)] {
        let scale = (width / 1000_f32).min(height / 685.);
        let left = (1000. - width / scale) / 2.;
        board::set_visible_span(left, width / scale);
        board::set_extra_height((height / scale - 685.).max(0.));
        let geometry = GenericBoard::for_game(&table.game);
        for id in (0..53).map(ZoneId) {
            let rect = geometry.slot(id).unwrap();
            let screen = vec2((rect.center().x - left) * scale, rect.center().y * scale);
            assert!(screen.x > 0. && screen.x < width && screen.y > 0. && screen.y < height);
            assert_eq!(
                geometry
                    .hit(&table.game, vec2(screen.x / scale + left, screen.y / scale))
                    .unwrap()
                    .zone,
                id
            );
            for prev in (0..id.0).map(ZoneId) {
                assert!(!rect.overlaps(&geometry.slot(prev).unwrap()));
            }
        }
        let control = geometry.slot(ZoneId(52)).unwrap();
        assert!(control.y + control.h < board::TABLEAU_BOTTOM + board::extra_height());
        let hole = geometry.slot(ZoneId(12)).unwrap();
        assert_eq!(
            geometry
                .hit(&table.game, vec2(hole.x + 2., hole.y + 2.))
                .unwrap()
                .zone,
            ZoneId(12)
        );
    }
    const MOVES: &[(u16, u16)] = &[
        (32, 39),
        (8, 36),
        (51, 20),
        (27, 51),
        (48, 32),
        (4, 8),
        (14, 48),
        (12, 4),
        (2, 14),
        (40, 17),
        (45, 40),
        (44, 2),
        (0, 44),
        (18, 0),
        (3, 45),
        (19, 12),
        (13, 3),
        (30, 13),
        (15, 30),
        (5, 15),
        (26, 5),
        (41, 26),
        (16, 27),
        (25, 41),
        (49, 25),
        (33, 18),
        (7, 19),
        (10, 16),
        (21, 33),
        (38, 49),
        (24, 21),
        (35, 10),
        (28, 24),
        (17, 28),
        (42, 35),
        (34, 42),
        (37, 34),
        (29, 17),
        (18, 29),
        (47, 37),
        (31, 47),
        (48, 38),
        (32, 48),
        (30, 18),
        (19, 30),
        (8, 31),
        (11, 32),
        (36, 11),
        (22, 19),
        (25, 22),
        (46, 25),
        (4, 46),
        (23, 36),
        (14, 4),
        (9, 14),
        (6, 23),
        (52, 52),
        (19, 43),
        (10, 15),
        (20, 33),
        (46, 1),
        (8, 19),
        (44, 10),
        (11, 44),
        (47, 46),
        (16, 11),
        (51, 16),
        (4, 47),
        (48, 20),
        (45, 51),
        (24, 45),
        (21, 24),
        (17, 48),
        (34, 17),
        (9, 34),
        (7, 21),
        (18, 7),
        (49, 18),
        (22, 49),
        (19, 8),
        (25, 19),
        (3, 25),
        (20, 9),
        (2, 20),
        (35, 2),
        (10, 35),
        (50, 3),
        (51, 4),
        (21, 10),
        (38, 21),
        (36, 22),
        (11, 36),
        (5, 38),
        (46, 5),
        (6, 46),
        (47, 6),
        (7, 47),
        (48, 7),
        (8, 48),
        (49, 8),
        (9, 49),
        (23, 9),
        (10, 50),
        (24, 10),
        (37, 23),
        (12, 37),
        (38, 24),
        (25, 11),
    ];
    for &(from, to) in &MOVES[..MOVES.len() - 1] {
        if from == 52 {
            assert_eq!(table.game.legal_actions(), [Action::Redeal]);
            table.draw();
        } else {
            transfer(&mut table, from, to);
        }
    }
    let mut restored = restore(&table);
    assert_eq!(restored.game.view(), table.game.view());
    assert_eq!(restored.game.redeals_used(), 1);
    let &(from, to) = MOVES.last().unwrap();
    transfer(&mut restored, from, to);
    assert_eq!(restored.game.outcome(), Outcome::Won);
    assert_eq!(holes(&restored), [12, 25, 38, 51]);
    assert!(restored.game.legal_actions().is_empty());
    assert_eq!(
        restored.game.check(Action::Redeal),
        Err(IllegalMove::GameOver)
    );
    assert_eq!(restored.observe_win().unwrap().moves, MOVES.len() as u64);
    identities(&restored);
    restored.undo();
    assert!(!restored.game.is_won());
    restored.redo();
    assert!(restored.game.is_won());
    Ok(())
}

#[test]
fn gaps_auto_finishes_only_when_legal_moves_can_extend_every_remaining_row() -> std::io::Result<()>
{
    // Seed 27597, human/manual prefix of a known no-redeal win. Auto can
    // complete this position without ever moving a card from a solved prefix.
    const PREFIX: &[(u16, u16)] = &[
        (7, 1),
        (51, 3),
        (47, 7),
        (48, 30),
        (9, 33),
        (2, 9),
        (45, 2),
        (13, 45),
        (14, 13),
        (10, 14),
        (3, 10),
        (18, 3),
        (41, 18),
        (37, 41),
        (46, 37),
        (36, 46),
        (15, 36),
        (40, 15),
        (26, 40),
        (25, 26),
        (37, 47),
        (42, 37),
        (38, 42),
        (24, 38),
        (35, 24),
        (36, 25),
        (28, 35),
        (16, 28),
        (41, 16),
        (23, 36),
        (34, 48),
        (27, 34),
        (44, 27),
        (32, 44),
        (0, 32),
        (29, 0),
        (8, 29),
        (4, 8),
        (17, 4),
        (42, 17),
        (22, 51),
        (39, 22),
        (19, 39),
        (40, 23),
        (43, 40),
        (44, 41),
        (33, 42),
        (34, 43),
        (28, 44),
        (45, 28),
        (29, 45),
        (46, 29),
        (9, 46),
        (20, 9),
        (1, 33),
        (30, 1),
        (47, 30),
        (10, 47),
        (12, 10),
        (49, 12),
        (2, 34),
        (11, 2),
        (5, 11),
        (18, 5),
        (31, 18),
        (32, 19),
        (33, 20),
        (48, 31),
        (21, 48),
        (22, 49),
        (34, 21),
        (3, 22),
        (35, 32),
        (36, 33),
        (24, 34),
        (25, 35),
        (37, 36),
        (38, 37),
        (12, 3),
        (50, 12),
    ];
    let mut table = GenericTable::new(GAPS, 27597)?;
    let opening = table.game.clone();
    assert!(!opening.legal_actions().is_empty());
    assert!(assist::gap_finish_plan(&opening).is_none());
    table.toggle_autoplay();
    table.advance_autoplay(1., false);
    assert_eq!(table.game, opening);
    assert!(table.autoplay_enabled());
    for &(from, to) in PREFIX {
        transfer(&mut table, from, to);
    }
    let before = table.game.clone();
    let plan = assist::gap_finish_plan(&before).expect("known visible finish");
    assert_eq!(plan.len(), 11);
    assert_eq!(plan[0], action(23, 50));
    assert_eq!(plan[10], action(51, 11));
    let prefixes = [4, 10, 12, 11];
    let mut expected = before.clone();
    table.advance_autoplay(4., true);
    assert_eq!(table.game.view(), before.view());
    // Releasing the manual drag re-arms Auto before its next paced tick.
    table.advance_autoplay(5., false);
    assert_eq!(table.game.view(), before.view());
    assert!(table.autoplay);
    for (i, action) in plan.into_iter().enumerate() {
        let t = 20. + 10. * i as f64;
        assert!(matches!(action, Action::Move { count: 1, .. }));
        expected.apply(action).unwrap();
        table.advance_autoplay(t, false);
        assert_eq!(
            table.game.move_count(),
            PREFIX.len() + i + 1,
            "automatic step {i}"
        );
        assert_eq!(table.game.view(), expected.view());
        table.advance_autoplay(t, false);
        assert_eq!(table.game.move_count(), PREFIX.len() + i + 1);
        assert_eq!(table.message, "Safe row placement.");
        assert_eq!(table.game.redeals_used(), 0);
        for (row, len) in prefixes.into_iter().enumerate() {
            for col in 0..len {
                let id = ZoneId((row * 13 + col) as u16);
                assert_eq!(table.game.zone(id), before.zone(id));
            }
        }
        identities(&table);
    }
    assert!(table.game.is_won());
    assert_eq!(holes(&table), [12, 25, 38, 51]);
    table.undo();
    assert!(!table.game.is_won());
    assert!(table.autoplay_enabled() && !table.autoplay);
    table.advance_autoplay(900., false);
    assert_eq!(table.game.move_count(), 90);
    table.redo();
    assert!(table.game.is_won());
    assert_eq!(table.observe_win().unwrap().moves, 91);
    assert!(table.observe_win().is_none());
    Ok(())
}
