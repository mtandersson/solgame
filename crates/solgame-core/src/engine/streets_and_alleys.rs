//! Open castle-family games on the shared rules engine.

// Compatibility paths for the public game declarations.
pub use crate::games::streets_and_alleys::beleaguered_castle::{
    beleaguered_castle, BELEAGUERED_CASTLE,
};
pub use crate::games::streets_and_alleys::castles_in_spain::{castles_in_spain, CASTLES_IN_SPAIN};
pub use crate::games::streets_and_alleys::chessboard::{chessboard, CHESSBOARD};
pub use crate::games::streets_and_alleys::citadel::{citadel, CITADEL};
pub use crate::games::streets_and_alleys::classic::{streets_and_alleys, STREETS_AND_ALLEYS};
pub use crate::games::streets_and_alleys::fortress::{fortress, FORTRESS};
pub use crate::games::streets_and_alleys::stronghold::{stronghold, STRONGHOLD};

#[cfg(test)]
mod castle_tests {
    use super::*;
    use crate::engine::{assist, registry, save::SaveGame, Action, Event, Game as _, RuleGame};
    use crate::engine::{MaxRun, ZoneId, ZoneRole};
    use crate::{Card, Rank, Suit};

    fn start(id: &str, seed: u64) -> RuleGame {
        registry::lookup_str(id).unwrap().start(seed).unwrap()
    }

    fn single(from: ZoneId, to: ZoneId) -> Action {
        Action::Move { from, to, count: 1 }
    }

    #[test]
    fn seeded_castle_openings_include_every_card_and_replay_the_same_identity() {
        for (id, heights, home_counts) in [
            (BELEAGUERED_CASTLE, vec![6; 8], [1; 4]),
            (CITADEL, vec![3, 4, 5, 5, 6, 6, 5, 6], [2, 3, 4, 3]),
            (CHESSBOARD, vec![6, 6, 5, 5, 5, 5, 5, 5, 5, 5], [0; 4]),
            (CASTLES_IN_SPAIN, vec![4; 13], [0; 4]),
            (STRONGHOLD, vec![7, 7, 7, 7, 6, 6, 6, 6], [0; 4]),
        ] {
            let mut game = start(id, 17);
            assert_eq!(
                game.spec().rules[0].max_run,
                MaxRun::OneWithEmptyBuffers,
                "{id}"
            );
            let columns = game.spec().zones_of(ZoneRole::Tableau);
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            assert!(game.spec().first_of(ZoneRole::Stock).is_none());
            assert_eq!(columns.len(), heights.len(), "{id}");
            for (&col, height) in columns.iter().zip(heights) {
                let pile = game.zone(col);
                assert_eq!(pile.len(), height, "{id}");
                for (i, card) in pile.iter().enumerate() {
                    assert_eq!(card.face_up, id != CASTLES_IN_SPAIN || i == 3, "{id}");
                }
            }
            assert_eq!(homes.len(), 4);
            for ((&home, count), suit) in homes.iter().zip(home_counts).zip(Suit::ALL) {
                assert_eq!(game.zone(home).len(), count, "{id}");
                for (i, state) in game.zone(home).iter().enumerate() {
                    assert_eq!(
                        state.card,
                        Card {
                            rank: Rank::ALL[i],
                            suit
                        }
                    );
                }
            }
            assert_eq!(
                game.view()
                    .zones
                    .iter()
                    .map(|z| z.cards.len())
                    .sum::<usize>(),
                52,
                "{id}"
            );

            let action = game.legal_actions()[0];
            let mut save = SaveGame::new(game.deal_id());
            game.apply(action).unwrap();
            save.actions.push(action);
            let replay = SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap();
            assert_eq!(replay.deal_id(), game.deal_id());
            assert_eq!(replay.view(), game.view());
        }
    }

