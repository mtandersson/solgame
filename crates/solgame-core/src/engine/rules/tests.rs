fn grounds_position(source: &[Card], destination: &[Card]) -> (RuleGame, ZoneId, ZoneId, ZoneId) {
    let mut game = RuleGame::new(super::super::spider::grounds_for_a_divorce(), 0).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let (from, spare, to) = (columns[0], columns[1], columns[2]);
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    for (zone, cards) in [(from, source), (to, destination)] {
        for card in cards {
            let idx = deck.iter().position(|state| state.card == *card).unwrap();
            game.state.zones[zone.index()].push(CardState {
                face_up: true,
                ..deck.swap_remove(idx)
            });
        }
    }
    let stock = game.spec.first_of(ZoneRole::Stock).unwrap();
    for card in &mut deck {
        card.face_up = false;
    }
    game.state.zones[stock.index()] = deck;
    (game, from, spare, to)
}

#[test]
fn grounds_keeps_a_suited_ace_king_inside_its_ordinary_packet() {
    let card = |rank, suit| Card { rank, suit };
    let ace = card(Rank::Ace, Suit::Spades);
    let king = card(Rank::King, Suit::Spades);
    let (mut game, from, spare, to) = grounds_position(
        &[card(Rank::Two, Suit::Hearts), ace, king],
        &[card(Rank::Three, Suit::Diamonds)],
    );
    assert_eq!(game.buffered_chunks(from, 3), Some(vec![1, 2]));
    assert!(game.can_apply(Action::Move {
        from,
        to: spare,
        count: 2
    }));
    assert!(!game.can_apply(Action::CompoundMove {
        from,
        to: spare,
        count: 2
    }));
    let mut proof = game.clone();
    for action in [
        Action::Move {
            from,
            to: spare,
            count: 2,
        },
        Action::Move { from, to, count: 1 },
        Action::Move {
            from: spare,
            to,
            count: 2,
        },
    ] {
        proof.apply(action).unwrap();
    }
    game.apply(Action::CompoundMove { from, to, count: 3 })
        .unwrap();
    assert_eq!(game.state, proof.state);

    // Ace cannot be restored onto a King in the descending direction.
    let (reverse, from, _, to) = grounds_position(
        &[king, card(Rank::Ace, Suit::Hearts)],
        &[card(Rank::Ace, Suit::Diamonds)],
    );
    assert!(!reverse.can_lift_compound(from, 2));
    assert!(!reverse.can_apply(Action::CompoundMove { from, to, count: 2 }));
}

#[test]
fn grounds_refuses_premature_collection_before_restoring_a_mixed_packet() {
    let card = |rank, suit| Card { rank, suit };
    let twelve: Vec<_> = Rank::ALL[1..]
        .iter()
        .rev()
        .map(|&rank| card(rank, Suit::Spades))
        .collect();
    let (mut game, from, spare, to) = grounds_position(
        &[
            card(Rank::Ace, Suit::Spades),
            card(Rank::King, Suit::Hearts),
        ],
        &twelve,
    );
    let before = game.clone();
    let mut primitives = game.clone();
    primitives
        .apply(Action::Move {
            from,
            to: spare,
            count: 1,
        })
        .unwrap();
    let early = primitives
        .apply(Action::Move { from, to, count: 1 })
        .unwrap();
    assert!(early
        .iter()
        .any(|event| matches!(event, Event::RunCompleted { .. })));
    primitives
        .apply(Action::Move {
            from: spare,
            to,
            count: 1,
        })
        .unwrap();
    assert!(game.can_lift_compound(from, 2));
    assert!(game
        .apply(Action::CompoundMove { from, to, count: 2 })
        .is_err());
    assert_eq!(game, before);
}

#[test]
fn whitehead_declines_to_lift_an_opposite_colour_boundary() {
    let mut game = RuleGame::new(super::super::klondike::whitehead(), 38).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let (source, spare, target) = (columns[3], columns[0], columns[4]);
    let action = Action::CompoundMove {
        from: source,
        to: target,
        count: 2,
    };
    assert!(!game.can_lift_compound(source, 2)); // No spare in the initial deal.
    game.apply(Action::Move {
        from: spare,
        to: source,
        count: 1,
    })
    .unwrap();
    assert!(game.can_apply(action));

    // Replace the upper card with the other colour at the same rank,
    // keeping a spare and the descending rank relationship.
    game.state.zones[source.index()]
        .last_mut()
        .unwrap()
        .card
        .suit = Suit::Hearts;
    let before = game.clone();
    assert!(!game.can_lift_compound(source, 2));
    assert!(game.apply(action).is_err());
    assert_eq!(game, before);
}
#[test]
fn buffered_move_requires_visible_ordered_cards_and_explicit_rules() {
    let setup = Action::Move {
        from: ZoneId(9),
        to: ZoneId(0),
        count: 1,
    };
    let shortcut = Action::CompoundMove {
        from: ZoneId(0),
        to: ZoneId(8),
        count: 2,
    };
    let mut simon = RuleGame::new(super::super::simple_simon::simple_simon(), 1).unwrap();
    simon.apply(setup).unwrap();
    assert!(simon.can_apply(shortcut));
    for index in [7, 8] {
        let mut hidden = simon.clone();
        hidden.state.zones[0][index].face_up = false;
        let before = hidden.clone();
        assert!(!hidden.can_lift_compound(ZoneId(0), 2));
        assert!(hidden.apply(shortcut).is_err());
        assert_eq!(hidden, before);
    }
    let mut unordered = simon.clone();
    unordered.state.zones[0].swap(7, 8);
    let before = unordered.clone();
    assert!(!unordered.can_lift_compound(ZoneId(0), 2));
    assert!(unordered.apply(shortcut).is_err());
    assert_eq!(unordered, before);
    let mut ordinary_spec = simon.spec.as_ref().clone();
    ordinary_spec.rules[0].max_run = MaxRun::Unlimited;
    simon.spec = Arc::new(ordinary_spec);
    let before = simon.clone();
    assert!(!simon.can_lift_compound(ZoneId(0), 2));
    assert!(simon.apply(shortcut).is_err());
    assert_eq!(simon, before);
}

