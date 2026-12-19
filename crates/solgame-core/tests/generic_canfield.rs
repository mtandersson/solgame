use solgame_core::engine::{canfield::canfield, Action, Game as _, RuleGame, ZoneRole};
use solgame_core::{Card, Rank, Suit};

fn game(seed: u64) -> RuleGame {
    RuleGame::new(canfield(), seed).unwrap()
}

#[test]
fn deals_reserve_base_card_four_columns_and_a_stock() {
    for seed in 0..20 {
        let g = game(seed);
        let s = g.spec();
        let reserve = s.first_of(ZoneRole::Reserve).unwrap();
        assert_eq!(g.zone(reserve).len(), 13);
        assert!(g.zone(reserve).last().unwrap().face_up);
        assert!(g.zone(reserve)[..12].iter().all(|c| !c.face_up));
        let foundations = s.zones_of(ZoneRole::Foundation);
        assert_eq!(g.zone(foundations[0]).len(), 1);
        assert!(foundations[1..].iter().all(|&f| g.zone(f).is_empty()));
        for t in s.zones_of(ZoneRole::Tableau) {
            assert_eq!(g.zone(t).len(), 1);
            assert!(g.zone(t)[0].face_up);
        }
        assert_eq!(g.zone(s.first_of(ZoneRole::Stock).unwrap()).len(), 34);
    }
}

#[test]
fn builds_wrap_around_the_king_and_ace() {
    use solgame_core::engine::{ColourRule, Link, RankStep, SuitRule};
    let down = Link {
        rank: RankStep::DescendingWrap,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let c = |suit, rank| Card { suit, rank };
    assert!(down.holds(c(Suit::Spades, Rank::King), c(Suit::Hearts, Rank::Ace)));
    assert!(down.holds(c(Suit::Spades, Rank::Five), c(Suit::Hearts, Rank::Six)));
    assert!(!down.holds(c(Suit::Spades, Rank::Ace), c(Suit::Hearts, Rank::King)));
    let up = Link {
        rank: RankStep::AscendingWrap,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    assert!(up.holds(c(Suit::Hearts, Rank::Ace), c(Suit::Hearts, Rank::King)));
    assert!(!up.holds(c(Suit::Hearts, Rank::King), c(Suit::Hearts, Rank::Ace)));
}

#[test]
fn only_the_base_rank_starts_a_foundation_and_columns_refill_from_the_reserve() {
    for seed in 0..40 {
        let mut g = game(seed);
        let s = g.spec().clone();
        let base = g.zone(s.first_of(ZoneRole::Foundation).unwrap())[0]
            .card
            .rank;
        let foundations = s.zones_of(ZoneRole::Foundation);
        let tableau = s.zones_of(ZoneRole::Tableau);
        let reserve = s.first_of(ZoneRole::Reserve).unwrap();
        for _ in 0..80 {
            // Never start an empty foundation on anything but the base rank.
            for a in g.legal_actions() {
                if let Action::Move { from, to, .. } = a {
                    if foundations[1..].contains(&to) && g.zone(to).is_empty() {
                        assert_eq!(g.zone(from).last().unwrap().card.rank, base);
                    }
                }
            }
            let before = g.zone(reserve).len();
            let Some(a) = g
                .legal_actions()
                .into_iter()
                .rev()
                .find(|a| *a != Action::Draw)
            else {
                break;
            };
            g.apply(a).unwrap();
            // A column is never left empty while the reserve has cards.
            if g.zone(reserve).len() + 1 >= before && !g.zone(reserve).is_empty() {
                assert!(tableau.iter().all(|&t| !g.zone(t).is_empty()));
            }
            let total: usize = (0..s.zones.len())
                .map(|i| g.zone(solgame_core::engine::ZoneId(i as u16)).len())
                .sum();
            assert_eq!(total, 52);
        }
        while g.undo() {}
        assert_eq!(g, game(seed));
    }
}
