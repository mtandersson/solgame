use macroquad::math::vec2;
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
    assert_eq!(assist::hints(&table.game), [Action::Redeal]);
    let before = table.game.clone();
    let geometry = GenericBoard::for_game(&table.game);
    let control = geometry
        .hit(&table.game, geometry.slot(ZoneId(52)).unwrap().center())
        .unwrap();
    table.activate(Spot {
        zone: control.zone,
        index: control.index,
    });
    assert_eq!(table.game.redeals_used(), 1);
    assert_eq!(holes(&table), [3, 14, 26, 51]);
    for fixed in [0, 1, 2, 13].into_iter().chain(39..52) {
        assert_eq!(table.game.zone(ZoneId(fixed)), before.zone(ZoneId(fixed)));
    }
    identities(&table);
    let after = table.game.clone();
    let restored = restore(&table);
    assert_eq!(restored.game.view(), after.view());
    assert_eq!(restored.game.redeals_used(), 1);
    table.undo();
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
            Action::Redeal => table.draw(),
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
        assert!(control.y + control.h < board::TABLEAU_BOTTOM);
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
