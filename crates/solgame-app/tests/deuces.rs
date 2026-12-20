use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        assist, forty_thieves::DEUCES, save::SaveGame, Action, Game as _, IllegalMove, ZoneId,
        ZoneRole,
    },
    Rank, Suit,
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
fn act(from: u16, count: u8, to: u16) -> Action {
    Action::Move {
        from: ZoneId(from),
        count,
        to: ZoneId(to),
    }
}
fn play(t: &mut GenericTable, b: &GenericBoard, from: u16, to: u16) {
    let n = t.game.move_count();
    assert!(t.game.can_apply(act(from, 1, to)), "{from}->{to}");
    t.transfer(top(t, b, from), top(t, b, to));
    assert_eq!(t.game.move_count(), n + 1);
}
fn restore(t: &GenericTable) -> GenericTable {
    let h = History::new(std::env::temp_dir().join("solgame-deuces-test"));
    let bytes = t.save().unwrap().encode().unwrap();
    GenericTable::from_save(SaveGame::decode(&bytes).unwrap(), &h).unwrap()
}
fn identities(t: &GenericTable) {
    let mut ids = std::collections::BTreeSet::new();
    for pile in t.game.view().zones {
        for c in pile.cards {
            assert_eq!(c.face_up, pile.role != ZoneRole::Stock);
            assert!(ids.insert(c.instance.0));
        }
    }
    assert_eq!(ids, (0..104).collect());
}

#[test]
fn deuces_opens_two_distinct_foundations_per_suit_and_uses_suited_singles() -> std::io::Result<()> {
    let mut t = GenericTable::new(DEUCES, 0)?;
    let b = GenericBoard::for_game(&t.game);
    assert_eq!(t.game.spec().zones_of(ZoneRole::Foundation).len(), 8);
    assert_eq!(t.game.zone(ZoneId(0)).len(), 86);
    assert!(t.game.zone(ZoneId(1)).is_empty());
    let ids = [53, 66, 27, 40, 1, 14, 79, 92];
    for (i, suit) in Suit::ALL.into_iter().cycle().take(8).enumerate() {
        let z = ZoneId(i as u16 + 2);
        let p = t.game.zone(z);
        assert_eq!(p.len(), 1);
        assert_eq!(
            (p[0].card.rank, p[0].card.suit, p[0].instance.0),
            (Rank::Two, suit, ids[i])
        );
        assert_eq!(t.game.spec().zones[z.index()].capacity, Some(13));
        assert_eq!(top(&t, &b, z.0).zone, z);
    }
    for i in 10..20 {
        assert_eq!(t.game.zone(ZoneId(i)).len(), 1);
    }
    identities(&t);
    assert_eq!(t.game.zone(ZoneId(14))[0].instance.0, 47);
    assert_eq!(t.game.zone(ZoneId(15))[0].instance.0, 48);
    assert!(t.game.check(act(14, 1, 10)).is_err());
    play(&mut t, &b, 14, 15);
    assert!(t.game.zone(ZoneId(14)).is_empty());
    assert!(t.game.check(act(15, 2, 14)).is_err());
    assert!(t.game.can_apply(act(10, 1, 14)));
    t.activate(top(&t, &b, 0));
    assert_eq!(t.game.zone(ZoneId(1)).last().unwrap().instance.0, 13);
    assert!(t.game.check(act(1, 1, 3)).is_err());
    for _ in 1..12 {
        t.draw();
    }
    assert_eq!(t.game.zone(ZoneId(1)).last().unwrap().instance.0, 54);
    for id in [2, 6] {
        assert!(t.game.can_apply(act(1, 1, id)));
    }
    assert_eq!(
        assist::foundation_action(&t.game, ZoneId(1)),
        Some(act(1, 1, 2))
    );
    assert!(t.game.check(act(1, 1, 3)).is_err());
    let before = t.game.clone();
    let from = top(&t, &b, 1);
    let to = top(&t, &b, 6);
    t.change_pile(t.ordinal(from) as i32 - t.ordinal(t.focus) as i32);
    t.activate(t.focus);
    t.change_pile(t.ordinal(to) as i32 - t.ordinal(t.focus) as i32);
    assert_eq!(t.focus, to);
    t.activate(t.focus);
    assert_eq!(t.game.zone(ZoneId(6)).last().unwrap().instance.0, 54);
    assert_eq!(t.game.zone(ZoneId(2)).len(), 1);
    assert_eq!(restore(&t).game.view(), t.game.view());
    t.undo();
    assert_eq!(t.game.view(), before.view());
    play(&mut t, &b, 1, 2);
    while !t.game.zone(ZoneId(0)).is_empty() {
        t.draw();
    }
    assert_eq!(t.game.check(Action::Draw), Err(IllegalMove::NoRedeals));
    identities(&t);
    Ok(())
}

