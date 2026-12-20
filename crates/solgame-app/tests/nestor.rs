use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    assist, nestor::NESTOR, save::SaveGame, Action, DealStep, Game as _, RuleGame, ZoneId, ZoneRole,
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
fn nestor_rectifies_and_preserves_every_card_for_many_deals() {
    let spec = solgame_core::engine::nestor::nestor();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let reserve = spec.zones_of(ZoneRole::Reserve);
    assert_eq!((cols.len(), reserve.len()), (8, 4));
    for seed in (0..4096).chain([u64::MAX, u64::MAX - 1]) {
        let game = RuleGame::new(spec.clone(), seed).unwrap();
        let mut ids = std::collections::BTreeSet::new();
        for &zone in &cols {
            let cards = game.zone(zone);
            let mut ranks = std::collections::BTreeSet::new();
            assert_eq!(cards.len(), 6, "seed {seed}");
            for card in cards {
                assert!(
                    card.face_up && ranks.insert(card.card.rank.value()),
                    "seed {seed} zone {zone:?}"
                );
                assert!(ids.insert(card.instance.0), "seed {seed}");
            }
        }
        for &zone in &reserve {
            let pile = game.zone(zone);
            assert_eq!(pile.len(), 1);
            assert!(pile[0].face_up && ids.insert(pile[0].instance.0));
        }
        assert_eq!(
            ids.into_iter().collect::<Vec<_>>(),
            (0..52).collect::<Vec<_>>()
        );
    }
    let seed_0 = RuleGame::new(spec.clone(), 0).unwrap();
    let tops: Vec<_> = cols
        .iter()
        .map(|&zone| seed_0.zone(zone).last().unwrap().instance.0)
        .collect();
    let extra: Vec<_> = reserve
        .iter()
        .map(|&zone| seed_0.zone(zone)[0].instance.0)
        .collect();
    assert_eq!(tops, [32, 47, 27, 13, 26, 7, 9, 46]);
    assert_eq!(extra, [37, 33, 30, 40]);

    let seed_170 = RuleGame::new(spec.clone(), 170).unwrap();
    let ids = |zone| {
        seed_170
            .zone(zone)
            .iter()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>()
    };
    // First stalled column acquires the earliest suitable earlier card (♦2);
    // the front candidate (♥A) takes its old position without moving others.
    assert_eq!(ids(cols[0]), [26, 30, 50, 20, 38, 18]);
    assert_eq!(ids(cols[7]), [45, 5, 13, 49, 48, 14]);
    assert_eq!(
        reserve.iter().map(|&zone| ids(zone)[0]).collect::<Vec<_>>(),
        [0, 44, 10, 36]
    );
    assert_eq!(seed_170, RuleGame::new(spec.clone(), 170).unwrap());

    let mut invalid = (*spec).clone();
    invalid.decks = 2;
    assert!(invalid.validate().is_err());
    let mut preceded = (*solgame_core::engine::nestor::nestor()).clone();
    preceded.deal.insert(
        0,
        DealStep::OneEach {
            role: ZoneRole::Reserve,
            face_up: true,
        },
    );
    assert!(RuleGame::new(std::sync::Arc::new(preceded), 0).is_err());
}

#[test]
fn nestor_matches_only_exposed_tops_and_gives_each_reserve_its_own_input() -> std::io::Result<()> {
    let mut table = GenericTable::new(NESTOR, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let reserve = spec.zones_of(ZoneRole::Reserve);
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), NESTOR);
    assert!(!table.has_stock());
    assert!(table.game.check(Action::Draw).is_err());
    assert!(table.game.check(Action::Fill).is_err());
    assert!(!table.game.can_apply(Action::Remove(cols[0])));
    assert!(!table.game.can_apply(Action::Pair(cols[3], cols[3])));
    assert!(!table.game.can_apply(Action::Pair(cols[2], reserve[0])));
    assert!(table
        .lift(Spot {
            zone: cols[2],
            index: 4
        })
        .is_none());
    assert!(assist::hints(&table.game).contains(&Action::Pair(cols[3], cols[4])));
    assert!(assist::hints(&table.game).contains(&Action::Pair(cols[2], reserve[3])));
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..13 {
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
    let before = table.game.clone();
    let source = top(&table, &geometry, cols[2]);
    let target = top(&table, &geometry, reserve[3]);
    table.change_pile(table.ordinal(source) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, source);
    table.activate(table.focus);
    table.change_pile(table.ordinal(target) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, target);
    table.activate(table.focus);
    assert_eq!(table.game.zone(discard).len(), 2);
    assert!(table.game.zone(reserve[3]).is_empty());
    assert!(table.lift(top(&table, &geometry, reserve[3])).is_none());
    assert!(reserve[..3]
        .iter()
        .all(|&zone| table.game.zone(zone) == before.zone(zone)));
    table.undo();
    assert_eq!(table.game, before);
    table.redo();
    assert_eq!(table.game.zone(discard).len(), 2);

    let mut equal_reserves = GenericTable::new(NESTOR, 4)?;
    equal_reserves.transfer(
        top(&equal_reserves, &geometry, reserve[2]),
        top(&equal_reserves, &geometry, reserve[3]),
    );
    assert_eq!(equal_reserves.game.zone(discard).len(), 2);
    assert!(equal_reserves.game.zone(reserve[2]).is_empty());
    assert!(equal_reserves.game.zone(reserve[3]).is_empty());
    Ok(())
}

#[test]
fn nestor_seed_0_wins_through_twenty_six_pairs_and_resumes() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (2, 11),
        (1, 2),
        (0, 1),
        (0, 10),
        (3, 4),
        (0, 4),
        (0, 4),
        (3, 6),
        (2, 6),
        (5, 7),
        (1, 7),
        (3, 5),
        (2, 5),
        (2, 6),
        (3, 6),
        (2, 6),
        (6, 7),
        (5, 7),
        (3, 5),
        (7, 8),
        (1, 7),
        (0, 1),
        (0, 4),
        (1, 3),
        (4, 5),
        (4, 9),
    ];
    let mut table = GenericTable::new(NESTOR, 0)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Reserve));
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-nestor-win"));
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
        }
        table.transfer(
            top(&table, &geometry, piles[from]),
            top(&table, &geometry, piles[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(table.game.is_won());
    assert!(piles.iter().all(|&zone| table.game.zone(zone).is_empty()));
    assert_eq!(table.game.zone(discard).len(), 52);
    Ok(())
}
