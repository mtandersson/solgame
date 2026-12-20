use solgame_app::{
    generic_board::{GenericBoard, Hit},
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    save::SaveGame, streets_and_alleys::STREETS_AND_ALLEYS, Action, Game as _, Outcome, ZoneId,
};

const OPENING: [&[usize]; 8] = [
    &[35, 31, 21, 13, 4, 6, 40],
    &[12, 49, 27, 20, 28, 10, 8],
    &[29, 19, 16, 33, 1, 0, 36],
    &[18, 47, 41, 17, 30, 15, 46],
    &[43, 45, 23, 22, 38, 9],
    &[32, 39, 11, 42, 50, 44],
    &[3, 25, 48, 5, 7, 24],
    &[51, 2, 37, 26, 34, 14],
];

// A complete deal, replayed through the real shared desktop board and controller.
// Piles 0–7 are tableau; 8–11 are the four initially empty foundations.
const WIN: &[(u16, u16)] = &[
    (3, 1),
    (0, 3),
    (0, 1),
    (0, 5),
    (0, 9),
    (2, 6),
    (2, 8),
    (0, 4),
    (0, 1),
    (0, 6),
    (7, 9),
    (7, 6),
    (2, 8),
    (3, 0),
    (3, 9),
    (2, 4),
    (2, 9),
    (5, 1),
    (3, 5),
    (2, 4),
    (2, 5),
    (3, 9),
    (3, 5),
    (0, 5),
    (3, 0),
    (3, 9),
    (7, 5),
    (7, 2),
    (7, 8),
    (2, 7),
    (6, 2),
    (0, 6),
    (4, 0),
    (4, 2),
    (0, 2),
    (6, 0),
    (4, 6),
    (0, 4),
    (2, 9),
    (2, 6),
    (4, 0),
    (2, 4),
    (6, 0),
    (5, 10),
    (1, 2),
    (1, 3),
    (1, 0),
    (3, 0),
    (2, 0),
    (1, 4),
    (1, 2),
    (1, 7),
    (1, 3),
    (1, 9),
    (1, 10),
    (3, 10),
    (6, 9),
    (4, 2),
    (6, 1),
    (4, 1),
    (4, 7),
    (4, 3),
    (4, 9),
    (2, 1),
    (2, 7),
    (4, 9),
    (6, 2),
    (6, 9),
    (6, 7),
    (6, 4),
    (6, 2),
    (6, 9),
    (6, 8),
    (0, 8),
    (4, 8),
    (0, 4),
    (0, 8),
    (7, 8),
    (7, 8),
    (7, 8),
    (7, 8),
    (2, 6),
    (2, 7),
    (6, 7),
    (5, 2),
    (5, 6),
    (5, 10),
    (5, 10),
    (4, 10),
    (4, 1),
    (5, 1),
    (5, 3),
    (5, 4),
    (5, 8),
    (5, 11),
    (2, 11),
    (5, 10),
    (6, 11),
    (4, 11),
    (4, 11),
    (1, 11),
    (1, 11),
    (1, 11),
    (0, 10),
    (0, 11),
    (1, 10),
    (1, 10),
    (7, 11),
    (1, 11),
    (7, 10),
    (3, 11),
    (7, 10),
    (1, 8),
    (3, 10),
    (7, 11),
];

fn spot(hit: Hit) -> Spot {
    Spot {
        zone: hit.zone,
        index: hit.index,
    }
}

fn transfer(from: u16, to: u16, count: u8) -> Action {
    Action::Move {
        from: ZoneId(from),
        to: ZoneId(to),
        count,
    }
}