    #[test]
    fn buffered_castle_transfers_match_reachable_single_moves() {
        // Each prefix uses ordinary single moves from a numbered deal. The
        // Chessboard prefix leaves A♠ on K♠; Spain leaves a hidden source card.
        type TransferFixture<'a> = (&'a str, u64, &'a [(u16, u16)], (u16, u16, u16));
        let cases: [TransferFixture<'_>; 5] = [
            (
                BELEAGUERED_CASTLE,
                234,
                &[
                    (3, 1),
                    (0, 6),
                    (7, 10),
                    (4, 0),
                    (7, 11),
                    (7, 0),
                    (7, 8),
                    (7, 4),
                    (7, 11),
                ],
                (6, 7, 3),
            ),
            (CITADEL, 99, &[(3, 0), (3, 7), (3, 5)], (5, 3, 1)),
            (
                CHESSBOARD,
                51,
                &[(7, 6), (5, 8), (5, 3), (5, 10), (5, 12), (5, 12)],
                (6, 5, 1),
            ),
            (
                CASTLES_IN_SPAIN,
                50,
                &[(10, 15), (10, 5), (10, 9), (10, 12)],
                (5, 10, 12),
            ),
            (
                STRONGHOLD,
                96,
                &[
                    (7, 1),
                    (7, 12),
                    (3, 6),
                    (2, 6),
                    (0, 2),
                    (1, 0),
                    (7, 8),
                    (5, 1),
                    (7, 3),
                    (5, 10),
                    (7, 6),
                    (3, 4),
                    (5, 1),
                    (7, 5),
                ],
                (3, 7, 2),
            ),
        ];
        for (id, seed, steps, (from, spare, to)) in cases {
            let (from, spare, to) = (ZoneId(from), ZoneId(spare), ZoneId(to));
            let mut game = start(id, seed);
            let mut prefix = Vec::new();
            for &(a, b) in steps {
                let action = single(ZoneId(a), ZoneId(b));
                game.apply(action)
                    .unwrap_or_else(|error| panic!("{id} {action:?} {error:?}"));
                prefix.push(action);
            }
            assert!(game.zone(spare).is_empty(), "{id}");
            let before = game.clone();
            if id == CHESSBOARD {
                let source = game.zone(from);
                assert_eq!(source[source.len() - 2].card.rank, Rank::King);
                assert_eq!(source.last().unwrap().card.rank, Rank::Ace);
            }
            let shortcut = Action::CompoundMove { from, to, count: 2 };
            let direct = Action::Move { from, to, count: 2 };
            assert!(game.can_lift_compound(from, 2), "{id}");
            assert!(!game.can_lift(from, 2), "{id}");
            assert!(!game.can_apply(direct), "{id}");
            assert!(!game.legal_actions().contains(&shortcut), "{id}");
            if id == STRONGHOLD {
                let cell = game.spec().first_of(ZoneRole::Cell).unwrap();
                assert_eq!(game.zone(cell).len(), 1);
                assert!(!game.can_apply(Action::CompoundMove {
                    from,
                    to: cell,
                    count: 2
                }));
                assert!(!game.can_apply(Action::Move {
                    from,
                    to: cell,
                    count: 2
                }));
            }
            assert!(
                !game.can_apply(Action::CompoundMove {
                    from,
                    to: spare,
                    count: 2,
                }),
                "{id}: the destination cannot double as parking"
            );
            let mut proof = game.clone();
            for action in [single(from, spare), single(from, to), single(spare, to)] {
                proof.apply(action).unwrap();
            }
            let events = game.apply(shortcut).unwrap();
            let moved = Event::CardsMoved { from, to, count: 2 };
            if id == CASTLES_IN_SPAIN {
                assert_eq!(
                    events.as_slice(),
                    [
                        moved,
                        Event::CardFlipped {
                            zone: from,
                            index: (before.zone(from).len() - 3) as u16,
                            face_up: true,
                        }
                    ]
                );
            } else {
                assert_eq!(events.as_slice(), [moved]);
            }
            assert_eq!(game.view(), proof.view(), "{id}");
            assert!(game.undo());
            assert_eq!(game.view(), before.view(), "{id}");
            assert!(game.redo());
            assert_eq!(game.view(), proof.view(), "{id}");

            let mut save = SaveGame::new(game.deal_id());
            prefix.push(shortcut);
            save.actions = prefix;
            let replay = SaveGame::decode(&save.encode().unwrap())
                .unwrap()
                .replay()
                .unwrap();
            assert_eq!(replay.view(), proof.view(), "{id}");
        }
    }

