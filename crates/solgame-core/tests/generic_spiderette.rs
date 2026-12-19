use std::collections::BTreeSet;

use solgame_core::engine::{
    spider::{spiderette, SpideretteSuits},
    Action, Game as _, IllegalMove, RuleGame, ZoneRole,
};
use solgame_core::{Rank, Suit};

#[test]
fn one_two_and_four_suits_share_the_configured_one_deck_board() {
    for (profile, expected) in [
        (SpideretteSuits::One, [0, 0, 0, 4]),
        (SpideretteSuits::Two, [0, 0, 2, 2]),
        (SpideretteSuits::Four, [1, 1, 1, 1]),
    ] {
        let game = RuleGame::new(spiderette(profile), 5).unwrap();
        let spec = game.spec();
        let columns = spec.zones_of(ZoneRole::Tableau);
        assert_eq!(columns.len(), 7);
        assert_eq!(spec.zones_of(ZoneRole::Foundation).len(), 4);
        for (i, &zone) in columns.iter().enumerate() {
            assert_eq!(game.zone(zone).len(), i + 1);
            assert!(game.zone(zone)[..i].iter().all(|card| !card.face_up));
            assert!(game.zone(zone)[i].face_up);
        }
        let stock = spec.first_of(ZoneRole::Stock).unwrap();
        assert_eq!(game.zone(stock).len(), 24);
        assert!(game.zone(stock).iter().all(|card| !card.face_up));
        let cards: Vec<_> = columns
            .iter()
            .chain([&stock])
            .flat_map(|&z| game.zone(z))
            .collect();
        assert_eq!(cards.len(), 52);
        assert_eq!(
            cards
                .iter()
                .map(|card| card.instance.0)
                .collect::<BTreeSet<_>>(),
            (0..52).collect()
        );
        for (suit, copies) in Suit::ALL.into_iter().zip(expected) {
            for rank in Rank::ALL {
                assert_eq!(
                    cards
                        .iter()
                        .filter(|v| v.card.suit == suit && v.card.rank == rank)
                        .count(),
                    copies
                );
            }
        }
        assert!(game.can_apply(Action::DealRow));
    }
}

#[test]
fn spiderette_seeded_replay_blocks_gaps_and_deals_short_leftmost_row_then_rewinds() {
    let mut game = RuleGame::new(spiderette(SpideretteSuits::Four), 5).unwrap();
    let start = game.clone();
    let columns = game.spec().zones_of(ZoneRole::Tableau);
    let stock = game.spec().first_of(ZoneRole::Stock).unwrap();
    let fixture: Vec<Vec<usize>> = include_str!("fixtures/spiderette-seed-5.instances")
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect();
    for (&zone, ids) in columns.iter().zip(&fixture) {
        assert_eq!(
            game.zone(zone)
                .iter()
                .map(|c| c.instance.0)
                .collect::<Vec<_>>(),
            *ids
        );
    }
    assert_eq!(
        game.zone(stock)
            .iter()
            .rev()
            .map(|c| c.instance.0)
            .collect::<Vec<_>>(),
        fixture[7]
    );
    let play = |from: usize, to: usize, count| Action::Move {
        from: columns[from],
        to: columns[to],
        count,
    };
    assert!(game.can_lift(columns[0], 1));
    assert!(!game.can_lift(columns[4], 2)); // Only its top card is face up.
    game.apply(play(0, 4, 1)).unwrap(); // J♣ on Q♦ is a legal rank build.
    assert!(!game.can_lift(columns[4], 2)); // That mixed pair is not movable.
    assert_eq!(
        game.apply(Action::DealRow),
        Err(IllegalMove::BlockedByEmptyZone)
    );
    game.apply(play(4, 0, 1)).unwrap();
    let mut offset = 0;
    for width in [7, 7, 7, 3] {
        let before: Vec<_> = columns.iter().map(|&z| game.zone(z).to_vec()).collect();
        game.apply(Action::DealRow).unwrap();
        for (col, &zone) in columns.iter().enumerate() {
            let cards = game.zone(zone);
            if col < width {
                assert_eq!(cards.len(), before[col].len() + 1);
                assert_eq!(cards[..before[col].len()], before[col]);
                assert_eq!(cards.last().unwrap().instance.0, fixture[7][offset + col]);
                assert!(cards.last().unwrap().face_up);
            } else {
                assert_eq!(cards, before[col]);
            }
        }
        offset += width;
        assert_eq!(game.zone(stock).len(), 24 - offset);
        let all: BTreeSet<_> = game
            .view()
            .zones
            .iter()
            .flat_map(|z| z.cards.iter())
            .map(|card| card.instance.0)
            .collect();
        assert_eq!(all, (0..52).collect());
    }
    assert_eq!(game.apply(Action::DealRow), Err(IllegalMove::Empty));
    for _ in 0..6 {
        assert!(game.undo());
    }
    assert!(!game.undo());
    assert_eq!(game, start);
}
