use solgame_app::{
    board::BoardLayout,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::engine::{
    klondike::{self, ALASKA},
    save::SaveGame,
    Action, Game as _, IllegalMove, Outcome, RuleGame, ZoneId, ZoneRole,
};

const OPENING: [&[usize]; 7] = [
    &[35],
    &[12, 51, 39, 41, 20, 26],
    &[29, 31, 25, 23, 33, 4, 50],
    &[18, 49, 2, 11, 17, 28, 7, 0],
    &[43, 19, 21, 48, 22, 1, 34, 15, 24],
    &[32, 47, 27, 37, 42, 30, 6, 9, 14, 8],
    &[3, 45, 16, 13, 5, 38, 10, 44, 40, 36, 46],
];

// Complete seed 0 replay. Source/destination 0–6 denote tableau columns;
// destination 7–10 denotes one of the four suit foundations.
const WIN: &[(usize, usize, u8)] = &[
    (1, 2, 5),
    (2, 4, 10),
    (3, 1, 5),
    (5, 2, 5),
    (4, 0, 13),
    (1, 7, 1),
    (4, 7, 1),
    (3, 7, 1),
    (2, 1, 1),
    (0, 2, 12),
    (2, 0, 8),
    (4, 2, 1),
    (4, 3, 1),
    (4, 2, 1),
    (0, 9, 1),
    (4, 0, 1),
    (5, 4, 1),
    (0, 4, 3),
    (0, 10, 1),
    (6, 5, 2),
    (6, 10, 1),
    (4, 6, 5),
    (0, 4, 1),
    (3, 0, 2),
    (1, 3, 4),
    (6, 1, 7),
    (5, 6, 3),
    (5, 9, 1),
    (5, 0, 1),
    (3, 1, 5),
    (6, 3, 4),
    (2, 5, 11),
    (0, 4, 4),
    (6, 0, 1),
    (6, 8, 1),
    (5, 1, 8),
    (1, 5, 10),
    (1, 9, 1),
    (6, 1, 1),
    (1, 5, 5),
    (1, 10, 1),
    (1, 10, 1),
    (1, 10, 1),
    (1, 10, 1),
    (6, 10, 1),
    (2, 9, 1),
    (5, 0, 16),
    (3, 10, 1),
    (5, 9, 1),
    (5, 9, 1),
    (5, 9, 1),
    (0, 6, 18),
    (0, 9, 1),
    (0, 9, 1),
    (0, 9, 1),
    (3, 9, 1),
    (3, 9, 1),
    (6, 0, 9),
    (0, 6, 8),
    (6, 0, 9),
    (6, 0, 1),
    (6, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (0, 8, 1),
    (4, 10, 1),
    (4, 10, 1),
    (6, 1, 1),
    (6, 1, 1),
    (6, 1, 1),
    (6, 1, 1),
    (6, 1, 1),
    (6, 1, 1),
    (6, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (1, 7, 1),
    (4, 10, 1),
    (4, 10, 1),
    (0, 8, 1),
    (1, 7, 1),
    (3, 9, 1),
    (4, 10, 1),
];

fn transfer(from: ZoneId, to: ZoneId, count: u8) -> Action {
    Action::Move { from, to, count }
}

#[test]
fn alaska_ascending_packet_flips_a_card_and_wins_through_the_shared_board() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("solgame-alaska-{}", std::process::id()));
    let history = History::new(dir.join("history"));
    let mut table = GenericTable::new(ALASKA, 0)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let foundations = table.game.spec().zones_of(ZoneRole::Foundation);
    let board = GenericBoard::for_game(&table.game);
    assert!(!board.places_own_zones());
    assert_eq!(board.layout().card_width, BoardLayout::KLONDIKE.card_width);
    assert_eq!(table.game.deal_id().game.as_str(), ALASKA);
    assert_eq!(
        (
            table.game.deal_id().rules_revision,
            table.game.deal_id().shuffle_revision
        ),
        (1, 1)
    );
    assert_eq!((columns.len(), foundations.len()), (7, 4));
    assert!(!table.has_stock());
    assert_eq!(table.game.check(Action::Draw), Err(IllegalMove::NoStock));
    for (i, (&pile, expected)) in columns.iter().zip(OPENING).enumerate() {
        let dealt = table.game.zone(pile);
        assert_eq!(
            dealt.iter().map(|card| card.instance.0).collect::<Vec<_>>(),
            expected
        );
        assert!(dealt
            .iter()
            .enumerate()
            .all(|(j, card)| card.face_up == (j >= i)));
    }
    for &pile in &foundations {
        assert!(table.game.zone(pile).is_empty());
        assert_eq!(
            board
                .hit(&table.game, board.slot(pile).unwrap().center())
                .unwrap()
                .zone,
            pile
        );
    }
    let initial = table.game.clone();
    let russian = RuleGame::new(klondike::russian(), 0).unwrap();
    let first = transfer(columns[1], columns[2], 5);
    assert!(table.game.can_apply(first));
    assert_eq!(russian.check(first), Err(IllegalMove::DoesNotFit));
    let packet = table.game.zone(columns[1])[1..].to_vec();
    let destination = table.game.zone(columns[2]).last().unwrap().card;
    assert_eq!(packet[0].card.rank.value(), destination.rank.value() + 1);
    assert_eq!(packet[0].card.suit, destination.suit);
    assert!(packet
        .iter()
        .any(|card| card.card.suit != packet[0].card.suit));
    assert_eq!(
        table.game.check(transfer(columns[1], columns[2], 6)),
        Err(IllegalMove::FaceDown)
    );

    let mut seen_wrong_suit = false;
    let mut seen_wrap = [false; 2];
    let mut seen_king_gap = false;
    let mut seen_downward = false;
    for (i, &(from, to, count)) in WIN.iter().enumerate() {
        let from = columns[from];
        let to_zone = if to < 7 {
            columns[to]
        } else {
            foundations[to - 7]
        };
        let index = table.game.zone(from).len() - usize::from(count);
        let lead = table.game.zone(from)[index].card;
        for &source in &columns {
            for (j, card) in table
                .game
                .zone(source)
                .iter()
                .enumerate()
                .filter(|(_, c)| c.face_up)
            {
                let from_count = (table.game.zone(source).len() - j) as u8;
                let r = card.card.rank.value();
                for &target in columns.iter().filter(|&&target| target != source) {
                    if let Some(top) = table.game.zone(target).last() {
                        let same_suit = card.card.suit == top.card.suit;
                        let t = top.card.rank.value();
                        if !same_suit && r.abs_diff(t) == 1 {
                            assert_eq!(
                                table.game.check(transfer(source, target, from_count)),
                                Err(IllegalMove::DoesNotFit)
                            );
                            seen_wrong_suit = true;
                        } else if same_suit && r.abs_diff(t) == 12 {
                            assert_eq!(
                                table.game.check(transfer(source, target, from_count)),
                                Err(IllegalMove::DoesNotFit)
                            );
                            seen_wrap[usize::from(r == 13)] = true;
                        }
                    } else if r != 13 {
                        assert_eq!(
                            table.game.check(transfer(source, target, from_count)),
                            Err(IllegalMove::DoesNotFit)
                        );
                    }
                }
            }
        }
        if to < 7 {
            if let Some(target) = table.game.zone(to_zone).last() {
                seen_downward |= lead.rank.value() + 1 == target.card.rank.value();
            } else {
                seen_king_gap |= count > 1 && lead.rank.value() == 13;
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
            .card_rects(&table.game, to_zone)
            .last()
            .copied()
            .unwrap_or_else(|| board.slot(to_zone).unwrap());
        let target = board.hit(&table.game, target_rect.center()).unwrap();
        assert_eq!(target.zone, to_zone);
        assert!(
            table.game.can_apply(transfer(from, to_zone, count)),
            "fixture move {}",
            i + 1
        );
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
        if i == 0 {
            assert_eq!(&table.game.zone(columns[2])[OPENING[2].len()..], &packet);
            assert!(table.game.zone(columns[1])[0].face_up);
            let saved = table.save()?;
            let round_trip = SaveGame::decode(&saved.encode().unwrap()).unwrap();
            let resumed = GenericTable::from_save(round_trip, &history)?;
            assert_eq!(resumed.game, table.game);
            assert_eq!(resumed.save()?.attempt, saved.attempt);
            let after_flip = table.game.clone();
            table = resumed;
            table.undo();
            assert_eq!(table.game, initial);
            assert!(!table.game.zone(columns[1])[0].face_up);
            table.redo();
            assert_eq!(table.game, after_flip);
        } else if i == 5 {
            assert_eq!(
                table.game.check(transfer(foundations[0], columns[1], 1)),
                Err(IllegalMove::NoRule)
            );
        }
    }
    assert!(seen_wrong_suit && seen_wrap == [true, true] && seen_king_gap && seen_downward);
    assert_eq!(table.game.outcome(), Outcome::Won);
    let win = table.observe_win().unwrap();
    assert_eq!(win.moves, WIN.len() as u64);
    assert!(history.record(win)?);
    assert_eq!(history.get(win.attempt)?, Some(win));
    assert_eq!(win.deal.seed, 0);
    assert!(table.observe_win().is_none());
    Ok(())
}

#[test]
fn alaska_sends_an_ace_home_at_once_and_a_selection_pauses_the_finish() -> std::io::Result<()> {
    use solgame_core::engine::assist;
    let mut table = GenericTable::new(ALASKA, 0)?;
    let columns = table.game.spec().zones_of(ZoneRole::Tableau);
    let mut destinations = columns.clone();
    destinations.extend(table.game.spec().zones_of(ZoneRole::Foundation));
    assert!(assist::foundation_action(&table.game, columns[3]).is_some());
    let mut opening = GenericTable::new(ALASKA, 0)?;
    opening.toggle_autoplay();
    opening.advance_autoplay(0., false);
    assert_eq!(opening.game.move_count(), 1);
    let homes = opening.game.spec().zones_of(ZoneRole::Foundation);
    assert!(homes.iter().any(|&home| opening.game.zone(home).len() == 1));
    assert!(opening.autoplay_enabled() && opening.autoplay);

    for &(from, to, count) in &WIN[..WIN.len() - 1] {
        table
            .execute(transfer(columns[from], destinations[to], count))
            .unwrap();
    }
    let count = table.game.move_count();
    assert_eq!(assist::finish_plan(&table.game).unwrap().len(), 1);
    table.inherit_autoplay(true, true);
    // The source is selected, so Auto must pause without committing it.
    let (from, _, _) = WIN[WIN.len() - 1];
    let column = columns[from];
    table.selected = Some(Spot {
        zone: column,
        index: table.game.zone(column).len() - 1,
    });
    table.advance_autoplay(1., false);
    assert_eq!(table.game.move_count(), count);
    table.selected = None;
    table.advance_autoplay(1.23, false);
    assert!(table.game.is_won());
    assert!(table.autoplay_enabled() && !table.autoplay);
    Ok(())
}
