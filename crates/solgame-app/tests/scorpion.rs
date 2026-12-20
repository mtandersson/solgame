use solgame_app::{
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{save::SaveGame, scorpion::SCORPION, Action, Game as _, ZoneId, ZoneRole},
    Rank, Suit,
};

fn top(table: &GenericTable, board: &GenericBoard, zone: ZoneId) -> Spot {
    let target = board
        .card_rects(&table.game, zone)
        .last()
        .copied()
        .unwrap_or_else(|| board.slot(zone).unwrap());
    let hit = board.hit(&table.game, target.center()).unwrap();
    assert_eq!(hit.zone, zone);
    Spot {
        zone,
        index: hit.index,
    }
}

#[test]
fn scorpion_moves_an_unordered_tail_and_releases_the_single_three_card_stock_row(
) -> std::io::Result<()> {
    let mut table = GenericTable::new(SCORPION, 0)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let completed = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let board = GenericBoard::for_game(&table.game);
    assert_eq!(table.game.deal_id().game.as_str(), SCORPION);
    assert!(!board.places_own_zones());
    assert_eq!(
        (columns.len(), completed.len(), table.game.zone(stock).len()),
        (7, 4, 3)
    );
    assert!(table.game.zone(stock).iter().all(|card| !card.face_up));
    for (column, &zone) in columns.iter().enumerate() {
        let pile = table.game.zone(zone);
        assert_eq!(pile.len(), 7);
        assert!(pile
            .iter()
            .enumerate()
            .all(|(i, card)| card.face_up == (column >= 4 || i >= 3)));
        assert_eq!(top(&table, &board, zone).index, 6);
    }
    for &zone in &completed {
        assert_eq!(top(&table, &board, zone).index, 0);
    }
    let from = columns[1];
    let to = columns[6];
    let tail = table.game.zone(from)[3..].to_vec();
    let faces: Vec<_> = tail
        .iter()
        .map(|card| (card.card.suit, card.card.rank))
        .collect();
    assert_eq!(
        faces,
        [
            (Suit::Spades, Rank::Ace),
            (Suit::Diamonds, Rank::Jack),
            (Suit::Diamonds, Rank::Five),
            (Suit::Clubs, Rank::Two)
        ]
    );
    assert!(table
        .lift(Spot {
            zone: from,
            index: 2
        })
        .is_none());
    let rect = board.card_rects(&table.game, from)[3];
    let hit = board
        .hit(
            &table.game,
            macroquad::math::vec2(rect.center().x, rect.top() + 1.),
        )
        .unwrap();
    assert_eq!((hit.zone, hit.index), (from, 3));
    assert!(table
        .game
        .check(Action::Move {
            from,
            to: columns[5],
            count: 4
        })
        .is_err());
    table.transfer(
        Spot {
            zone: hit.zone,
            index: hit.index,
        },
        top(&table, &board, to),
    );
    assert_eq!(table.game.move_count(), 1);
    assert_eq!(&table.game.zone(to)[7..], tail);
    let reveal = table.game.zone(from).last().unwrap();
    assert!(reveal.face_up);
    assert_eq!(
        (reveal.card.suit, reveal.card.rank),
        (Suit::Spades, Rank::Jack)
    );

    let pre_stock = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert!(table.game.zone(stock).is_empty());
    for (i, &zone) in columns.iter().enumerate() {
        let pile = table.game.zone(zone);
        if i < 3 {
            let card = pile.last().unwrap();
            assert!(card.face_up);
            assert_eq!(pile.len(), pre_stock.zone(zone).len() + 1);
            assert_eq!(
                (card.card.suit, card.card.rank),
                [
                    (Suit::Clubs, Rank::Nine),
                    (Suit::Hearts, Rank::Jack),
                    (Suit::Spades, Rank::Eight)
                ][i]
            );
        } else {
            assert_eq!(pile, pre_stock.zone(zone));
        }
    }
    assert!(table.game.check(Action::DealRow).is_err());
    let post_stock = table.game.clone();
    table.activate(top(&table, &board, stock));
    assert_eq!(table.game, post_stock);
    table.undo();
    assert_eq!(table.game, pre_stock);
    table.redo();
    assert_eq!(table.game, post_stock);
    Ok(())
}