#[test]
fn shortcuts_of_old_saves_replay_and_a_refill_supply_closes_the_buffers() {
    use super::super::{registry, save::SaveGame};

    let single = |from, to| Action::Move { from, to, count: 1 };

    // Deal and build a suited pair before any stock draws or temporary moves.
    // On stock-refill games it is important not to open a gap in this setup.
    for (id, refill, other, seed, [origin, source, target, parking]) in [
        (
            "archipelago",
            ZoneRole::Waste,
            ZoneRole::Stock,
            0,
            [9, 4, 0, 2],
        ),
        (
            "evening-star",
            ZoneRole::Stock,
            ZoneRole::Waste,
            2,
            [3, 5, 0, 6],
        ),
    ] {
        let mut game = registry::lookup_str(id).unwrap().start(seed).unwrap();
        let columns = game.spec.zones_of(ZoneRole::Tableau);
        let cells = game.spec.zones_of(ZoneRole::Cell);
        let (from, to, spare) = (columns[source], columns[target], columns[parking]);
        let build = single(columns[origin], from);
        game.apply(build).unwrap();
        let mut actions = vec![build];
        let supply = game.spec.first_of(refill).unwrap();
        let unrelated = game.spec.first_of(other).unwrap();
        while !game.zone(supply).is_empty() {
            game.apply(Action::Draw).unwrap();
            actions.push(Action::Draw);
        }
        for action in [single(to, cells[0]), single(spare, cells[1])] {
            game.apply(action).unwrap();
            actions.push(action);
        }
        assert!(game.zone(supply).is_empty());
        assert!(!game.zone(unrelated).is_empty());
        let action = Action::CompoundMove { from, count: 2, to };
        assert!(!game.legal_actions().contains(&action));
        assert!(game.can_apply(Action::Move { from, count: 2, to }));
        let original = game.state.clone();
        let mut proof = game.clone();
        for step in [single(from, spare), single(from, to), single(spare, to)] {
            proof.apply(step).unwrap();
        }
        game.apply(action).unwrap();
        assert_eq!(game.state, proof.state);
        actions.push(action);
        let mut save = SaveGame::new(game.deal_id());
        save.actions = actions;
        let restored = SaveGame::decode(&save.encode().unwrap())
            .unwrap()
            .replay()
            .unwrap();
        assert_eq!(restored.state, game.state);
        assert!(game.undo());
        assert_eq!(game.state, original);

        // Without the plain run move, a gap that refills itself cannot buffer.
        let columns_only = |game: &mut RuleGame| {
            let rules = &mut Arc::make_mut(&mut game.spec).rules;
            for rule in rules
                .iter_mut()
                .filter(|rule| rule.max_run == MaxRun::FreeCells)
            {
                rule.max_run = MaxRun::OneWithEmptyBuffers;
            }
        };
        game.apply(single(cells[0], to)).unwrap();
        columns_only(&mut game);
        assert!(game.can_lift_compound(from, 2));
        if refill == ZoneRole::Waste {
            game.apply(Action::Draw).unwrap();
            // One of the two drawn cards fills the spare; waste is active again.
            assert!(!game.zone(supply).is_empty());
            assert!(game.buffered_chunks(from, 2).is_none());
        } else {
            let mut early = registry::lookup_str(id).unwrap().start(seed).unwrap();
            early.apply(build).unwrap();
            columns_only(&mut early);
            assert!(!early.zone(supply).is_empty());
            assert!(early.buffered_chunks(from, 2).is_none());
        }
    }
}

#[test]
fn buffered_spider_reveal_ignores_the_hidden_card_identity() {
    let mut game = RuleGame::new(
        super::super::spider::spiderette(super::super::spider::SpideretteSuits::Four),
        1,
    )
    .unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    for (from, to) in [(1, 3), (1, 5), (6, 1), (6, 2), (0, 6)] {
        game.apply(Action::Move {
            from: columns[from],
            to: columns[to],
            count: 1,
        })
        .unwrap();
    }
    let from = columns[5];
    let to = columns[2];
    let spare = columns[0];
    let reveal = game.zone(from).len() - 3;
    let other_hidden = game.zone(to)[0];
    let original_hidden = game.zone(from)[reveal];
    assert!(!other_hidden.face_up && !original_hidden.face_up);
    assert_ne!(other_hidden.card, original_hidden.card);
    let mut changed = game.clone();
    changed.state.zones[from.index()][reveal] = other_hidden;
    changed.state.zones[to.index()][0] = original_hidden;
    for mut before in [game, changed] {
        assert!(before.can_lift_compound(from, 2));
        assert!(!before.can_apply(Action::CompoundMove {
            from,
            to: spare,
            count: 2,
        }));
        let mut proof = before.clone();
        for (from, to) in [(from, spare), (from, to), (spare, to)] {
            proof.apply(Action::Move { from, to, count: 1 }).unwrap();
        }
        let hidden = before.zone(from)[reveal];
        let events = before
            .apply(Action::CompoundMove { from, to, count: 2 })
            .unwrap();
        assert_eq!(
            events.as_slice(),
            &[
                Event::CardsMoved { from, to, count: 2 },
                Event::CardFlipped {
                    zone: from,
                    index: reveal as u16,
                    face_up: true,
                },
            ]
        );
        assert_eq!(before.view(), proof.view());
        assert_eq!(before.zone(from)[reveal].card, hidden.card);
        assert!(before.zone(from)[reveal].face_up);
    }
}