#[test]
fn streets_and_alleys_wins_through_the_shared_board_and_resumes_mid_deal() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-streets-372-{}", std::process::id()));
    let history = History::new(dir.join("history"));
    let mut table = GenericTable::new(STREETS_AND_ALLEYS, 0)?;
    assert!(!table.has_stock());
    assert!(!table.game.can_apply(Action::Draw));
    assert!(!table.game.can_apply(Action::DealRow));
    assert_eq!(table.game.deal_id().game.as_str(), STREETS_AND_ALLEYS);
    assert_eq!(table.game.deal_id().shuffle_revision, 1);
    assert_eq!(table.game.deal_id().rules_revision, 1);
    let board = GenericBoard::for_game(&table.game);
    assert!(!board.places_own_zones());
    for (pile, expected) in OPENING.iter().enumerate() {
        let pile = ZoneId(pile as u16);
        let dealt = table.game.zone(pile);
        assert!(dealt.iter().all(|card| card.face_up));
        assert_eq!(
            dealt.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            *expected
        );
        let rects = board.card_rects(&table.game, pile);
        let buried = board
            .hit(
                &table.game,
                rects[0].point() + macroquad::math::vec2(4., 4.),
            )
            .unwrap();
        assert_eq!(buried.index, 0);
        assert!(table.lift(spot(buried)).is_none());
    }
    for n in 8..12 {
        let pile = ZoneId(n);
        assert!(table.game.zone(pile).is_empty());
        assert_eq!(
            board
                .hit(&table.game, board.slot(pile).unwrap().center())
                .unwrap()
                .zone,
            pile
        );
    }
    let mut saw_same_colour_cross_suit = false;
    let mut saw_empty_fill = false;
    let mut saw_wrong_suit_ascending = false;
    for (i, &(from, to)) in WIN.iter().enumerate() {
        let from_zone = ZoneId(from);
        let to_zone = ZoneId(to);
        let card = table.game.zone(from_zone).last().unwrap().card;
        if let Some(target) = table.game.zone(to_zone).last() {
            if to < 8 {
                saw_same_colour_cross_suit |= card.suit != target.card.suit
                    && card.suit.is_red() == target.card.suit.is_red();
            }
        } else if to < 8 {
            saw_empty_fill = true;
            // All exposed cards fit; a vacancy still cannot accept a sequence.
            for other in (0..8).filter(|&p| p != to && !table.game.zone(ZoneId(p)).is_empty()) {
                assert!(table.game.can_apply(transfer(other, to, 1)));
                assert!(!table.game.can_apply(transfer(other, to, 2)));
            }
        }
        for f in 8..12 {
            if let Some(top) = table.game.zone(ZoneId(f)).last() {
                assert!(!table.game.can_apply(transfer(f, from, 1)));
                if top.card.rank.value() + 1 == card.rank.value() && top.card.suit != card.suit {
                    saw_wrong_suit_ascending = true;
                    assert!(!table.game.can_apply(transfer(from, f, 1)));
                }
            }
        }
        assert!(
            table.game.can_apply(transfer(from, to, 1)),
            "fixture move {i}"
        );
        let at = |zone| {
            let rects = board.card_rects(&table.game, zone);
            let area = rects
                .last()
                .copied()
                .unwrap_or_else(|| board.slot(zone).unwrap());
            board.hit(&table.game, area.center()).unwrap()
        };
        table.transfer(spot(at(from_zone)), spot(at(to_zone)));
        assert_eq!(table.game.move_count(), i + 1);

        if i == 29 {
            let saved = table.save()?;
            let round_trip = SaveGame::decode(&saved.encode().unwrap()).unwrap();
            let resumed = GenericTable::from_save(round_trip, &history)?;
            assert_eq!(resumed.game, table.game);
            assert_eq!(resumed.save()?.attempt, saved.attempt);
            table = resumed;
            table.undo();
            assert_eq!(table.game.move_count(), i);
            table.redo();
            assert_eq!(table.game.move_count(), i + 1);
        }
    }
    assert!(saw_same_colour_cross_suit && saw_empty_fill && saw_wrong_suit_ascending);
    assert_eq!(table.game.outcome(), Outcome::Won);
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, WIN.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    assert_eq!(win.deal.seed, 0);
    assert!(table.observe_win().is_none());
    Ok(())
}
