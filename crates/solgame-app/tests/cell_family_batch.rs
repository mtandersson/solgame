use macroquad::math::vec2;
use solgame_app::{
    board,
    generic_board::GenericBoard,
    generic_table::{GenericTable, Spot},
    history::History,
};
use solgame_core::{
    engine::{
        cell_games::{CLINK, FOOTLING, FOUR_COLOURS, HEADQUARTERS, KING_ONLY_BAKERS},
        save::SaveGame,
        Action, Game as _, Outcome, ZoneId, ZoneRole,
    },
    Card, Rank, Suit,
};

fn role(t: &GenericTable, role: ZoneRole) -> Vec<ZoneId> {
    t.game.spec().zones_of(role)
}

fn hit(t: &GenericTable, zone: ZoneId, index: usize) -> Spot {
    let board = GenericBoard::for_game(&t.game);
    let rects = board.card_rects(&t.game, zone);
    let rect = rects
        .get(index)
        .copied()
        .unwrap_or_else(|| board.slot(zone).expect("desktop slot"));
    let point = if index + 1 < rects.len() {
        vec2(rect.center().x, rect.y + 2.)
    } else {
        rect.center()
    };
    let hit = board.hit(&t.game, point).expect("hittable slot");
    assert_eq!((hit.zone, hit.index), (zone, index));
    Spot { zone, index }
}

fn top(t: &GenericTable, zone: ZoneId) -> Spot {
    hit(t, zone, t.game.zone(zone).len().saturating_sub(1))
}

fn action(from: ZoneId, count: u8, to: ZoneId) -> Action {
    Action::Move { from, count, to }
}

fn transfer(t: &mut GenericTable, from: ZoneId, count: u8, to: ZoneId) {
    let pick = hit(t, from, t.game.zone(from).len() - usize::from(count));
    let target = top(t, to);
    let n = t.game.move_count();
    t.transfer(pick, target);
    assert_eq!(t.game.move_count(), n + 1);
}

fn checkpoint(t: &GenericTable) -> std::io::Result<()> {
    let history = History::new(std::env::temp_dir().join("solgame-cell-patiences-test"));
    let saved = SaveGame::decode(&t.save()?.encode().unwrap()).unwrap();
    let resumed = GenericTable::from_save(saved, &history)?;
    assert_eq!(resumed.game.deal_id(), t.game.deal_id());
    assert_eq!(resumed.game.move_count(), t.game.move_count());
    assert_eq!(resumed.game.view(), t.game.view());
    Ok(())
}

#[test]
fn the_five_cell_profiles_have_playable_desktop_piles_in_two_spans() -> std::io::Result<()> {
    for (id, heights, cells, occupied, homes, home_cards) in [
        (
            KING_ONLY_BAKERS,
            [7, 7, 7, 7, 6, 6, 6, 6].as_slice(),
            4,
            0,
            4,
            0,
        ),
        (
            FOUR_COLOURS,
            [13, 13, 13, 13, 0, 0, 0].as_slice(),
            4,
            0,
            4,
            0,
        ),
        (HEADQUARTERS, [13; 8].as_slice(), 6, 0, 8, 0),
        (CLINK, [6; 8].as_slice(), 2, 2, 2, 2),
        (FOOTLING, [7, 7, 7, 7, 6, 6, 6, 6].as_slice(), 4, 0, 1, 0),
    ] {
        let t = GenericTable::new(id, 0)?;
        let game = &t.game;
        assert_eq!(game.deal_id().game.as_str(), id);
        let fans = role(&t, ZoneRole::Tableau);
        assert_eq!(
            fans.iter().map(|&z| game.zone(z).len()).collect::<Vec<_>>(),
            heights
        );
        let top_cells = role(&t, ZoneRole::Cell);
        assert_eq!(top_cells.len(), cells);
        assert_eq!(
            top_cells.iter().map(|&z| game.zone(z).len()).sum::<usize>(),
            occupied
        );
        let foundations = role(&t, ZoneRole::Foundation);
        assert_eq!(foundations.len(), homes);
        assert_eq!(
            foundations
                .iter()
                .map(|&z| game.zone(z).len())
                .sum::<usize>(),
            home_cards
        );
        assert!(role(&t, ZoneRole::Stock).is_empty());
        assert!(game
            .view()
            .zones
            .iter()
            .all(|z| z.cards.iter().all(|c| c.face_up)));
        for (left, width) in [(0., 1000.), (-280., 1560.)] {
            board::set_visible_span(left, width);
            for z in game.view().zones {
                top(&t, z.id);
            }
        }
        board::set_visible_span(0., 1000.);
    }
    Ok(())
}

