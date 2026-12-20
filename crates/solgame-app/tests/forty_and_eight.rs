use std::collections::{BTreeSet, HashMap};

use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        forty_thieves::{FORTY_AND_EIGHT, FORTY_THIEVES},
        registry,
        save::SaveGame,
        Action, Game as _, IllegalMove, ZoneId, ZoneRole,
    },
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

fn one(table: &mut GenericTable, board: &GenericBoard, from: ZoneId, to: ZoneId) {
    let moves = table.game.move_count();
    table.transfer(top(table, board, from), top(table, board, to));
    assert_eq!(table.game.move_count(), moves + 1);
}

#[test]
fn forty_and_eight_has_eight_open_columns_and_only_suited_single_card_builds() -> std::io::Result<()>
{
    const DEAL: [[usize; 5]; 8] = [
        [86, 63, 10, 4, 71],
        [38, 77, 66, 45, 88],
        [9, 25, 8, 76, 72],
        [22, 85, 95, 33, 29],
        [49, 94, 65, 61, 28],
        [15, 19, 30, 32, 44],
        [56, 93, 23, 5, 27],
        [99, 75, 62, 31, 37],
    ];
    let mut table = GenericTable::new(FORTY_AND_EIGHT, 2)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), FORTY_AND_EIGHT);
    assert_eq!(
        (cols.len(), bases.len(), table.game.zone(stock).len()),
        (8, 8, 64)
    );
    let older = registry::lookup_str(FORTY_THIEVES)
        .unwrap()
        .start(2)
        .unwrap();
    assert_eq!(older.spec().zones_of(ZoneRole::Tableau).len(), 10);
    assert!(table.game.zone(waste).is_empty());
    assert!(bases.iter().all(|&z| table.game.zone(z).is_empty()));
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    let mut ids = BTreeSet::new();
    let mut faces = HashMap::new();
    for pile in table.game.view().zones {
        for card in pile.cards {
            assert!(ids.insert(card.instance.0));
            *faces.entry(card.card).or_insert(0) += 1;
        }
    }
    assert_eq!(ids, (0..104).collect());
    assert_eq!(faces.len(), 52);
    assert!(faces.values().all(|&n| n == 2));
    for (&zone, dealt) in cols.iter().zip(DEAL) {
        let pile = table.game.zone(zone);
        assert!(pile.iter().all(|card| card.face_up));
        assert_eq!(
            pile.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            dealt
        );
        assert_eq!(top(&table, &board, zone).index, 4);
    }

    let wrong = Action::Move {
        from: cols[5],
        to: cols[0],
        count: 1,
    }; // Spade Six onto Diamond Seven.
    assert_eq!(table.game.check(wrong), Err(IllegalMove::DoesNotFit));
    let two = *table.game.zone(cols[6]).last().unwrap();
    assert_eq!((two.card.suit, two.card.rank), (Suit::Hearts, Rank::Two));
    one(&mut table, &board, cols[6], cols[4]);
    assert_eq!(table.game.zone(cols[4]).last(), Some(&two));
    assert!(table
        .game
        .check(Action::Move {
            from: cols[4],
            to: cols[3],
            count: 2
        })
        .is_err());
    let before = table.game.clone();
    table.transfer(
        Spot {
            zone: cols[4],
            index: 4,
        },
        top(&table, &board, cols[3]),
    );
    assert_eq!(table.game, before);
    Ok(())
}

#[test]
fn forty_and_eight_fills_an_empty_column_with_a_non_king_and_resumes_one_redeal(
) -> std::io::Result<()> {
    let mut table = GenericTable::new(FORTY_AND_EIGHT, 597)?;
    let spec = table.game.spec();
    let cols = spec.zones_of(ZoneRole::Tableau);
    let bases = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let waste = spec.first_of(ZoneRole::Waste).unwrap();
    let board = GenericBoard::for_game(&table.game);
    for to in [cols[5], cols[3], cols[6], bases[0], cols[1]] {
        one(&mut table, &board, cols[0], to);
    }
    assert!(table.game.zone(cols[0]).is_empty());
    let card = *table.game.zone(cols[1]).last().unwrap();
    assert_ne!(card.card.rank, Rank::King);
    one(&mut table, &board, cols[1], cols[0]);
    assert_eq!(table.game.zone(cols[0]), &[card]);

    let order: Vec<_> = table
        .game
        .zone(stock)
        .iter()
        .rev()
        .map(|card| card.instance)
        .collect();
    for expected in &order {
        table.activate(top(&table, &board, stock));
        assert_eq!(table.game.zone(waste).last().unwrap().instance, *expected);
    }
    assert!(table.game.zone(stock).is_empty());
    let first_pass = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game.redeals_used(), 1);
    assert_eq!(table.game.zone(stock).len(), 64);
    assert!(table.game.zone(waste).is_empty());

    let history = History::new(std::env::temp_dir().join("solgame-forty-and-eight-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, table.game);
    resumed.undo();
    assert_eq!(resumed.game, first_pass);
    resumed.redo();
    assert_eq!(resumed.game, table.game);
    for expected in &order {
        resumed.activate(top(&resumed, &board, stock));
        assert_eq!(resumed.game.zone(waste).last().unwrap().instance, *expected);
    }
    assert_eq!(
        resumed.game.check(Action::Draw),
        Err(IllegalMove::NoRedeals)
    );
    let end = resumed.game.clone();
    resumed.activate(top(&resumed, &board, stock));
    assert_eq!(resumed.game, end);
    Ok(())
}

#[test]
fn forty_and_eight_has_eighteen_hittable_piles_in_three_aspect_ratios() -> std::io::Result<()> {
    let table = GenericTable::new(FORTY_AND_EIGHT, 2)?;
    let geometry = GenericBoard::for_game(&table.game);
    assert!(!geometry.places_own_zones());
    assert_eq!(table.game.spec().zones.len(), 18);
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for n in 0..18 {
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
