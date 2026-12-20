use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{fan::FAN, save::SaveGame, Action, Game as _, ZoneId, ZoneRole},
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
fn fan_plays_suited_singles_and_only_kings_fill_vacancies() -> std::io::Result<()> {
    let mut table = GenericTable::new(FAN, 1)?;
    let spec = table.game.spec();
    let fans = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), FAN);
    assert_eq!((fans.len(), bases.len()), (18, 4));
    assert!(!table.has_stock());
    assert!(spec.first_of(ZoneRole::Waste).is_none());
    assert!(table.game.check(Action::Draw).is_err());
    assert!(fans[..17]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 3));
    assert_eq!(table.game.zone(fans[17]).len(), 1);
    let dealt: Vec<_> = fans
        .iter()
        .flat_map(|&zone| table.game.zone(zone))
        .collect();
    assert!(dealt.iter().all(|card| card.face_up));
    assert_eq!(
        dealt
            .iter()
            .map(|card| card.instance.0)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        52
    );
    let ace = table.game.zone(fans[17])[0];
    assert_eq!((ace.card.rank, ace.card.suit), (Rank::Ace, Suit::Hearts));
    assert!(table.game.check(one(fans[17], bases[1])).is_err());
    table.activate(top(&table, &board, fans[17]));
    table.activate(top(&table, &board, bases[2]));
    assert_eq!(table.game.zone(bases[2]), &[ace]);
    assert!(table.game.zone(fans[17]).is_empty());
    assert!(table.game.check(one(bases[2], fans[17])).is_err());
    assert!(table.game.check(one(fans[0], fans[17])).is_err());
    let king = *table.game.zone(fans[5]).last().unwrap();
    assert_eq!(
        (king.card.rank, king.card.suit),
        (Rank::King, Suit::Diamonds)
    );
    let before = table.game.clone();
    table.transfer(top(&table, &board, fans[5]), top(&table, &board, fans[17]));
    assert_eq!(table.game.zone(fans[17]), &[king]);
    table.undo();
    assert_eq!(table.game, before);
    table.redo();
    assert_eq!(table.game.zone(fans[17]), &[king]);
    let seven = *table.game.zone(fans[0]).last().unwrap();
    assert_eq!(
        (seven.card.rank, seven.card.suit),
        (Rank::Seven, Suit::Hearts)
    );
    assert!(table.game.check(one(fans[16], fans[13])).is_err());
    let before_build = table.game.clone();
    table.transfer(top(&table, &board, fans[0]), top(&table, &board, fans[13]));
    assert_eq!(table.game.zone(fans[13]).last(), Some(&seven));
    let overlaid = Spot {
        zone: fans[13],
        index: 2,
    };
    assert!(table.lift(overlaid).is_none());
    assert!(table.game.zone(fans[13]).len() == 4);
    let history = History::new(std::env::temp_dir().join("solgame-fan-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut restored = GenericTable::from_save(saved, &history)?;
    assert_eq!(restored.game, table.game);
    restored.undo();
    assert_eq!(restored.game, before_build);
    restored.redo();
    assert_eq!(restored.game, table.game);
    Ok(())
}

#[test]
fn fan_places_every_pile_in_distinct_onscreen_slots() -> std::io::Result<()> {
    let table = GenericTable::new(FAN, 1)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.spec().zones.len(), 22);
    assert!(geometry.places_own_zones());
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..22 {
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

#[test]
fn fan_seed_23_wins_and_long_fans_leave_the_next_row_hittable() -> std::io::Result<()> {
    const WIN: &[(usize, usize)] = &[
        (0, 18),
        (1, 18),
        (11, 21),
        (8, 21),
        (3, 12),
        (6, 8),
        (6, 17),
        (3, 6),
        (3, 8),
        (10, 8),
        (9, 10),
        (13, 3),
        (13, 18),
        (8, 18),
        (8, 18),
        (8, 18),
        (8, 18),
        (4, 18),
        (8, 21),
        (0, 13),
        (1, 8),
        (2, 4),
        (5, 1),
        (5, 2),
        (5, 20),
        (1, 20),
        (1, 20),
        (11, 1),
        (16, 3),
        (16, 3),
        (16, 19),
        (15, 19),
        (15, 19),
        (15, 20),
        (13, 20),
        (13, 20),
        (9, 20),
        (9, 2),
        (14, 2),
        (0, 2),
        (14, 2),
        (14, 19),
        (17, 19),
        (17, 19),
        (12, 19),
        (12, 19),
        (11, 19),
        (12, 20),
        (4, 20),
        (4, 20),
        (3, 20),
        (3, 20),
        (3, 20),
        (4, 18),
        (7, 18),
        (7, 12),
        (7, 19),
        (10, 19),
        (10, 19),
        (8, 19),
        (10, 21),
        (12, 21),
        (12, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (2, 21),
        (1, 21),
        (2, 18),
        (6, 18),
        (6, 18),
    ];
    let mut table = GenericTable::new(FAN, 23)?;
    let spec = table.game.spec();
    let mut piles = spec.zones_of(ZoneRole::Tableau);
    piles.extend(spec.zones_of(ZoneRole::Foundation));
    let board = GenericBoard::for_game(&table.game);
    let mut found_compressed_fan = false;
    for (turn, &(from, to)) in WIN.iter().enumerate() {
        assert!(!table.game.is_won(), "won before turn {turn}");
        table.transfer(
            top(&table, &board, piles[from]),
            top(&table, &board, piles[to]),
        );
        assert_eq!(table.game.move_count(), turn + 1);
        for col in 0..9 {
            let cards = board.card_rects(&table.game, piles[col]);
            let lower = board.slot(piles[9 + col]).unwrap();
            if let Some(last) = cards.last() {
                assert!(last.y + last.h < lower.y);
            }
            if cards.len() >= 5 {
                found_compressed_fan = true;
            }
            assert_eq!(top(&table, &board, piles[9 + col]).zone, piles[9 + col]);
        }
    }
    assert!(found_compressed_fan);
    assert!(table.game.is_won());
    assert!(piles[..18]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));
    assert!(piles[18..]
        .iter()
        .all(|&zone| table.game.zone(zone).len() == 13));
    Ok(())
}
