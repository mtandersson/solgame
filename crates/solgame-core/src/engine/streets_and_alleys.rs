//! Open castle-family games on the shared rules engine.

use std::sync::Arc;

use super::spec::*;
use crate::{Rank, Suit};

pub const STREETS_AND_ALLEYS: &str = "streets-and-alleys";

pub const FORTRESS: &str = "fortress";

pub fn streets_and_alleys() -> Arc<GameSpec> {
    open_castle(
        STREETS_AND_ALLEYS,
        "Streets and Alleys",
        &[7, 7, 7, 7, 6, 6, 6, 6],
        RankStep::Descending,
        SuitRule::Any,
    )
}

pub fn fortress() -> Arc<GameSpec> {
    open_castle(
        FORTRESS,
        "Fortress",
        &[6, 6, 5, 5, 5, 5, 5, 5, 5, 5],
        RankStep::Adjacent,
        SuitRule::Same,
    )
}

pub const BELEAGUERED_CASTLE: &str = "beleaguered-castle";
pub const CITADEL: &str = "citadel";
pub const CHESSBOARD: &str = "chessboard";
pub const CASTLES_IN_SPAIN: &str = "castles-in-spain";
pub const STRONGHOLD: &str = "stronghold";

pub fn beleaguered_castle() -> Arc<GameSpec> {
    finish(suited_castle(BELEAGUERED_CASTLE, "Beleaguered Castle"))
}

pub fn citadel() -> Arc<GameSpec> {
    let mut spec = suited_castle(CITADEL, "Citadel");
    spec.deal[1] = DealStep::RoundRobinWithFoundationPromotions {
        role: ZoneRole::Tableau,
    };
    finish(spec)
}

pub fn chessboard() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        CHESSBOARD,
        "Chessboard",
        &[6, 6, 5, 5, 5, 5, 5, 5, 5, 5],
        RankStep::AdjacentWrap,
        SuitRule::Same,
    ));
    let home = &mut spec.rules[1];
    home.onto.rank = RankStep::AscendingWrap;
    home.empty = EmptyAccepts::SharedFoundationBase;
    finish(spec)
}

pub fn castles_in_spain() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        CASTLES_IN_SPAIN,
        "Castles in Spain",
        &[4; 13],
        RankStep::Descending,
        SuitRule::Any,
    ));
    spec.deal[0] = DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: vec![4; 13],
        face_up_tail: 1,
    };
    spec.rules[0].onto.colour = ColourRule::Alternating;
    spec.flip_exposed = true;
    finish(spec)
}

pub fn stronghold() -> Arc<GameSpec> {
    let mut spec = with_suited_homes(open_castle(
        STRONGHOLD,
        "Stronghold",
        &[7, 7, 7, 7, 6, 6, 6, 6],
        RankStep::Descending,
        SuitRule::Any,
    ));
    spec.zones
        .push(ZoneSpec::new("cell1", ZoneRole::Cell, Layout::Pile, (0, 0)).capacity(1));
    let tableau = spec.rules[0];
    let home = spec.rules[1];
    spec.rules.extend([
        MoveRule {
            to: ZoneRole::Cell,
            empty: EmptyAccepts::Any,
            onto: Link {
                rank: RankStep::Never,
                ..tableau.onto
            },
            ..tableau
        },
        MoveRule {
            from: ZoneRole::Cell,
            ..tableau
        },
        MoveRule {
            from: ZoneRole::Cell,
            ..home
        },
    ]);
    finish(spec)
}

fn suited_castle(id: &str, title: &str) -> GameSpec {
    let mut spec = with_suited_homes(open_castle(
        id,
        title,
        &[6; 8],
        RankStep::Descending,
        SuitRule::Any,
    ));
    spec.deal.insert(
        0,
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        },
    );
    spec
}

fn with_suited_homes(spec: Arc<GameSpec>) -> GameSpec {
    let mut spec = Arc::unwrap_or_clone(spec);
    // These profiles stay single-card even when the shared template opts in.
    spec.rules[0].max_run = MaxRun::One;
    for (home, suit) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == ZoneRole::Foundation)
        .zip(Suit::ALL)
    {
        home.fixed_suit = Some(suit);
        home.capacity = Some(13);
    }
    spec
}

fn finish(spec: GameSpec) -> Arc<GameSpec> {
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

fn open_castle(
    id: &str,
    title: &str,
    heights: &[u8],
    rank: RankStep,
    suit: SuitRule,
) -> Arc<GameSpec> {
    let mut zones = (0..heights.len() as u8)
        .map(|column| {
            ZoneSpec::new(
                format!("tableau{}", column + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (column, 1),
            )
        })
        .collect::<Vec<_>>();
    zones.extend((0..4).map(|pile| {
        ZoneSpec::new(
            format!("foundation{}", pile + 1),
            ZoneRole::Foundation,
            Layout::Pile,
            (pile, 0),
        )
    }));

    let run = Link {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    let spec = GameSpec {
        id: GameId::new(id),
        title: title.into(),
        rules_revision: 1,
        shuffle_revision: 1,
        decks: 1,
        run_suits: None,
        zones,
        deal: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: heights.to_vec(),
            face_up_tail: heights
                .iter()
                .copied()
                .max()
                .expect("nonempty castle columns"),
        }],
        rules: vec![
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Tableau,
                max_run: MaxRun::OneWithEmptyBuffers,
                run,
                onto: Link { rank, suit, ..run },
                empty: EmptyAccepts::Any,
            },
            MoveRule {
                from: ZoneRole::Tableau,
                to: ZoneRole::Foundation,
                max_run: MaxRun::One,
                run,
                onto: Link {
                    rank: RankStep::Ascending,
                    suit: SuitRule::Same,
                    ..run
                },
                empty: EmptyAccepts::Rank(Rank::Ace),
            },
        ],
        stock: None,
        deal_row: None,
        collect: None,
        pair: None,
        compaction: None,
        refill: None,
        reach: None,
        clock: None,
        flip_exposed: false,
        win: WinRule::AllCardsIn(ZoneRole::Foundation),
    };
    spec.validate().expect("built-in spec is valid");
    Arc::new(spec)
}

#[cfg(test)]
mod castle_tests {
    use super::*;
    use crate::engine::{assist, registry, save::SaveGame, Action, Game as _, RuleGame};
    use crate::Card;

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
            assert_eq!(game.spec().rules[0].max_run, MaxRun::One, "{id}");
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
