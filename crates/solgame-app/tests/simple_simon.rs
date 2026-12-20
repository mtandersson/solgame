use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    save::SaveGame, simple_simon::SIMPLE_SIMON, Action, Game as _, Outcome, ZoneId, ZoneRole,
};

const OPENING: [&[usize]; 10] = [
    &[45, 15, 39, 48, 29, 25, 23, 16],
    &[34, 21, 6, 35, 32, 17, 43, 8],
    &[40, 24, 5, 38, 30, 10, 20, 19],
    &[28, 37, 42, 12, 36, 47, 33],
    &[9, 50, 11, 44, 14, 18],
    &[7, 31, 46, 13, 2],
    &[27, 51, 22, 1],
    &[3, 26, 49],
    &[0, 4],
    &[41],
];

// Complete seed 1 replay, as (source tableau, destination tableau, run length).
const WIN: &[(u16, u16, u8)] = &[
    (9, 0, 1),
    (6, 5, 1),
    (4, 2, 1),
    (1, 6, 1),
    (4, 0, 1),
    (1, 4, 1),
    (1, 2, 1),
    (1, 3, 1),
    (3, 6, 2),
    (4, 6, 2),
    (7, 4, 1),
    (7, 0, 1),
    (7, 8, 1),
    (5, 8, 2),
    (0, 8, 1),
    (5, 0, 1),
    (5, 3, 1),
    (1, 4, 1),
    (1, 3, 1),
    (6, 3, 2),
    (5, 6, 1),
    (1, 4, 1),
    (6, 1, 3),
    (5, 6, 1),
    (6, 5, 2),
    (4, 6, 1),
    (1, 4, 4),
    (2, 6, 4),
    (4, 2, 5),
    (4, 1, 1),
    (2, 1, 5),
    (2, 4, 1),
    (2, 1, 1),
    (4, 2, 2),
    (6, 2, 6),
    (4, 6, 1),
    (5, 4, 2),
    (1, 5, 6),
    (1, 6, 1),
    (6, 1, 3),
    (8, 6, 1),
    (2, 1, 6),
    (4, 2, 3),
    (8, 4, 4),
    (8, 4, 1),
    (3, 7, 2),
    (3, 2, 1),
    (3, 8, 2),
    (5, 3, 6),
    (2, 8, 1),
    (7, 8, 2),
    (3, 5, 7),
    (2, 3, 5),
    (2, 7, 1),
    (4, 2, 5),
    (8, 4, 2),
    (8, 3, 1),
    (2, 3, 6),
    (3, 4, 1),
    (3, 7, 1),
    (6, 3, 2),
    (5, 7, 7),
    (0, 5, 2),
    (0, 4, 1),
    (0, 1, 1),
    (1, 0, 7),
    (0, 2, 8),
    (0, 6, 1),
    (3, 0, 3),
    (0, 7, 4),
    (0, 1, 1),
    (2, 6, 9),
    (0, 2, 1),
    (5, 0, 2),
    (0, 6, 3),
    (0, 8, 1),
    (2, 4, 2),
    (8, 1, 3),
    (4, 1, 6),
];

fn transfer(from: ZoneId, to: ZoneId, count: u8) -> Action {
    Action::Move { from, to, count }
}