#[test]
fn opted_in_single_card_profiles_equal_the_ordinary_buffered_moves() {
    use crate::engine::registry;

    // Explicit audited profiles: each keeps its particular card-link law,
    // ordinary one-card limit, and existing automatic turn-over behavior.
    for id in [
        "emperor",
        "forty-thieves",
        "forty-and-eight",
        "deuces",
        "limited",
        "maria",
        "diplomat",
        "switchback",
        "high-meadow",
        "streets-and-alleys",
        "fortress",
        "flower-garden",
    ] {
        let mut game = registry::lookup_str(id).unwrap().start(17).unwrap();
        let columns = game.spec.zones_of(ZoneRole::Tableau);
        let (source, spare, target) = (columns[0], columns[1], columns[2]);
        let link = game
            .rule_for(ZoneRole::Tableau, ZoneRole::Tableau)
            .unwrap()
            .onto;
        let cards: Vec<_> = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| Card { rank, suit }))
            .collect();
        let (top, bottom, parent) = cards
            .iter()
            .find_map(|&parent| {
                let pick = |lower, except| {
                    cards
                        .iter()
                        .copied()
                        .find(|&upper| upper != except && link.holds(upper, lower))
                };
                let bottom = pick(parent, parent)?;
                let top = pick(bottom, parent)?;
                Some((top, bottom, parent))
            })
            .unwrap();
        let mut deck: Vec<_> = game
            .state
            .zones
            .iter_mut()
            .flat_map(|pile| pile.drain(..))
            .collect();
        let position = |deck: &mut Vec<CardState>, card: Card| {
            let at = deck.iter().position(|state| state.card == card).unwrap();
            CardState {
                face_up: true,
                ..deck.swap_remove(at)
            }
        };
        let bottom = position(&mut deck, bottom);
        let top = position(&mut deck, top);
        let parent = position(&mut deck, parent);
        let wrong_parent_at = deck
            .iter()
            .position(|state| !link.holds(bottom.card, state.card))
            .unwrap();
        let wrong_parent = CardState {
            face_up: true,
            ..deck.swap_remove(wrong_parent_at)
        };
        for &column in &columns[3..] {
            game.state.zones[column.index()].push(CardState {
                face_up: true,
                ..deck.pop().unwrap()
            });
        }
        if game.spec.flip_exposed {
            game.state.zones[source.index()].push(CardState {
                face_up: false,
                ..deck.pop().unwrap()
            });
        }
        game.state.zones[source.index()].extend([bottom, top]);
        game.state.zones[target.index()].push(parent);
        let filler = columns[3].index();
        game.state.zones[filler].push(wrong_parent);
        // Retain every original card identity. Unused fixture cards live
        // under a filler pile when the profile has no stock.
        if let Some(stock) = game.spec.first_of(ZoneRole::Stock) {
            for card in &mut deck {
                card.face_up = false;
            }
            game.state.zones[stock.index()] = deck;
        } else {
            for card in &mut deck {
                card.face_up = true;
            }
            drop(game.state.zones[filler].splice(0..0, deck));
        }

        let single = |from, to| Action::Move { from, to, count: 1 };
        let action = Action::CompoundMove {
            from: source,
            to: target,
            count: 2,
        };
        let direct = Action::Move {
            from: source,
            to: target,
            count: 2,
        };
        assert!(game.can_lift_compound(source, 2), "{id}");
        assert!(!game.can_lift(source, 2), "{id}");
        assert!(!game.can_apply(direct), "{id}");
        assert!(!game.legal_actions().contains(&action), "{id}");
        assert!(
            !game.can_apply(Action::CompoundMove {
                from: source,
                to: spare,
                count: 2
            }),
            "{id}"
        );
        let mut proof = game.clone();
        for step in [
            single(source, spare),
            single(source, target),
            single(spare, target),
        ] {
            proof
                .apply(step)
                .unwrap_or_else(|e| panic!("{id}: {step:?}: {e:?}"));
        }
        let mut no_spare = game.clone();
        let wrong_parent = no_spare.state.zones[filler].pop().unwrap();
        no_spare.state.zones[spare.index()].push(wrong_parent);
        assert!(!no_spare.can_apply(action), "{id}");
        let mut wrong_link = game.clone();
        let wrong_parent = wrong_link.state.zones[filler].pop().unwrap();
        let original_parent =
            std::mem::replace(&mut wrong_link.state.zones[target.index()][0], wrong_parent);
        wrong_link.state.zones[filler].push(original_parent);
        assert!(!wrong_link.can_apply(action), "{id}");
        let mut hidden = game.clone();
        hidden.state.zones[source.index()]
            .last_mut()
            .unwrap()
            .face_up = false;
        assert!(!hidden.can_apply(action), "{id}");

        let before = game.clone();
        let events = game.apply(action).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        assert_eq!(
            events[0],
            Event::CardsMoved {
                from: source,
                to: target,
                count: 2
            },
            "{id}"
        );
        assert_eq!(game.state, proof.state, "{id}");
        assert_eq!(game.move_count(), 1, "{id}");
        assert!(game.undo());
        assert_eq!(game.state, before.state, "{id}");
        assert!(game.redo());
        assert_eq!(game.state, proof.state, "{id}");
    }
}

#[test]
fn accordion_wins_when_the_whole_deck_sits_in_one_pile() {
    use crate::engine::accordion::accordion;

    let mut game = RuleGame::new(accordion(), 5).unwrap();
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    for card in &mut deck {
        card.face_up = true;
    }
    let last = deck.pop().unwrap();
    // A neighbour of the same suit as the last card, left on top of the big pile.
    let at = deck
        .iter()
        .position(|c| c.card.suit == last.card.suit)
        .unwrap();
    let partner = deck.remove(at);
    deck.push(partner);
    game.state.zones[0] = deck;
    game.state.zones[1] = vec![last];
    assert!(!game.is_won());
    let events = game
        .apply(Action::Move {
            from: ZoneId(1),
            count: 1,
            to: ZoneId(0),
        })
        .unwrap();
    assert!(events.contains(&Event::Won));
    assert_eq!(game.zone(ZoneId(0)).len(), 52);
    assert!(game.undo());
    assert!(!game.is_won());
}

