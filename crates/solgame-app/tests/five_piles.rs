use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{assist, five_piles::FIVE_PILES, save::SaveGame, Action, Game as _, ZoneId, ZoneRole},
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
fn five_piles_stock_refills_vacancies_then_diverts_the_final_two_atomically() -> std::io::Result<()>
{
    let mut table = GenericTable::new(FIVE_PILES, 0)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let grace = spec.zones_of(ZoneRole::Reserve);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), FIVE_PILES);
    assert_eq!(
        (cols.len(), grace.len(), table.game.zone(stock).len()),
        (5, 2, 47)
    );
    for (&zone, (suit, rank)) in cols.iter().zip([
        (Suit::Hearts, Rank::Ten),
        (Suit::Clubs, Rank::King),
        (Suit::Hearts, Rank::Four),
        (Suit::Diamonds, Rank::Six),
        (Suit::Spades, Rank::Five),
    ]) {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 1);
        assert_eq!((pile[0].card.suit, pile[0].card.rank), (suit, rank));
        assert!(pile[0].face_up);
    }
    assert!(table.game.check(Action::Draw).is_err());
    assert!(table.game.check(Action::DealRow).is_ok());
    assert!(assist::hints(&table.game).contains(&Action::Remove(cols[1])));
    table.activate(top(&table, &geometry, stock)); // allowed while the King is playable
    assert_eq!(table.game.zone(stock).len(), 42);
    assert!(table.game.zone(discard).is_empty());
    assert!(table
        .lift(Spot {
            zone: cols[1],
            index: 0
        })
        .is_none());
    table.undo();
    table.activate(top(&table, &geometry, cols[1]));
    assert!(table.game.zone(cols[1]).is_empty());
    let focus = top(&table, &geometry, cols[0]);
    let offset = table.ordinal(focus) as i32 - table.ordinal(table.focus) as i32;
    table.change_pile(offset);
    assert_eq!(table.focus, focus);
    table.draw(); // D keeps the keyboard focus on the newly exposed top.
    assert_eq!(table.focus, top(&table, &geometry, cols[0]));
    assert_eq!(table.game.zone(cols[1]).len(), 1);
    assert!(!table.game.can_apply(Action::Pair(cols[1], cols[1])));
    assert!(!table.game.can_apply(Action::Move {
        from: cols[0],
        to: cols[1],
        count: 1
    }));
    for _ in 1..9 {
        table.draw();
    }
    assert_eq!(table.game.zone(stock).len(), 2);
    assert!(grace.iter().all(|&zone| table.game.zone(zone).is_empty()));
    let before = table.game.clone();
    let expected = [before.zone(stock)[1], before.zone(stock)[0]];
    let mut raw = before.clone();
    let events = raw.apply(Action::DealRow).unwrap();
    let to: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            solgame_core::engine::Event::CardsMoved { from, to, count: 1 } if *from == stock => {
                Some(*to)
            }
            _ => None,
        })
        .collect();
    assert_eq!(to, grace);
    table.activate(top(&table, &geometry, stock));
    assert_eq!(table.game, raw);
    assert!(table.game.zone(stock).is_empty());
    assert!(cols
        .iter()
        .all(|&zone| table.game.zone(zone) == before.zone(zone)));
    for (&zone, (card, rank, suit)) in grace.iter().zip([
        (expected[0], Rank::Jack, Suit::Hearts),
        (expected[1], Rank::Eight, Suit::Spades),
    ]) {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 1);
        assert_eq!(pile[0].instance, card.instance);
        assert_eq!((pile[0].card.rank, pile[0].card.suit), (rank, suit));
        assert!(pile[0].face_up);
    }
    assert!(!table.game.can_apply(Action::DealRow));
    table.undo();
    assert_eq!(table.game, before);
    table.redo();
    assert_eq!(table.game, raw);

    let history = History::new(std::env::temp_dir().join("solgame-five-piles-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, table.game);
    let source = top(&resumed, &geometry, grace[0]);
    let target = top(&resumed, &geometry, cols[2]);
    assert!(assist::hints(&resumed.game).contains(&Action::Pair(grace[0], cols[2])));
    resumed.transfer(source, target);
    assert_eq!(resumed.game.zone(discard).len(), 3); // opening King and the pair
    assert!(resumed.game.zone(grace[0]).is_empty());
    assert!(!resumed.game.can_apply(Action::Pair(grace[0], cols[3])));
    assert!(!resumed.game.can_apply(Action::DealRow));
    resumed.undo();
    assert_eq!(resumed.game, table.game);
    Ok(())
}

#[test]
fn five_piles_grace_cards_can_pair_with_each_other_or_discard_a_king() -> std::io::Result<()> {
    for seed in [5, 22] {
        let mut table = GenericTable::new(FIVE_PILES, seed)?;
        let spec = table.game.spec();
        let grace = spec.zones_of(ZoneRole::Reserve);
        let discard = spec.first_of(ZoneRole::Discard).unwrap();
        let geometry = GenericBoard::for_game(&table.game);
        assert!(geometry.places_own_zones());
        for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
            let scale = (width / 1000.).min(height / 685.);
            let logical_width = width / scale;
            let left = (1000. - logical_width) / 2.;
            board::set_visible_span(left, logical_width);
            board::set_extra_height((height / scale - 685.).max(0.));
            for n in 0..9 {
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
        for _ in 0..10 {
            table.draw();
        }
        if seed == 5 {
            assert_eq!(table.game.zone(grace[0])[0].card.rank, Rank::King);
            table.activate(top(&table, &geometry, grace[0]));
            assert_eq!(table.game.zone(discard).len(), 1);
        } else {
            assert!(!table.game.can_apply(Action::Pair(grace[0], grace[0])));
            table.activate(top(&table, &geometry, grace[0]));
            table.activate(top(&table, &geometry, grace[1]));
            assert_eq!(table.game.zone(discard).len(), 2);
            assert!(table.game.zone(grace[1]).is_empty());
        }
        assert!(table.game.zone(grace[0]).is_empty());
    }
    Ok(())
}

#[test]
fn five_piles_seed_6_wins_with_both_grace_cards() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (7, 7),
        (1, 3),
        (7, 7),
        (0, 4),
        (2, 2),
        (7, 7),
        (7, 7),
        (0, 1),
        (3, 4),
        (2, 4),
        (7, 7),
        (0, 4),
        (1, 4),
        (2, 4),
        (3, 3),
        (7, 7),
        (7, 7),
        (3, 3),
        (3, 4),
        (0, 3),
        (0, 1),
        (1, 2),
        (1, 2),
        (7, 7),
        (0, 0),
        (7, 7),
        (0, 2),
        (0, 1),
        (1, 3),
        (0, 3),
        (0, 4),
        (1, 2),
        (1, 3),
        (2, 3),
        (2, 4),
        (7, 7),
        (2, 5),
        (4, 6),
    ];
    let mut table = GenericTable::new(FIVE_PILES, 6)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Reserve));
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let discard = spec.first_of(ZoneRole::Discard).unwrap();
    let geometry = GenericBoard::for_game(&table.game);
    let history = History::new(std::env::temp_dir().join("solgame-five-piles-win"));
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        if turn == WIN.len() - 2 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let recovered = GenericTable::from_save(saved, &history)?;
            assert_eq!(recovered.game, table.game);
            table = recovered;
        }
        if from == 7 {
            table.activate(top(&table, &geometry, stock));
        } else if from == to {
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