#[test]
fn baker_requires_a_king_in_a_gap_and_free_cells_for_transport() -> std::io::Result<()> {
    let mut t = GenericTable::new(KING_ONLY_BAKERS, 2)?;
    let fans = role(&t, ZoneRole::Tableau);
    let cells = role(&t, ZoneRole::Cell);
    let mut destinations = fans.clone();
    destinations.extend(&cells);
    for (from, to, count) in [
        (4, 8, 1),
        (4, 3, 1),
        (4, 0, 1),
        (4, 9, 1),
        (4, 10, 1),
        (4, 11, 1),
    ] {
        transfer(&mut t, fans[from], count, destinations[to]);
    }
    let empty = fans[4];
    assert!(t.game.zone(empty).is_empty());
    assert!(cells.iter().all(|&z| !t.game.zone(z).is_empty()));
    assert!(!t.game.can_apply(action(fans[0], 1, empty)));
    let suit_run = t
        .game
        .spec()
        .rules
        .iter()
        .find(|r| r.from == ZoneRole::Tableau && r.to == ZoneRole::Tableau)
        .unwrap();
    let from = t.game.zone(fans[3]);
    let to = t.game.zone(fans[5]);
    assert!(suit_run
        .run
        .holds(from[from.len() - 1].card, from[from.len() - 2].card));
    assert!(suit_run
        .onto
        .holds(from[from.len() - 2].card, to.last().unwrap().card));
    // The pair is ordered and fits but the empty column contributes no transport.
    assert!(!t.game.can_apply(action(fans[3], 2, fans[5])));
    transfer(&mut t, fans[5], 1, empty);
    checkpoint(&t)?;

    let mut t = GenericTable::new(KING_ONLY_BAKERS, 1)?;
    let fans = role(&t, ZoneRole::Tableau);
    let cells = role(&t, ZoneRole::Cell);
    let suited_tail = action(fans[1], 2, fans[4]);
    assert!(t.game.can_apply(suited_tail));
    for (col, cell) in [0, 2, 3, 5].into_iter().zip(cells) {
        transfer(&mut t, fans[col], 1, cell);
    }
    assert!(!t.game.can_apply(suited_tail));
    t.undo();
    assert!(t.game.can_apply(suited_tail));
    transfer(&mut t, fans[1], 2, fans[4]);
    checkpoint(&t)
}

#[test]
fn four_colours_uses_suit_filter_only_on_the_cells_after_opening() -> std::io::Result<()> {
    let mut t = GenericTable::new(FOUR_COLOURS, 1)?;
    let columns = role(&t, ZoneRole::Tableau);
    let cells = role(&t, ZoneRole::Cell);
    for (i, &column) in columns[..4].iter().enumerate() {
        assert!(t
            .game
            .zone(column)
            .iter()
            .all(|c| c.card.suit == Suit::ALL[i]));
    }
    assert!(!t.game.can_apply(action(columns[2], 1, cells[0])));
    assert!(t.game.can_apply(action(columns[2], 1, cells[2])));
    transfer(&mut t, columns[2], 1, columns[0]);
    assert_eq!(
        t.game.zone(columns[0]).last().unwrap().card.suit,
        Suit::Hearts
    );
    transfer(&mut t, columns[0], 1, cells[2]);
    assert_eq!(t.game.zone(cells[2])[0].card.suit, Suit::Hearts);
    checkpoint(&t)
}

#[test]
fn headquarters_carries_a_suffix_through_mouse_and_keyboard_depth_in_cell_fans(
) -> std::io::Result<()> {
    let mut t = GenericTable::new(HEADQUARTERS, 129)?;
    let columns = role(&t, ZoneRole::Tableau);
    let cells = role(&t, ZoneRole::Cell);
    transfer(&mut t, columns[2], 3, cells[0]);
    assert_eq!(t.game.zone(cells[0]).len(), 3);
    assert!(!t.game.can_apply(action(columns[1], 1, cells[0])));
    let point = hit(&t, cells[0], 1);
    let focus = (0..t.game.spec().zones.len())
        .find_map(|i| {
            let spot = t.at(i);
            (spot.zone == cells[0]).then_some(spot)
        })
        .unwrap();
    assert_eq!(focus.index, 2);
    t.focus = focus;
    t.change_depth(-1);
    assert_eq!(t.focus, point);
    t.activate(t.focus);
    let target = top(&t, cells[1]);
    t.activate(target);
    assert_eq!(t.game.zone(cells[0]).len(), 1);
    assert_eq!(t.game.zone(cells[1]).len(), 2);
    assert_eq!(
        t.save()?.actions,
        [
            action(columns[2], 3, cells[0]),
            action(cells[0], 2, cells[1])
        ]
    );
    checkpoint(&t)?;
    t.undo();
    assert_eq!(t.game.zone(cells[0]).len(), 3);
    t.redo();
    assert_eq!(t.game.zone(cells[1]).len(), 2);
    Ok(())
}