#[test]
fn deuces_wraps_king_to_ace_through_shared_board_after_checkpoint() -> std::io::Result<()> {
    const O: &[(u16, u16)] = &[
        (19, 7),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 8),
        (11, 8),
        (1, 11),
        (10, 11),
        (17, 13),
        (0, 0),
        (1, 16),
        (15, 16),
        (0, 0),
        (1, 10),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 8),
        (0, 0),
        (1, 15),
        (0, 0),
        (1, 17),
        (15, 17),
        (13, 16),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 15),
        (16, 13),
        (0, 0),
        (0, 0),
        (1, 19),
        (13, 16),
        (0, 0),
        (1, 16),
        (18, 16),
        (0, 0),
        (1, 10),
        (0, 0),
        (0, 0),
        (1, 7),
        (17, 7),
        (17, 7),
        (1, 15),
        (16, 17),
        (16, 18),
        (16, 13),
        (18, 13),
        (17, 13),
        (0, 0),
        (1, 17),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 18),
        (0, 0),
        (1, 11),
        (0, 0),
        (1, 6),
        (17, 6),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 6),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 17),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 9),
        (17, 9),
        (0, 0),
        (0, 0),
        (1, 9),
        (11, 9),
        (11, 9),
        (11, 9),
        (0, 0),
        (1, 16),
        (0, 0),
        (1, 15),
        (0, 0),
        (0, 0),
        (1, 4),
        (19, 4),
        (1, 11),
        (0, 0),
        (0, 0),
        (1, 8),
        (13, 17),
        (13, 16),
        (17, 16),
        (1, 17),
        (0, 0),
        (1, 19),
        (1, 19),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (1, 7),
        (16, 7),
        (16, 7),
        (16, 7),
        (16, 7),
        (16, 7),
        (16, 7),
        (1, 16),
        (1, 7),
    ];
    let mut t = GenericTable::new(DEUCES, 1)?;
    let b = GenericBoard::for_game(&t.game);
    for &(from, to) in &O[..O.len() - 1] {
        if from == 0 {
            assert!(t.game.can_apply(Action::Draw));
            t.draw();
        } else {
            play(&mut t, &b, from, to);
        }
    }
    let &(from, to) = O.last().unwrap();
    assert_eq!(t.game.zone(ZoneId(to)).len(), 12);
    let king = t.game.zone(ZoneId(to)).last().unwrap().card;
    let ace = t.game.zone(ZoneId(from)).last().unwrap().card;
    assert_eq!((king.rank, ace.rank), (Rank::King, Rank::Ace));
    assert_eq!(king.suit, ace.suit);
    let mut restored = restore(&t);
    play(&mut restored, &b, from, to);
    let ranks = restored
        .game
        .zone(ZoneId(to))
        .iter()
        .map(|c| c.card.rank.value())
        .collect::<Vec<_>>();
    assert_eq!(ranks, (2..=13).chain([1]).collect::<Vec<_>>());
    assert_eq!(
        restored.game.spec().zones[usize::from(to)].capacity,
        Some(13)
    );
    assert!(!restored.game.can_lift(ZoneId(to), 1));
    identities(&restored);
    restored.undo();
    assert_eq!(restored.game.view(), t.game.view());
    restored.redo();
    assert_eq!(restored.game.zone(ZoneId(to)).len(), 13);
    Ok(())
}

#[test]
fn deuces_all_twenty_positions_have_distinct_hits_at_aspect_limits() -> std::io::Result<()> {
    let t = GenericTable::new(DEUCES, 0)?;
    let b = GenericBoard::for_game(&t.game);
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical = width / scale;
        let left = (1000. - logical) / 2.;
        board::set_visible_span(left, logical);
        board::set_extra_height((height / scale - 685.).max(0.));
        for id in 0..20 {
            let area = b.slot(ZoneId(id)).unwrap();
            let point = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(point.x > 0. && point.x < width && point.y > 0. && point.y < height);
            assert_eq!(top(&t, &b, id).zone, ZoneId(id));
            for prev in 0..id {
                assert!(!area.overlaps(&b.slot(ZoneId(prev)).unwrap()));
            }
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}