use super::*;
use crate::engine::spider::{spider_with_profile, SpiderProfile};

type SpiderFixtureRow<'a> = (usize, &'a [(Rank, Suit)]);

// Start from real seeded instances; expose only cards named by the fixture.
fn arrange_spider(spec: Arc<GameSpec>, rows: &[SpiderFixtureRow<'_>]) -> RuleGame {
    let mut game = RuleGame::new(spec, 17).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    for &(col, cards) in rows {
        for &(rank, suit) in cards {
            let at = deck
                .iter()
                .position(|state| state.card == (Card { rank, suit }))
                .unwrap();
            let card = deck.swap_remove(at);
            game.state.zones[columns[col].index()].push(CardState {
                face_up: true,
                ..card
            });
        }
    }
    let stock = game.spec.first_of(ZoneRole::Stock).unwrap();
    for card in &mut deck {
        card.face_up = false;
    }
    game.state.zones[stock.index()] = deck;
    game
}

#[test]
fn spider_variants_distinguish_mixed_transfers_and_collection() {
    use crate::engine::spider::{black_widow, relaxed_spider, tarantula};
    use Rank::{Eight, Seven, Six};
    use Suit::{Clubs, Diamonds, Hearts};
    let rows: &[SpiderFixtureRow<'_>] = &[
        (0, &[(Seven, Hearts), (Six, Diamonds)]),
        (1, &[(Seven, Clubs), (Six, Diamonds)]),
        (2, &[(Eight, Clubs)]),
    ];
    for (spec, same_colour, mixed_colour, can_deal_with_gaps) in [
        (black_widow(), true, true, false),
        (tarantula(), true, false, false),
        (relaxed_spider(), false, false, true),
    ] {
        let game = arrange_spider(spec, rows);
        let cols = game.spec.zones_of(ZoneRole::Tableau);
        for (i, allowed) in [same_colour, mixed_colour].into_iter().enumerate() {
            assert_eq!(
                game.can_apply(Action::Move {
                    from: cols[i],
                    count: 2,
                    to: cols[2]
                }),
                allowed
            );
        }
        assert_eq!(game.spec.collect.unwrap().link.suit, SuitRule::Same);
        assert_eq!(game.can_apply(Action::DealRow), can_deal_with_gaps);
    }
}

#[test]
fn relaxed_spider_requires_verified_buffering_for_mixed_runs() {
    use crate::engine::spider::relaxed_spider;
    use Rank::{Eight, Nine, Queen, Seven, Six};
    use Suit::{Clubs, Diamonds, Hearts, Spades};
    let rows: &[SpiderFixtureRow<'_>] = &[
        (0, &[(Seven, Hearts), (Six, Diamonds)]),
        (1, &[(Queen, Spades)]),
        (2, &[(Eight, Clubs)]),
        (4, &[(Queen, Clubs)]),
        (5, &[(Queen, Diamonds)]),
        (6, &[(Queen, Hearts)]),
        (7, &[(Nine, Clubs)]),
        (8, &[(Nine, Hearts)]),
        (9, &[(Nine, Spades)]),
    ];
    let classic = arrange_spider(spider_with_profile(SpiderProfile::FourSuit), rows);
    let mut relaxed = arrange_spider(relaxed_spider(), rows);
    let cols = relaxed.spec.zones_of(ZoneRole::Tableau);
    assert!(relaxed.zone(cols[3]).is_empty());
    assert_eq!(
        cols.iter()
            .filter(|&&col| relaxed.zone(col).is_empty())
            .count(),
        1
    );
    let compound = Action::CompoundMove {
        from: cols[0],
        count: 2,
        to: cols[2],
    };
    assert!(classic.can_apply(compound), "the control may use the spare");
    let from = cols[0];
    let to = cols[2];
    let spare = cols[3];
    let before = relaxed.clone();
    assert!(!relaxed.can_apply(Action::Move { from, to, count: 2 }));
    assert!(!relaxed.legal_actions().contains(&compound));
    assert!(relaxed.can_apply(compound));
    assert!(!relaxed.can_apply(Action::CompoundMove {
        from,
        count: 2,
        to: spare,
    }));

    let mut primitive = before.clone();
    for (from, to) in [(from, spare), (from, to), (spare, to)] {
        primitive
            .apply(Action::Move { from, to, count: 1 })
            .unwrap();
    }
    relaxed.apply(compound).unwrap();
    assert_eq!(relaxed.view(), primitive.view());
    assert_eq!(relaxed.move_count(), 1);
    assert!(relaxed.undo());
    assert_eq!(relaxed.view(), before.view());
}

#[test]
fn wrapped_collection_keeps_suits_and_undoes_as_one_move() {
    use crate::engine::spider::grounds_for_a_divorce;
    use Rank::*;
    let suit = Suit::Spades;
    let ranks = [
        Queen, Jack, Ten, Nine, Eight, Seven, Six, Five, Four, Three, Two, Ace,
    ];
    let mut run: Vec<_> = ranks.into_iter().map(|rank| (rank, suit)).collect();
    let king = [(King, suit)];
    for mixed in [false, true] {
        if mixed {
            run[0].1 = Suit::Clubs;
        }
        let mut game = arrange_spider(grounds_for_a_divorce(), &[(0, &run), (1, &king)]);
        let cols = game.spec.zones_of(ZoneRole::Tableau);
        let home = game.spec.first_of(ZoneRole::Foundation).unwrap();
        let before = game.clone();
        let events = game
            .apply(Action::Move {
                from: cols[1],
                count: 1,
                to: cols[0],
            })
            .unwrap();
        assert_eq!(game.zone(home).len(), if mixed { 0 } else { 13 });
        assert_eq!(
            events
                .iter()
                .any(|e| matches!(e, Event::RunCompleted { .. })),
            !mixed
        );
        let after = game.clone();
        assert!(game.undo());
        assert_eq!(game.view(), before.view());
        assert!(game.redo());
        assert_eq!(game.view(), after.view());
    }
}

#[test]
fn occupied_stock_rows_skip_gaps_and_fall_back_to_the_leftmost_slot() {
    use crate::engine::spider::{grounds_for_a_divorce, relaxed_spider};
    let first = [(Rank::Five, Suit::Spades)];
    let last = [(Rank::Nine, Suit::Hearts)];
    for (spec, expected) in [(grounds_for_a_divorce(), 2), (relaxed_spider(), 10)] {
        let mut game = arrange_spider(spec, &[(1, &first), (8, &last)]);
        let cols = game.spec.zones_of(ZoneRole::Tableau);
        let stock = game.spec.first_of(ZoneRole::Stock).unwrap();
        let before = game.zone(stock).len();
        game.apply(Action::DealRow).unwrap();
        assert_eq!(game.zone(stock).len(), before - expected);
        assert_eq!(game.zone(cols[1]).len(), 2);
        assert_eq!(game.zone(cols[8]).len(), 2);
        assert_eq!(game.zone(cols[0]).is_empty(), expected == 2);
    }

    let mut empty = arrange_spider(grounds_for_a_divorce(), &[]);
    let cols = empty.spec.zones_of(ZoneRole::Tableau);
    let stock = empty.spec.first_of(ZoneRole::Stock).unwrap();
    empty.apply(Action::DealRow).unwrap();
    assert_eq!(empty.zone(stock).len(), 103);
    assert_eq!(empty.zone(cols[0]).len(), 1);
    assert!(cols[1..].iter().all(|&col| empty.zone(col).is_empty()));

    let mut partial = arrange_spider(grounds_for_a_divorce(), &[(1, &first), (8, &last)]);
    let stock = partial.spec.first_of(ZoneRole::Stock).unwrap();
    partial.state.zones[stock.index()].truncate(1);
    let cols = partial.spec.zones_of(ZoneRole::Tableau);
    partial.apply(Action::DealRow).unwrap();
    assert!(partial.zone(stock).is_empty());
    assert_eq!(partial.zone(cols[1]).len(), 2);
    assert_eq!(partial.zone(cols[8]).len(), 1);
}

#[test]
fn forty_thieves_needs_both_identical_kings_to_finish_all_104_cards() {
    use crate::engine::forty_thieves::forty_thieves;

    let mut game = RuleGame::new(forty_thieves(), 33).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let foundations = game.spec.zones_of(ZoneRole::Foundation);
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    deck.sort_unstable_by_key(|card| card.instance);
    for card in &mut deck {
        card.face_up = true;
    }
    for (i, &foundation) in foundations.iter().enumerate() {
        let end = if [0, 4].contains(&i) { 11 } else { 13 };
        game.state.zones[foundation.index()] = deck[i * 13..i * 13 + end].to_vec();
    }
    // Two packs of the same suit leave two distinct Queens and Kings in play.
    game.state.zones[columns[0].index()] = deck[11..13].iter().rev().copied().collect();
    game.state.zones[columns[1].index()] = deck[63..65].iter().rev().copied().collect();
    let before = game.clone();
    let transfer = |from, to| Action::Move { from, to, count: 1 };

    game.apply(transfer(columns[0], columns[2])).unwrap(); // A Queen fits a gap.
    game.apply(transfer(columns[2], foundations[0])).unwrap();
    game.apply(transfer(columns[0], foundations[0])).unwrap();
    game.apply(transfer(columns[1], foundations[4])).unwrap();
    assert_eq!(game.outcome(), Outcome::Playing);
    assert_eq!(
        foundations
            .iter()
            .map(|&z| game.zone(z).len())
            .sum::<usize>(),
        103
    );
    assert!(!game.can_apply(transfer(columns[1], foundations[0])));
    let events = game.apply(transfer(columns[1], foundations[4])).unwrap();
    assert!(events.contains(&Event::Won));
    assert_eq!(game.outcome(), Outcome::Won);
    assert!(game.legal_actions().is_empty());
    assert_eq!(
        foundations
            .iter()
            .map(|&z| game.zone(z).len())
            .sum::<usize>(),
        104
    );
    let first = game.zone(foundations[0]).last().unwrap();
    let second = game.zone(foundations[4]).last().unwrap();
    assert_eq!(first.card, second.card);
    assert_ne!(first.instance, second.instance);
    for _ in 0..5 {
        assert!(game.undo());
    }
    assert_eq!(game.view(), before.view());
    for _ in 0..5 {
        assert!(game.redo());
    }
    assert!(!game.redo());
    assert_eq!(game.outcome(), Outcome::Won);
}

#[test]
fn spiderette_partial_row_still_requires_all_columns_and_collects_under_one_action() {
    let mut game = RuleGame::new(spider_with_profile(SpiderProfile::Spiderette), 5).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let foundations = game.spec.zones_of(ZoneRole::Foundation);
    let stock = game.spec.first_of(ZoneRole::Stock).unwrap();
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    deck.sort_unstable_by_key(|card| card.instance);
    for card in &mut deck {
        card.face_up = true;
    }
    for (i, &foundation) in foundations[..2].iter().enumerate() {
        game.state.zones[foundation.index()] =
            deck[i * 13..(i + 1) * 13].iter().rev().copied().collect();
    }
    game.state.zones[columns[0].index()] = deck[27..39].iter().rev().copied().collect();
    for (i, card) in deck[39..50].iter().copied().enumerate() {
        game.state.zones[columns[1 + i % 6].index()].push(card);
    }
    game.state.zones[stock.index()] = [deck[50], deck[51], deck[26]]
        .into_iter()
        .map(|card| CardState {
            face_up: false,
            ..card
        })
        .collect();

    let before = game.clone();
    let mut gap = before.clone();
    let removed = std::mem::take(&mut gap.state.zones[columns[6].index()]);
    gap.state.zones[columns[5].index()].extend(removed);
    assert_eq!(
        gap.apply(Action::DealRow),
        Err(IllegalMove::BlockedByEmptyZone)
    );
    game.apply(Action::DealRow).unwrap();
    assert!(game.zone(columns[0]).is_empty()); // The newly dealt ace was collected.
    assert_eq!(game.zone(foundations[2]).len(), 13);
    assert_eq!(
        game.zone(columns[1]).last().unwrap().instance,
        deck[51].instance
    );
    assert_eq!(
        game.zone(columns[2]).last().unwrap().instance,
        deck[50].instance
    );
    for &col in &columns[3..] {
        assert_eq!(game.zone(col), before.zone(col));
    }
    assert!(game.undo());
    assert_eq!(game, before);
}

#[test]
fn four_suit_last_run_requires_a_single_suit_and_wins_atomically() {
    let mut game = RuleGame::new(spider_with_profile(SpiderProfile::FourSuit), 42).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let foundations = game.spec.zones_of(ZoneRole::Foundation);
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    deck.sort_unstable_by_key(|card| card.instance);
    for card in &mut deck {
        card.face_up = true;
    }
    let ace = deck[91];
    // Six completed runs, one exposed descending heart run and one
    // exposed spade run. Their aces are still in separate piles.
    for (i, &foundation) in foundations[..6].iter().enumerate() {
        game.state.zones[foundation.index()] =
            deck[i * 13..(i + 1) * 13].iter().rev().copied().collect();
    }
    // Use the two remaining suits' genuine, distinct physical cards.
    let other_ace = deck[78];
    game.state.zones[columns[0].index()] = deck[92..104].iter().rev().copied().collect();
    game.state.zones[columns[1].index()] = vec![other_ace];
    game.state.zones[columns[2].index()] = deck[79..91].iter().rev().copied().collect();
    game.state.zones[columns[3].index()] = vec![ace];

    let play = |from: usize, to: usize| Action::Move {
        from: columns[from],
        count: 1,
        to: columns[to],
    };
    let before = game.clone();
    assert!(game.can_apply(play(1, 0)));
    game.apply(play(1, 0)).unwrap();
    assert_eq!(game.zone(columns[0]).len(), 13);
    assert!(game.zone(foundations[6]).is_empty());
    assert_eq!(game.outcome(), Outcome::Playing);
    assert!(game.undo());
    assert_eq!(game, before);

    let events = game.apply(play(1, 2)).unwrap();
    assert!(events.contains(&Event::RunCompleted {
        from: columns[2],
        to: foundations[6],
        count: 13,
    }));
    assert_eq!(game.zone(foundations[6]).len(), 13);
    assert_eq!(game.outcome(), Outcome::Playing);
    let before_win = game.clone();
    let events = game.apply(play(3, 0)).unwrap();
    assert!(events.contains(&Event::Won));
    assert_eq!(game.outcome(), Outcome::Won);
    assert!(game.legal_actions().is_empty());
    assert_eq!(
        game.zone(foundations[7]).last().unwrap().instance,
        ace.instance
    );
    assert!(game.undo());
    assert_eq!(game, before_win);
}

#[test]
fn four_suit_stock_row_that_collects_does_not_leave_ten_new_tails() {
    let mut game = RuleGame::new(spider_with_profile(SpiderProfile::FourSuit), 42).unwrap();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let foundations = game.spec.zones_of(ZoneRole::Foundation);
    let stock = game.spec.first_of(ZoneRole::Stock).unwrap();
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    deck.sort_unstable_by_key(|card| card.instance);
    for card in &mut deck {
        card.face_up = true;
    }
    for (i, &foundation) in foundations[..5].iter().enumerate() {
        game.state.zones[foundation.index()] =
            deck[i * 13..(i + 1) * 13].iter().rev().copied().collect();
    }
    game.state.zones[columns[0].index()] = deck[66..78].iter().rev().copied().collect();
    for (i, card) in deck[78..95].iter().copied().enumerate() {
        game.state.zones[columns[1 + i % 9].index()].push(card);
    }
    game.state.zones[stock.index()] = deck[95..]
        .iter()
        .copied()
        .chain([deck[65]])
        .map(|card| CardState {
            face_up: false,
            ..card
        })
        .collect();

    let before = game.clone();
    let before_heights: Vec<_> = columns.iter().map(|&id| game.zone(id).len()).collect();
    let events = game.apply(Action::DealRow).unwrap();
    assert!(game.zone(stock).is_empty());
    assert!(game.zone(columns[0]).is_empty()); // no dealt tail to animate here
    assert!(events.contains(&Event::CardsMoved {
        from: columns[0],
        to: foundations[5],
        count: 13,
    }));
    assert_eq!(
        game.zone(foundations[5]).last().unwrap().instance,
        CardInstanceId(65)
    );
    for (i, &column) in columns.iter().enumerate().skip(1) {
        assert_eq!(game.zone(column).len(), before_heights[i] + 1);
    }
    assert!(game.undo());
    assert_eq!(game, before);
}

/// Independent model of the waste: the sizes of stock draws still in it.
fn fan_model(batches: &mut Vec<usize>, action: Action, game_before: usize, game_after: usize) {
    match action {
        Action::Draw if game_after > game_before => batches.push(game_after - game_before),
        Action::Draw => batches.clear(),
        _ if game_after < game_before => {
            let mut left = game_before - game_after;
            while left > 0 {
                let top = batches.last_mut().expect("a played card has a batch");
                let taken = left.min(*top);
                *top -= taken;
                left -= taken;
                if *top == 0 {
                    batches.pop();
                }
            }
        }
        _ => {}
    }
}

#[test]
fn draw_three_fan_is_the_newest_batch_across_play_undo_redo_and_recycle() {
    use super::super::klondike::KLONDIKE_DRAW3;
    let waste_len = |g: &RuleGame| g.zone(g.spec().first_of(ZoneRole::Waste).unwrap()).len();
    let mut played_from_waste = 0;
    let mut reached_older_batch = false;
    for seed in 0..60 {
        let mut game = crate::engine::registry::lookup_str(KLONDIKE_DRAW3)
            .unwrap()
            .start(seed)
            .unwrap();
        let mut model: Vec<usize> = Vec::new();
        let mut applied = Vec::new();
        let mut past: Vec<Vec<usize>> = Vec::new();
        for step in 0..120 {
            assert_eq!(
                game.waste_fan(),
                model.last().copied().unwrap_or(0),
                "seed {seed} step {step}"
            );
            let legal = game.legal_actions();
            if legal.is_empty() {
                break;
            }
            // Prefer playing the waste top, so batches shrink and reveal older ones.
            let from_waste = legal.iter().copied().find(|a| {
                matches!(a, Action::Move { from, .. }
                    if game.spec().zones[from.index()].role == ZoneRole::Waste)
            });
            let action = if step % 11 == 7 && !past.is_empty() {
                // Undo restores the previous batches; redo brings the newer ones back.
                let current = model.clone();
                assert!(game.undo());
                let previous = past.pop().unwrap();
                assert_eq!(game.waste_fan(), previous.last().copied().unwrap_or(0));
                assert!(game.redo());
                model = current;
                past.push(previous);
                assert_eq!(game.waste_fan(), model.last().copied().unwrap_or(0));
                continue;
            } else if step % 5 == 4 || from_waste.is_none() {
                legal
                    .iter()
                    .copied()
                    .find(|a| *a == Action::Draw)
                    .unwrap_or(legal[0])
            } else {
                from_waste.unwrap()
            };
            let before = waste_len(&game);
            past.push(model.clone());
            game.apply(action).unwrap();
            applied.push(action);
            fan_model(&mut model, action, before, waste_len(&game));
            if matches!(action, Action::Move { from, .. } if game.spec().zones[from.index()].role == ZoneRole::Waste)
            {
                played_from_waste += 1;
                if model.len() >= 2 && game.waste_fan() == *model.last().unwrap() {
                    reached_older_batch = true;
                }
            }
        }
        // A saved game replays to the same fan.
        let mut replayed = crate::engine::registry::lookup_str(KLONDIKE_DRAW3)
            .unwrap()
            .start(seed)
            .unwrap();
        for &a in &applied {
            replayed.apply(a).unwrap();
        }
        assert_eq!(replayed.waste_fan(), game.waste_fan());
        assert_eq!(replayed, game);
    }
    assert!(played_from_waste > 20, "the scenario must play waste cards");
    assert!(reached_older_batch);
}

#[test]
fn vacancy_matches_the_cards_every_game_accepts_on_an_empty_pile() {
    for entry in crate::engine::registry::entries() {
        let dealt = entry.start(7).unwrap();
        // Which card may start a home also depends on the other piles.
        if dealt.spec.home_order == Some(HomeOrder::ColumnByColumn) {
            continue;
        }
        for index in 0..dealt.spec.zones.len() {
            let zone = ZoneId(index as u16);
            let mut game = dealt.clone();
            // Nothing can lie on a column that is empty.
            let mut emptied = vec![index];
            while let Some(index) = emptied.pop() {
                game.state.zones[index].clear();
                let on_top = dealt.spec.zones[index].blocked_by.iter();
                let columns = on_top
                    .map(|cover| cover.index())
                    .filter(|&cover| dealt.spec.zones[cover].role == ZoneRole::Tableau)
                    .filter(|&cover| !game.state.zones[cover].is_empty());
                emptied.extend(columns);
            }
            let role = game.spec.zones[index].role;
            let vacancy = game.vacancy(zone);
            for card in Suit::ALL
                .into_iter()
                .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
            {
                let lands = game
                    .spec
                    .rules
                    .iter()
                    .filter(|rule| rule.to == role)
                    .any(|rule| {
                        game.spec.zones_of(rule.from).into_iter().any(|from| {
                            from != zone && game.check_landing(from, card, 1, zone, rule).is_ok()
                        })
                    });
                assert_eq!(
                    vacancy.is_some_and(|v| v.accepts(card)),
                    lands,
                    "{} zone {index}: {card:?}",
                    entry.id().as_str()
                );
            }
        }
    }
}

#[test]
fn vacancy_names_the_suit_and_rank_a_home_takes() {
    let home = |id: &str, index: usize| {
        let game = crate::engine::registry::lookup_str(id)
            .unwrap()
            .start(7)
            .unwrap();
        game.vacancy(game.spec().zones_of(ZoneRole::Foundation)[index])
    };
    let known = |rank, suit| {
        Some(Vacancy {
            rank,
            or: None,
            suit,
            colour: None,
            not: &[],
        })
    };
    assert_eq!(
        home("double-yukon", 7),
        known(Some(Rank::Ace), Some(Suit::Spades))
    );
    assert_eq!(
        home("realm", 7),
        known(Some(Rank::King), Some(Suit::Spades))
    );
    assert_eq!(home("forty-thieves", 0), known(Some(Rank::Ace), None));
    assert_eq!(home("moon-ladder", 0), known(Some(Rank::King), None));
    assert_eq!(home("chessboard", 0), known(None, Some(Suit::Clubs)));
    assert_eq!(home("scorpion", 0), None);
}

#[test]
fn a_finish_is_offered_only_with_every_card_up_and_the_stock_empty() {
    let mut game = RuleGame::new(super::super::klondike::klondike(1), 0).unwrap();
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    // One column per suit, King at the bottom, so that every card can go home.
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    for (&column, suit) in columns.iter().zip(Suit::ALL) {
        for rank in Rank::ALL.into_iter().rev() {
            let card = Card { rank, suit };
            let at = deck.iter().position(|state| state.card == card).unwrap();
            game.state.zones[column.index()].push(CardState {
                face_up: true,
                ..deck.swap_remove(at)
            });
        }
    }
    let finish = crate::engine::assist::finish_plan;
    assert_eq!(finish(&game).map(|plan| plan.len()), Some(52));
    let mut hidden = game.clone();
    hidden.state.zones[columns[0].index()][0].face_up = false;
    assert_eq!(finish(&hidden), None);
    let mut stocked = game.clone();
    let stock = game.spec.first_of(ZoneRole::Stock).unwrap();
    let card = stocked.state.zones[columns[0].index()].pop().unwrap();
    stocked.state.zones[stock.index()].push(card);
    assert_eq!(finish(&stocked), None);
}

/// One run in three parts, and every other card home: each game that sweeps
/// finished runs away is played out from there, also with a card set aside.
#[test]
fn auto_finishes_every_game_that_collects_runs() {
    let mut finished = 0;
    for entry in crate::engine::registry::entries() {
        let mut game = entry.start(0).unwrap();
        // Where single cards go home too, Auto finishes as in Klondike.
        if game.spec.zones.iter().any(|zone| zone.runs_only) {
            continue;
        }
        let Some(collect) = game.spec.collect.filter(|collect| collect.len == 13) else {
            continue;
        };
        let mut deck: Vec<_> = game
            .state
            .zones
            .iter_mut()
            .flat_map(|pile| pile.drain(..))
            .map(|card| CardState {
                face_up: true,
                ..card
            })
            .collect();
        // The end of these games is the same once the jokers are set aside.
        let (jokers, ordinary) = deck.into_iter().partition(|card| card.card.is_joker());
        deck = ordinary;
        if let Some(place) = game.spec.first_of(ZoneRole::Discard) {
            game.state.zones[place.index()] = jokers;
        }
        let mut run: Vec<CardState> = Vec::new();
        let mut ranks = Rank::ALL;
        if collect.link.rank != RankStep::Ascending {
            ranks.reverse();
        }
        for rank in ranks {
            let at = deck
                .iter()
                .position(|card| {
                    card.card.rank == rank
                        && run
                            .last()
                            .is_none_or(|below| collect.link.holds(card.card, below.card))
                })
                .unwrap();
            run.push(deck.swap_remove(at));
        }
        let homes = game.spec.zones_of(ZoneRole::Foundation);
        for (home, cards) in homes.iter().zip(deck.chunks(13)) {
            game.state.zones[home.index()] = cards.to_vec();
        }
        let columns = game.spec.zones_of(ZoneRole::Tableau);
        let aside = [ZoneRole::Cell, ZoneRole::Reserve]
            .into_iter()
            .find_map(|role| game.spec.first_of(role));
        if let Some(aside) = aside {
            game.state.zones[aside.index()] = run.split_off(12);
        }
        game.state.zones[columns[2].index()] = run.split_off(9);
        game.state.zones[columns[1].index()] = run.split_off(5);
        game.state.zones[columns[0].index()] = run;
        let plan = crate::engine::assist::collection_finish_plan(&game);
        let id = entry.id().as_str();
        let steps = 2 + usize::from(aside.is_some());
        assert_eq!(plan.map(|plan| plan.len()), Some(steps), "{id}");
        finished += 1;
    }
    assert!(finished >= 30, "{finished}");
}

/// Beehive with one rank left, spread over two columns and the reserve.
#[test]
fn auto_gathers_the_last_cards_of_a_rank() {
    let mut game = crate::engine::registry::lookup_str("beehive")
        .unwrap()
        .start(0)
        .unwrap();
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .map(|card| CardState {
            face_up: true,
            ..card
        })
        .collect();
    deck.sort_by_key(|card| card.card.rank.value());
    let homes = game.spec.zones_of(ZoneRole::Foundation);
    for (home, cards) in homes.iter().zip(deck[..48].chunks(4)) {
        game.state.zones[home.index()] = cards.to_vec();
    }
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    let reserve = game.spec.first_of(ZoneRole::Reserve).unwrap();
    game.state.zones[columns[0].index()] = deck[48..50].to_vec();
    game.state.zones[columns[3].index()] = vec![deck[50]];
    game.state.zones[reserve.index()] = vec![deck[51]];
    let plan = crate::engine::assist::collection_finish_plan(&game).unwrap();
    assert_eq!(plan.len(), 2);
}

/// Four Packs with both decks of each suit in a row, two of them still in halves.
#[test]
fn auto_joins_the_last_halves_of_four_packs() {
    let entry = crate::engine::registry::lookup_str("four-packs").unwrap();
    let mut game = entry.start(0).unwrap();
    let mut deck: Vec<_> = game
        .state
        .zones
        .iter_mut()
        .flat_map(|pile| pile.drain(..))
        .collect();
    let columns = game.spec.zones_of(ZoneRole::Tableau);
    for (suit, column) in Suit::ALL.into_iter().zip(&columns) {
        let pile = &mut game.state.zones[column.index()];
        for rank in Rank::ALL.into_iter().chain(Rank::ALL) {
            let is_next = |card: &CardState| card.card == Card { suit, rank };
            let mut card = deck.swap_remove(deck.iter().position(is_next).unwrap());
            card.face_up = true;
            pile.push(card);
        }
    }
    for (suit, half) in [(0, 13), (1, 5)] {
        let rest = game.state.zones[columns[suit].index()].split_off(half);
        game.state.zones[columns[suit + 6].index()] = rest;
    }
    let plan = crate::engine::assist::collection_finish_plan(&game).unwrap();
    assert_eq!(plan.len(), 2);
}