#[test]
fn clink_has_two_alternating_home_cycles() -> std::io::Result<()> {
    let mut t = GenericTable::new(CLINK, 6)?;
    let homes = role(&t, ZoneRole::Foundation);
    let cells = role(&t, ZoneRole::Cell);
    assert!(t.game.zone(homes[0])[0].card.suit.is_red());
    assert!(!t.game.zone(homes[1])[0].card.suit.is_red());
    assert!(homes
        .iter()
        .all(|z| t.game.spec().zones[z.index()].capacity == Some(26)));
    let home_link = t
        .game
        .spec()
        .rules
        .iter()
        .find(|r| r.from == ZoneRole::Cell && r.to == ZoneRole::Foundation)
        .unwrap()
        .onto;
    let king = Card {
        rank: Rank::King,
        suit: Suit::Clubs,
    };
    assert!(home_link.holds(
        Card {
            rank: Rank::Ace,
            suit: Suit::Hearts
        },
        king
    ));
    assert!(!home_link.holds(
        Card {
            rank: Rank::Ace,
            suit: Suit::Spades
        },
        king
    ));
    assert!(!t.game.can_apply(action(cells[0], 1, homes[0])));
    transfer(&mut t, cells[0], 1, homes[1]);
    assert_eq!(t.game.zone(homes[1]).last().unwrap().card.rank, Rank::Two);
    assert!(t.game.zone(cells[0]).is_empty());
    assert_eq!(top(&t, cells[0]).index, 0);
    checkpoint(&t)
}

#[test]
fn footling_rejects_a_two_until_the_fourth_ace_then_replays_the_group_boundary(
) -> std::io::Result<()> {
    let mut t = GenericTable::new(FOOTLING, 42)?;
    let fans = role(&t, ZoneRole::Tableau);
    let cells = role(&t, ZoneRole::Cell);
    let home = role(&t, ZoneRole::Foundation)[0];
    assert_eq!(t.game.zone(fans[7]).last().unwrap().card.rank, Rank::Two);
    assert!(!t.game.can_apply(action(fans[7], 1, home)));
    let mut destinations = fans.clone();
    destinations.extend(&cells);
    destinations.push(home);
    for (from, to, count) in [(0, 12, 1), (5, 12, 1), (6, 12, 1), (0, 8, 1), (0, 12, 1)] {
        assert!(!t.game.can_apply(action(fans[7], 1, home)));
        transfer(&mut t, fans[from], count, destinations[to]);
    }
    assert_eq!(t.game.zone(home).len(), 4);
    assert!(t
        .game
        .zone(home)
        .iter()
        .all(|card| card.card.rank == Rank::Ace));
    transfer(&mut t, fans[7], 1, home);
    assert_eq!(t.game.zone(home).len(), 5);
    assert_eq!(t.game.zone(home)[4].card.rank, Rank::Two);
    assert_ne!(t.game.outcome(), Outcome::Won);
    checkpoint(&t)
}

#[test]
fn headquarters_does_not_turn_an_empty_column_into_another_holding_fan() -> std::io::Result<()> {
    let mut t = GenericTable::new(HEADQUARTERS, 0)?;
    let fans = role(&t, ZoneRole::Tableau);
    let mut targets = fans.clone();
    targets.extend(role(&t, ZoneRole::Cell));
    targets.extend(role(&t, ZoneRole::Foundation));
    for (from, to, count) in [
        (6, 8, 1),
        (6, 9, 1),
        (6, 1, 1),
        (6, 5, 1),
        (6, 10, 1),
        (6, 0, 1),
        (6, 11, 1),
        (6, 15, 1),
        (6, 12, 2),
        (6, 3, 1),
        (6, 5, 1),
        (6, 5, 1),
    ] {
        transfer(&mut t, fans[from], count, targets[to]);
    }
    let empty = fans[6];
    assert!(t.game.zone(empty).is_empty());
    assert!(t.game.zone(fans[0]).last().unwrap().face_up);
    assert!(!t.game.can_apply(action(fans[0], 1, empty)));
    checkpoint(&t)
}

#[test]
fn clink_legal_home_move_is_not_promoted_by_the_suited_safety_shortcut() -> std::io::Result<()> {
    use solgame_core::engine::assist;
    let mut t = GenericTable::new(CLINK, 23)?;
    let columns = role(&t, ZoneRole::Tableau);
    let homes = role(&t, ZoneRole::Foundation);
    let cells = role(&t, ZoneRole::Cell);
    transfer(&mut t, columns[1], 1, homes[0]);
    // Both black suits are already represented at home, so the ordinary
    // suit-count shortcut would call this red Two safe for a suited game.
    let candidate = action(cells[0], 1, homes[1]);
    assert_eq!(
        t.game.zone(cells[0])[0].card,
        Card {
            rank: Rank::Two,
            suit: Suit::Diamonds
        }
    );
    assert_eq!(
        assist::foundation_action(&t.game, cells[0]),
        Some(candidate)
    );
    for suit in [Suit::Clubs, Suit::Spades] {
        assert!(homes
            .iter()
            .any(|&home| t.game.zone(home).iter().any(|c| c.card.suit == suit)));
    }
    assert_eq!(assist::safe_foundation_action(&t.game), None);
    Ok(())
}