#[test]
fn scorpion_collects_a_suit_automatically_and_resumes_with_atomic_undo() -> std::io::Result<()> {
    // First collection in seed 7. A tuple is (from, to, first moved index);
    // the lone negative source plays the complete three-card stock row.
    const MOVES: &[(i8, usize, usize)] = &[
        (3, 2, 3),
        (5, 2, 0),
        (6, 3, 0),
        (3, 6, 6),
        (2, 3, 3),
        (3, 4, 2),
        (4, 6, 10),
        (2, 4, 2),
        (6, 1, 11),
        (-1, 0, 0),
        (2, 6, 1),
        (0, 2, 6),
        (1, 0, 3),
        (4, 2, 6),
        (0, 6, 7),
        (6, 4, 3),
        (1, 6, 2),
        (4, 1, 11),
        (1, 6, 15),
        (4, 1, 2),
        (1, 4, 1),
        (2, 4, 2),
        (4, 2, 29),
        (6, 4, 1),
        (1, 6, 0),
        (4, 6, 5),
        (6, 0, 31),
        (0, 6, 5),
        (6, 0, 9),
        (0, 6, 11),
        (4, 0, 1),
        (6, 4, 15),
        (0, 6, 3),
        (4, 6, 15),
        (6, 4, 16),
        (6, 4, 7),
        (0, 6, 2),
        (4, 2, 30),
        (4, 2, 14),
        (3, 5, 1),
        (3, 4, 0),
        (6, 4, 4),
        (4, 6, 10),
    ];
    let mut table = GenericTable::new(SCORPION, 7)?;
    let spec = table.game.spec();
    let columns = spec.zones_of(ZoneRole::Tableau);
    let completed = spec.zones_of(ZoneRole::Foundation);
    let stock = spec.first_of(ZoneRole::Stock).unwrap();
    let board = GenericBoard::for_game(&table.game);
    let mut before_collect = None;
    for (step, &(from, to, index)) in MOVES.iter().enumerate() {
        if step + 1 == MOVES.len() {
            before_collect = Some(table.game.clone());
        }
        if from < 0 {
            table.activate(top(&table, &board, stock));
        } else {
            table.transfer(
                Spot {
                    zone: columns[from as usize],
                    index,
                },
                top(&table, &board, columns[to]),
            );
        }
        assert_eq!(table.game.move_count(), step + 1);
        if step == 1 {
            let gap = columns[5];
            assert!(table.game.zone(gap).is_empty());
            let from = columns
                .iter()
                .copied()
                .find(|&z| {
                    table
                        .game
                        .zone(z)
                        .last()
                        .is_some_and(|card| card.card.rank != Rank::King)
                })
                .unwrap();
            assert!(table
                .game
                .check(Action::Move {
                    from,
                    to: gap,
                    count: 1
                })
                .is_err());
        }
    }
    let run = table.game.zone(completed[0]);
    assert_eq!(run.len(), 13);
    assert!(run
        .iter()
        .all(|card| card.face_up && card.card.suit == Suit::Diamonds));
    assert_eq!(run.first().unwrap().card.rank, Rank::King);
    assert_eq!(run.last().unwrap().card.rank, Rank::Ace);
    assert!(completed[1..]
        .iter()
        .all(|&zone| table.game.zone(zone).is_empty()));

    let history = History::new(std::env::temp_dir().join("solgame-scorpion-history"));
    let saved = SaveGame::decode(&table.save()?.encode().unwrap()).unwrap();
    let mut resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game, table.game);
    assert_eq!(resumed.variant(), table.variant());
    resumed.undo();
    assert_eq!(resumed.game, before_collect.unwrap());
    assert!(resumed.game.zone(completed[0]).is_empty());
    resumed.redo();
    assert_eq!(resumed.game, table.game);
    Ok(())
}
#[test]
fn shared_auto_finishes_scorpion_without_stock_or_unseen_cards() -> std::io::Result<()> {
    // A legal seed-17 replay. The controller may take over only when its
    // own collection proof confirms every remaining move all the way to win.
    const LINE: &[(i8, usize, u8)] = &[
        (1, 0, 3),
        (1, 0, 1),
        (6, 2, 6),
        (2, 6, 10),
        (5, 4, 7),
        (2, 5, 1),
        (4, 2, 3),
        (1, 4, 1),
        (-1, 0, 0),
        (2, 4, 5),
        (4, 2, 16),
        (2, 4, 7),
        (2, 4, 4),
        (0, 2, 9),
        (3, 4, 2),
        (2, 3, 12),
        (0, 2, 1),
        (4, 6, 4),
        (0, 4, 1),
        (6, 2, 11),
        (3, 6, 14),
        (6, 5, 11),
        (4, 6, 11),
        (2, 3, 15),
        (5, 2, 1),
        (1, 5, 1),
        (3, 1, 16),
        (6, 3, 15),
        (1, 6, 17),
        (6, 3, 3),
        (5, 6, 4),
        (3, 5, 19),
        (3, 6, 1),
        (5, 0, 1),
        (5, 1, 8),
        (6, 1, 4),
        (6, 1, 7),
        (5, 1, 13),
        (1, 5, 18),
        (5, 1, 19),
        (1, 6, 16),
        (1, 6, 4),
        (1, 5, 11),
        (6, 1, 29),
        (6, 1, 2),
        (1, 5, 19),
        (5, 1, 13),
        (1, 5, 5),
        (1, 2, 10),
        (0, 2, 2),
    ];
    use solgame_core::engine::assist::collection_finish_plan;

    let mut table = GenericTable::new(SCORPION, 17)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let stock = table.game.spec().first_of(ZoneRole::Stock).unwrap();
    let mut outcome = None;
    table.toggle_autoplay();
    for (step, &(from, to, count)) in LINE.iter().enumerate() {
        let now = step as f64 + 1.;
        let before = table.game.clone();
        let hidden = before.view().zones.iter().any(|z| {
            (z.role == ZoneRole::Stock && !z.cards.is_empty())
                || z.cards.iter().any(|card| !card.face_up)
        });
        if step == 9 {
            assert!(before.zone(stock).is_empty() && hidden);
        }
        let plan = collection_finish_plan(&before);
        if hidden {
            assert!(plan.is_none(), "proof at hidden step {step}");
        }
        table.advance_autoplay(now, true);
        assert_eq!(table.game, before);
        table.advance_autoplay(now + 0.3, false);
        if let Some(plan) = plan {
            assert!(!hidden);
            assert!(before.zone(stock).is_empty());
            let mut expected = before;
            for (i, action) in plan.into_iter().enumerate() {
                expected.apply(action).unwrap();
                if i > 0 {
                    table.advance_autoplay(now + 0.3 + i as f64, false);
                }
                assert_eq!(table.game, expected, "automatic action {i}");
            }
            outcome = Some(expected);
            break;
        }
        assert_eq!(table.game, before, "Auto guessed at replay step {step}");
        let action = if from < 0 {
            Action::DealRow
        } else {
            Action::Move {
                from: columns[from as usize],
                to: columns[to],
                count,
            }
        };
        table
            .execute(action)
            .unwrap_or_else(|e| panic!("seed 17 move {step}: {e:?}"));
    }
    let final_board = outcome.expect("Auto finished a real replay");
    assert!(final_board.is_won());
    assert_eq!(table.message, "Safe suited run collected.");
    table.undo();
    assert!(!table.game.is_won());
    assert!(table.autoplay_enabled() && !table.autoplay);
    table.advance_autoplay(500., false);
    assert!(!table.game.is_won());
    table.redo();
    assert_eq!(table.game, final_board);
    Ok(())
}