#[test]
fn simple_simon_wins_and_resumes_through_the_shared_board() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-simple-simon-{}", std::process::id()));
    let history = History::new(dir.join("history"));
    let mut table = GenericTable::new(SIMPLE_SIMON, 1)?;
    assert!(!table.has_stock());
    assert!(!table.game.can_apply(Action::Draw));
    assert!(!table.game.can_apply(Action::DealRow));
    assert_eq!(table.game.deal_id().game.as_str(), SIMPLE_SIMON);
    assert_eq!(table.game.deal_id().shuffle_revision, 1);
    assert_eq!(table.game.deal_id().rules_revision, 1);
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let completed = table.game.spec().zones_of(ZoneRole::Foundation);
    assert_eq!(columns.len(), 10);
    assert_eq!(completed.len(), 4);
    let board = GenericBoard::for_game(&table.game);
    assert!(!board.places_own_zones());
    for (&pile, expected) in columns.iter().zip(OPENING) {
        let dealt = table.game.zone(pile);
        assert!(dealt.iter().all(|card| card.face_up));
        assert_eq!(
            dealt.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            expected
        );
    }
    for &pile in &completed {
        assert!(table.game.zone(pile).is_empty());
        assert_eq!(
            board
                .hit(&table.game, board.slot(pile).unwrap().center())
                .unwrap()
                .zone,
            pile
        );
    }
    let mut collection_moves = Vec::new();
    let mut suits = Vec::new();
    let mut cross_suit_pack = false;
    let mut emptied = false;
    let mut mixed_pack_checked = false;
    for (i, &(from, to, count)) in WIN.iter().enumerate() {
        let from = columns[from as usize];
        let to = columns[to as usize];
        let cards = table.game.zone(from);
        let index = cards.len() - usize::from(count);
        let lead = cards[index].card;
        if count > 1 {
            if let Some(target) = table.game.zone(to).last() {
                cross_suit_pack |= lead.suit != target.card.suit;
            } else {
                emptied = true;
            }
        }
        // A mixed-suit, rank-descending pair cannot move together even when its
        // bottom card separately fits the destination or that column is empty.
        for &source in &columns {
            let cards = table.game.zone(source);
            let Some([bottom, top]) = cards.len().checked_sub(2).and_then(|n| cards.get(n..))
            else {
                continue;
            };
            if bottom.card.suit == top.card.suit
                || bottom.card.rank.value() != top.card.rank.value() + 1
            {
                continue;
            }
            if let Some(&target) =
                columns.iter().find(|&&target| {
                    target != source
                        && table.game.zone(target).last().is_none_or(|card| {
                            card.card.rank.value() == bottom.card.rank.value() + 1
                        })
                })
            {
                assert!(!table.game.can_lift(source, 2));
                assert!(!table.game.can_apply(transfer(source, target, 2)));
                mixed_pack_checked = true;
            }
        }
        let source_rect = board.card_rects(&table.game, from)[index];
        let source = board
            .hit(
                &table.game,
                source_rect.point() + macroquad::math::vec2(4., 4.),
            )
            .unwrap();
        assert_eq!((source.zone, source.index), (from, index));
        let target_rect = board
            .card_rects(&table.game, to)
            .last()
            .copied()
            .unwrap_or_else(|| board.slot(to).unwrap());
        let target = board.hit(&table.game, target_rect.center()).unwrap();
        assert_eq!(target.zone, to);
        assert!(
            table.game.can_apply(transfer(from, to, count)),
            "fixture move {}",
            i + 1
        );

        let previous = table.game.clone();
        table.transfer(
            Spot {
                zone: source.zone,
                index: source.index,
            },
            Spot {
                zone: target.zone,
                index: target.index,
            },
        );
        assert_eq!(table.game.move_count(), i + 1);
        for &pile in &completed {
            let cards = table.game.zone(pile);
            if previous.zone(pile).is_empty() && !cards.is_empty() {
                collection_moves.push(i + 1);
                assert_eq!(cards.len(), 13);
                let suit = cards[0].card.suit;
                assert!(!suits.contains(&suit));
                suits.push(suit);
                for (offset, card) in cards.iter().enumerate() {
                    assert!(card.face_up);
                    assert_eq!(card.card.suit, suit);
                    assert_eq!(card.card.rank.value(), 13 - offset as u8);
                }
                assert!(!table.game.can_apply(transfer(pile, from, 1)));
            }
        }
        if i + 1 == 58 {
            let saved = table.save()?;
            let round_trip = SaveGame::decode(&saved.encode().unwrap()).unwrap();
            let resumed = GenericTable::from_save(round_trip, &history)?;
            assert_eq!(resumed.game, table.game);
            assert_eq!(resumed.save()?.attempt, saved.attempt);
            table = resumed;
            let with_collection = table.game.clone();
            table.undo();
            assert_eq!(table.game, previous);
            assert!(completed
                .iter()
                .all(|&pile| table.game.zone(pile).is_empty()));
            table.redo();
            assert_eq!(table.game, with_collection);
        }
    }
    assert!(cross_suit_pack && emptied && mixed_pack_checked);
    assert_eq!(collection_moves, [58, 70, 75, 79]);
    assert_eq!(suits.len(), 4);
    assert_eq!(table.game.outcome(), Outcome::Won);
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, WIN.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    assert_eq!(win.deal.seed, 1);
    assert!(table.observe_win().is_none());
    Ok(())
}
#[test]
fn shared_auto_waits_for_a_complete_simon_finish_and_respects_cadence() -> std::io::Result<()> {
    use solgame_core::engine::{assist::collection_finish_plan, Event};

    let mut table = GenericTable::new(SIMPLE_SIMON, 1)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    table.toggle_autoplay();
    let mut refused_legal_collection_prefix = false;
    for (step, &(from, to, count)) in WIN.iter().enumerate() {
        let now = 1. + step as f64 * 2.;
        let before = table.game.clone();
        let manual = transfer(columns[from as usize], columns[to as usize], count);
        if let Some(plan) = collection_finish_plan(&before) {
            assert!(refused_legal_collection_prefix);
            let mut expected = before;
            for (i, action) in plan.into_iter().enumerate() {
                let t = now + (i * 3) as f64;
                let events = expected.apply(action).unwrap();
                assert!(events
                    .iter()
                    .any(|e| matches!(e, Event::RunCompleted { .. })));
                table.advance_autoplay(t, false);
                assert_eq!(table.game, expected);
                table.advance_autoplay(t, false);
                assert_eq!(table.game, expected, "no same-frame second collection");
            }
            assert!(table.game.is_won());
            assert_eq!(table.observe_win().unwrap().deal.seed, 1);
            assert!(table.observe_win().is_none());
            return Ok(());
        }
        table.advance_autoplay(now, false);
        assert_eq!(table.game, before, "Auto moved on a non-winning prefix");
        let mut probe = before;
        refused_legal_collection_prefix |= probe
            .apply(manual)
            .unwrap()
            .iter()
            .any(|e| matches!(e, Event::RunCompleted { .. }));
        table.execute(manual).unwrap();
    }
    panic!("expected Auto to finish this seeded deal");
}
