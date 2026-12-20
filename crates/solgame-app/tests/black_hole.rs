use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        black_hole::BLACK_HOLE, save::SaveGame, Action, Game as _, Outcome, ZoneId, ZoneRole,
    },
    Rank, Suit,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let rect = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, rect.center()).unwrap();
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
fn black_hole_uses_a_fixed_ace_preserves_deal_order_and_wraps_both_ways() -> std::io::Result<()> {
    for seed in [0, 1, 21, 100, u64::MAX] {
        let table = GenericTable::new(BLACK_HOLE, seed)?;
        let target = table.game.spec().first_of(ZoneRole::Foundation).unwrap();
        let card = table.game.zone(target)[0];
        assert_eq!(
            (card.card.suit, card.card.rank, card.instance.0),
            (Suit::Spades, Rank::Ace, 39)
        );
        assert!(card.face_up);
        assert!(!table.has_stock());
    }
    let mut table = GenericTable::new(BLACK_HOLE, 0)?;
    const DEAL: [[usize; 3]; 17] = [
        [35, 16, 30],
        [12, 41, 38],
        [29, 23, 50],
        [18, 11, 7],
        [43, 48, 34],
        [32, 37, 6],
        [3, 13, 10],
        [51, 20, 0],
        [31, 33, 15],
        [49, 17, 9],
        [19, 22, 44],
        [47, 42, 24],
        [45, 5, 14],
        [25, 26, 40],
        [2, 4, 8],
        [21, 28, 36],
        [27, 1, 46],
    ];
    let spec = table.game.spec();
    let fans = spec.zones_of(ZoneRole::Tableau);
    let target = spec.first_of(ZoneRole::Foundation).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), BLACK_HOLE);
    assert_eq!(fans.len(), DEAL.len());
    for (&zone, expected) in fans.iter().zip(DEAL) {
        let deal = table.game.zone(zone);
        assert_eq!(
            deal.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            expected
        );
        assert!(deal.iter().all(|card| card.face_up));
    }
    assert!(table.game.check(Action::Draw).is_err());
    assert!(table.game.check(one(fans[7], target)).is_err()); // Ace on Ace.
    assert!(table.game.check(one(fans[1], fans[0])).is_err());
    assert!(table.game.check(one(target, fans[1])).is_err());
    assert!(table
        .lift(Spot {
            zone: fans[1],
            index: 1
        })
        .is_none());
    for (column, suit, rank) in [
        (1, Suit::Hearts, Rank::King),
        (7, Suit::Clubs, Rank::Ace),
        (12, Suit::Diamonds, Rank::Two),
    ] {
        assert!(table.game.check(one(fans[column], target)).is_ok());
        table.transfer(
            top(&table, &board, fans[column]),
            top(&table, &board, target),
        );
        let top = table.game.zone(target).last().unwrap().card;
        assert_eq!((top.suit, top.rank), (suit, rank));
    }
    Ok(())
}

#[test]
fn black_hole_plays_all_fifty_one_cards_and_resumes_a_winning_line() -> std::io::Result<()> {
    const WIN: [usize; 51] = [
        3, 4, 14, 6, 3, 1, 9, 16, 6, 15, 13, 0, 13, 11, 4, 1, 16, 3, 15, 0, 5, 5, 2, 9, 8, 5, 2,
        15, 0, 12, 1, 4, 7, 13, 12, 14, 11, 12, 10, 7, 11, 10, 8, 14, 16, 8, 2, 9, 7, 10, 6,
    ];
    let mut table = GenericTable::new(BLACK_HOLE, 1)?;
    let spec = table.game.spec();
    let fans = spec.zones_of(ZoneRole::Tableau);
    let target = spec.first_of(ZoneRole::Foundation).unwrap();
    let board = GenericBoard::for_game(&table.game);
    let history = History::new(
        std::env::temp_dir().join(format!("solgame-black-hole-{}", std::process::id())),
    );
    for (step, column) in WIN.into_iter().enumerate() {
        let source = top(&table, &board, fans[column]);
        let destination = top(&table, &board, target);
        if step % 2 == 0 {
            table.transfer(source, destination);
        } else {
            table.activate(source);
            table.activate(destination);
        }
        assert_eq!(table.game.move_count(), step + 1);
        assert_eq!(table.game.zone(target).len(), step + 2);
        if step == 24 {
            let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
            let mut resumed = GenericTable::from_save(saved, &history)?;
            assert_eq!(resumed.game, table.game);
            resumed.undo();
            assert_eq!(resumed.game.zone(target).len(), step + 1);
            resumed.redo();
            assert_eq!(resumed.game, table.game);
            table = resumed;
        }
    }
    assert_eq!(table.game.outcome(), Outcome::Won);
    assert_eq!(table.game.zone(target).len(), 52);
    assert!(fans.iter().all(|&fan| table.game.zone(fan).is_empty()));
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, 51);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    Ok(())
}

#[test]
fn black_hole_has_seventeen_independent_fans_and_an_isolated_playable_target() -> std::io::Result<()>
{
    let table = GenericTable::new(BLACK_HOLE, 0)?;
    let spec = table.game.spec();
    let geometry = GenericBoard::for_game(&table.game);
    assert!(geometry.places_own_zones());
    let fans = spec.zones_of(ZoneRole::Tableau);
    let target = spec.first_of(ZoneRole::Foundation).unwrap();
    for (width, height) in [(720_f32, 980_f32), (1000., 685.), (2560., 1080.)] {
        let scale = (width / 1000.).min(height / 685.);
        let logical_width = width / scale;
        let left = (1000. - logical_width) / 2.;
        board::set_visible_span(left, logical_width);
        board::set_extra_height((height / scale - 685.).max(0.));
        for &zone in fans.iter().chain(&[target]) {
            let rects = geometry.card_rects(&table.game, zone);
            for (index, rect) in rects.iter().enumerate() {
                let point = vec2(rect.center().x, rect.top() + 1.);
                let physical = vec2((point.x - left) * scale, point.y * scale);
                assert!(
                    physical.x > 0. && physical.x < width && physical.y > 0. && physical.y < height
                );
                let hit = geometry.hit(&table.game, point).unwrap();
                assert_eq!((hit.zone, hit.index), (zone, index));
            }
        }
        let target_area = geometry.slot(target).unwrap();
        assert_eq!(target_area.center().x, 500.);
    }
    board::set_visible_span(0., 1000.);
    board::set_extra_height(0.);
    Ok(())
}