    #[test]
    fn citadel_promotions_keep_original_tableau_seats_and_surviving_order() {
        let plain = start(BELEAGUERED_CASTLE, 17);
        let citadel = start(CITADEL, 17);
        let promoted: Vec<_> = citadel
            .spec()
            .zones_of(ZoneRole::Foundation)
            .into_iter()
            .flat_map(|id| citadel.zone(id).iter().map(|state| state.card))
            .collect();
        for col in plain.spec().zones_of(ZoneRole::Tableau) {
            let survivors: Vec<_> = plain
                .zone(col)
                .iter()
                .copied()
                .filter(|state| !promoted.contains(&state.card))
                .collect();
            assert_eq!(citadel.zone(col), survivors.as_slice());
        }
    }

    #[test]
    fn chessboard_shares_a_non_ace_start_after_a_home_other_than_the_first_opens() {
        let mut game = start(CHESSBOARD, 25);
        let cols = game.spec().zones_of(ZoneRole::Tableau);
        let homes = game.spec().zones_of(ZoneRole::Foundation);
        let top = |g: &RuleGame, n| g.zone(cols[n]).last().unwrap().card;
        assert_eq!(
            top(&game, 2),
            Card {
                suit: Suit::Diamonds,
                rank: Rank::King
            }
        );
        assert_eq!(
            top(&game, 0),
            Card {
                suit: Suit::Diamonds,
                rank: Rank::Ace
            }
        );
        assert_eq!(
            top(&game, 7),
            Card {
                suit: Suit::Clubs,
                rank: Rank::Ace
            }
        );
        assert!(game.can_apply(single(cols[0], cols[2])));
        assert!(game.can_apply(single(cols[2], cols[0])));
        assert!(!game.can_apply(single(cols[7], cols[2])));
        assert!(assist::safe_foundation_action(&game).is_none());

        game.apply(single(cols[2], homes[1])).unwrap();
        assert!(game.zone(homes[0]).is_empty(), "first home is still empty");
        assert!(
            !game.can_apply(single(cols[7], homes[0])),
            "different foundation start"
        );
        assert!(
            game.can_apply(single(cols[0], homes[1])),
            "wrap King to Ace"
        );
        game.apply(single(cols[0], homes[1])).unwrap();
        assert_eq!(game.zone(homes[1]).len(), 2);
        assert!(game.undo());
        assert_eq!(game.zone(homes[1]).len(), 1);
        assert!(game.redo());
        assert_eq!(game.zone(homes[1]).len(), 2);
    }

    #[test]
    fn spanish_single_move_reveals_exactly_one_card_and_undo_rehides_it() {
        let mut game = start(CASTLES_IN_SPAIN, 17);
        let action = game.legal_actions()[0];
        let Action::Move { from, count: 1, .. } = action else {
            panic!("expected a legal single");
        };
        assert!(!game.zone(from)[2].face_up);
        game.apply(action).unwrap();
        assert!(game.zone(from).last().unwrap().face_up);
        assert!(game.undo());
        assert!(!game.zone(from)[2].face_up);
        assert!(game.redo());
        assert!(game.zone(from)[2].face_up);
    }

    #[test]
    fn stronghold_cell_accepts_one_card_and_can_send_it_to_its_home() {
        let (mut game, ace) = (0..64)
            .find_map(|seed| {
                let game = start(STRONGHOLD, seed);
                let ace = game
                    .spec()
                    .zones_of(ZoneRole::Tableau)
                    .into_iter()
                    .find(|&col| {
                        game.zone(col)
                            .last()
                            .is_some_and(|c| c.card.rank == Rank::Ace)
                    })?;
                Some((game, ace))
            })
            .expect("one seeded deal has an exposed Ace");
        let cols = game.spec().zones_of(ZoneRole::Tableau);
        let cell = game.spec().first_of(ZoneRole::Cell).unwrap();
        let card = game.zone(ace).last().unwrap().card;
        let home = game
            .spec()
            .zones_of(ZoneRole::Foundation)
            .into_iter()
            .find(|&id| game.spec().zones[id.index()].fixed_suit == Some(card.suit))
            .unwrap();
        assert!(game.zone(cell).is_empty());
        assert!(!game.can_apply(Action::Move {
            from: ace,
            count: 2,
            to: cell
        }));
        game.apply(single(ace, cell)).unwrap();
        assert_eq!(game.zone(cell).len(), 1);
        assert!(!game.can_apply(single(cols[0], cell)));
        game.apply(single(cell, home)).unwrap();
        assert!(game.zone(cell).is_empty());
        assert!(!game.can_apply(single(home, cell)));
        assert!(game.undo());
        assert_eq!(game.zone(cell).len(), 1);
    }
}
