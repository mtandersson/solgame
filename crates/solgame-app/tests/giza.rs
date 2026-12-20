use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{assist, pyramid::GIZA, save::SaveGame, Action, Game as _, ZoneId, ZoneRole},
    Rank, Suit,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let area = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    // The top strip of a pyramid card is visible above the cards that cover it.
    let point = if table.game.spec().zones[zone.index()].role == ZoneRole::Pyramid {
        vec2(area.center().x, area.y + 8.)
    } else {
        area.center()
    };
    let hit = board.hit(&table.game, point).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

#[test]
fn giza_requires_both_covers_removed_and_exposes_only_side_tops() -> std::io::Result<()> {
    let mut table = GenericTable::new(GIZA, 0)?;
    let spec = table.game.spec();
    let pyramid = spec.zones_of(ZoneRole::Pyramid);
    let side = spec.zones_of(ZoneRole::Tableau);
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), GIZA);
    assert_eq!((pyramid.len(), side.len()), (28, 8));
    assert!(!table.has_stock());
    assert!(table.game.check(Action::Draw).is_err());
    let mut ids = std::collections::BTreeSet::new();
    for &zone in pyramid.iter().chain(&side) {
        let pile = table.game.zone(zone);
        assert!(pile
            .iter()
            .all(|card| card.face_up && ids.insert(card.instance.0)));
        assert_eq!(pile.len(), if pyramid.contains(&zone) { 1 } else { 3 });
    }
    assert_eq!(ids.len(), 52);
    let lower = pyramid[15];
    let card = table.game.zone(lower)[0].card;
    assert_eq!((card.rank, card.suit), (Rank::Three, Suit::Clubs));
    assert_eq!(
        spec.zones[lower.index()].blocked_by,
        [pyramid[21], pyramid[22]]
    );
    let mixed = Action::Pair(lower, side[0]);
    assert!(table.game.check(mixed).is_err());
    assert!(table.lift(top(&table, &geometry, lower)).is_none());
    assert_eq!(table.game.zone(pyramid[1])[0].card.rank, Rank::King);
    assert!(table.game.check(Action::Remove(pyramid[1])).is_err());
    assert_eq!(table.game.zone(side[0])[1].card.rank, Rank::King);
    assert!(table
        .lift(Spot {
            zone: side[0],
            index: 1
        })
        .is_none());
    assert!(table.game.check(Action::Remove(side[0])).is_err());

    table.transfer(
        top(&table, &geometry, pyramid[21]),
        top(&table, &geometry, pyramid[24]),
    );
    assert!(!table.game.can_apply(mixed));
    table.transfer(
        top(&table, &geometry, pyramid[27]),
        top(&table, &geometry, side[7]),
    );
    assert_eq!(
        table.game.zone(side[7]).last().unwrap().card.rank,
        Rank::Three
    );
    assert!(!table.game.can_apply(mixed));
    table.transfer(
        top(&table, &geometry, pyramid[22]),
        top(&table, &geometry, side[7]),
    );
    assert!(assist::hints(&table.game).contains(&mixed));
    let before_pair = table.game.clone();
    let source = top(&table, &geometry, lower);
    let target = top(&table, &geometry, side[0]);
    table.change_pile(table.ordinal(source) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, source);
    table.activate(table.focus);
    table.change_pile(table.ordinal(target) as i32 - table.ordinal(table.focus) as i32);
    assert_eq!(table.focus, target);
    table.activate(table.focus);
    assert_eq!(table.game.zone(discard).len(), 8);
    assert_eq!(
        table.game.zone(side[0]).last().unwrap().card.rank,
        Rank::King
    );
    assert!(table.game.can_apply(Action::Remove(side[0])));
    let history = History::new(std::env::temp_dir().join("solgame-giza-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game, before_pair);
    restored.redo();
    assert_eq!(restored.game, table.game);
    table.activate(top(&table, &geometry, side[0]));
    assert_eq!(table.game.zone(discard).len(), 9);
    assert_eq!(table.game.zone(side[0])[0].card.rank, Rank::Ten);
    Ok(())
}

#[test]
fn giza_shares_one_responsive_board_without_side_pyramid_overlap() -> std::io::Result<()> {
    let table = GenericTable::new(GIZA, 0)?;
    let spec = table.game.spec();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let pyramid = spec.zones_of(ZoneRole::Pyramid);
    let side = spec.zones_of(ZoneRole::Tableau);
    let geometry = GenericBoard::for_game(&table.game);
    assert!(geometry.places_own_zones());
    for (width, height) in [(620_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        let pyramid_right = pyramid
            .iter()
            .map(|&z| geometry.slot(z).unwrap().right())
            .fold(0., f32::max);
        assert!(side
            .iter()
            .all(|&z| geometry.slot(z).unwrap().x > pyramid_right));
        for n in 0..37 {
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
fn giza_seed_1_can_clear_the_pyramid_but_wins_only_after_all_side_cards() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (21, 35),
        (22, 35),
        (15, 35),
        (30, 31),
        (25, 31),
        (26, 30),
        (19, 23),
        (16, 16),
        (10, 27),
        (20, 28),
        (24, 28),
        (18, 32),
        (13, 17),
        (11, 33),
        (6, 29),
        (30, 30),
        (32, 32),
        (12, 32),
        (7, 34),
        (3, 28),
        (8, 14),
        (4, 9),
        (5, 33),
        (2, 29),
        (33, 34),
        (1, 34),
        (0, 31),
        (29, 29),
    ];
    let mut table = GenericTable::new(GIZA, 1)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Pyramid);
    piles.extend(spec.zones_of(ZoneRole::Tableau));
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-giza-win"));
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 1 {
            assert!(piles[..28]
                .iter()
                .all(|&zone| table.game.zone(zone).is_empty()));
            assert_eq!(table.game.zone(discard).len(), 51);
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let restored = GenericTable::from_save(saved, &history)?;
            assert_eq!(restored.game, table.game);
            table = restored;
        }
        if from == to {
            table.activate(top(&table, &geometry, piles[from]));
        } else {
            table.transfer(
                top(&table, &geometry, piles[from]),
                top(&table, &geometry, piles[to]),
            );
        }
        assert_eq!(table.game.move_count(), turn + 1);
    }
    assert!(table.game.is_won());
    assert!(piles.iter().all(|&zone| table.game.zone(zone).is_empty()));
    assert_eq!(table.game.zone(discard).len(), 52);
    Ok(())
}
