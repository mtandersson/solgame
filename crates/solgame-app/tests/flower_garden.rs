use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{flower_garden::FLOWER_GARDEN, save::SaveGame, Action, Game as _, ZoneId, ZoneRole},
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

fn one(from: ZoneId, to: ZoneId) -> Action {
    Action::Move { from, to, count: 1 }
}

#[test]
fn flower_garden_bouquet_cards_are_independent_and_checkpoint_cleanly() -> std::io::Result<()> {
    let mut table = GenericTable::new(FLOWER_GARDEN, 0)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let bouquet = spec.zones_of(ZoneRole::Reserve);
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), FLOWER_GARDEN);
    assert_eq!((columns.len(), bases.len(), bouquet.len()), (6, 4, 16));
    assert!(!table.has_stock());
    assert!(spec.first_of(ZoneRole::Waste).is_none());
    assert!(table.game.check(Action::Draw).is_err());
    let ids: Vec<_> = bouquet
        .iter()
        .map(|&zone| table.game.zone(zone)[0].instance.0)
        .collect();
    assert_eq!(
        ids,
        [38, 50, 7, 34, 6, 10, 0, 15, 9, 44, 24, 14, 40, 8, 36, 46]
    );
    for &zone in &columns {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 6);
        assert!(pile.iter().all(|card| card.face_up));
    }
    assert!(bouquet
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 1 && table.game.zone(zone)[0].face_up));

    let initial = table.game.clone();
    let ace = table.game.zone(bouquet[6])[0];
    assert_eq!((ace.card.suit, ace.card.rank), (Suit::Clubs, Rank::Ace));
    assert!(table.game.check(one(bouquet[6], bases[1])).is_err());
    let source = top(&table, &board, bouquet[6]);
    let ordinal = table.ordinal(source);
    table.change_pile(ordinal as i32);
    assert_eq!(table.focus, source);
    table.activate(table.focus);
    table.activate(top(&table, &board, bases[0]));
    assert_eq!(table.game.zone(bases[0]), &[ace]);
    assert!(table.game.zone(bouquet[6]).is_empty());
    assert!(bouquet[..6]
        .iter()
        .all(|&zone| table.game.zone(zone) == initial.zone(zone)));
    assert!(table.game.check(one(columns[4], bouquet[6])).is_err());
    assert!(table.game.check(one(bases[0], columns[4])).is_err());
    assert!(table.game.check(one(columns[2], columns[5])).is_err()); // equal rank, not descending
    assert!(table
        .lift(Spot {
            zone: columns[3],
            index: 4
        })
        .is_none());

    let two = table.game.zone(bouquet[11])[0];
    let three = *table.game.zone(columns[3]).last().unwrap();
    assert_eq!((two.card.suit, two.card.rank), (Suit::Diamonds, Rank::Two));
    assert_eq!(
        (three.card.suit, three.card.rank),
        (Suit::Hearts, Rank::Three)
    );
    assert!(table.game.check(one(bouquet[11], columns[3])).is_ok());
    let before = table.game.clone();
    table.transfer(
        top(&table, &board, bouquet[11]),
        top(&table, &board, columns[3]),
    );
    assert_eq!(table.game.zone(columns[3]).last(), Some(&two));
    assert!(table.game.zone(bouquet[11]).is_empty());
    assert!(table
        .game
        .check(Action::Move {
            from: columns[3],
            to: columns[0],
            count: 2
        })
        .is_err());

    let history = History::new(std::env::temp_dir().join("solgame-flower-garden-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game, before);
    restored.redo();
    assert_eq!(restored.game, table.game);
    Ok(())
}

#[test]
fn flower_garden_hits_every_bouquet_card_and_board_pile_in_three_aspect_ratios(
) -> std::io::Result<()> {
    let table = GenericTable::new(FLOWER_GARDEN, 0)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.spec().zones.len(), 26);
    assert!(geometry.places_own_zones());
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..26 {
            let zone = ZoneId(n);
            let area = geometry.slot(zone).unwrap();
            let physical = vec2((area.center().x - left) * scale, area.center().y * scale);
            assert!(
                physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
            );
            assert_eq!(top(&table, &geometry, zone).zone, zone);
        }
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}
