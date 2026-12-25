//! Two-deck games with foundations in steps, foundations that wait for each other and
//! packs without foundations: which moves they allow while they are played.

mod shared;

use shared::table::{count, legal, piles, single_moves, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, RuleGame, ZoneRole};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

const COLUMN: (&str, ZoneRole) = ("column", Tableau);
const WASTE: (&str, ZoneRole) = ("waste", Waste);
const HOME: (&str, ZoneRole) = ("home", Foundation);
const RESERVE: (&str, ZoneRole) = ("reserve", Reserve);

/// Whether `card` has the rank after `under`, with the Ace after the King.
fn follows(card: Face, under: Face) -> bool {
    card.0 == under.0 % 13 + 1
}

fn beside(card: Face, under: Face) -> bool {
    card.0.abs_diff(under.0) == 1
}

#[test]
fn each_of_eight_foundations_counts_in_its_own_step() {
    for id in ["imaginary-thirteen", "senior-wrangler"] {
        let mut most = 0;
        for seed in 1..=20 {
            walk(id, seed, 500, |_, _, after| {
                let fits = |from: Place, card: Face, to: Place, pile: &[Face]| match to.0 {
                    "home" => {
                        let place = (to.1 + 1) * (pile.len() + 1);
                        pile.len() < 13 && usize::from(card.0) == (place - 1) % 13 + 1
                    }
                    _ => from.0 == "waste",
                };
                let ours = single_moves(after, &[COLUMN, WASTE], &[COLUMN, HOME], fits);
                assert_eq!(legal(after), ours, "{id} {seed}");
                most = most.max(count(after, Foundation));
            });
        }
        assert!(most > 30, "{id} {most}");
    }
}

#[test]
fn a_redeal_spreads_one_column_after_the_other() {
    for id in ["senior-wrangler", "primrose"] {
        let mut last = 0;
        for seed in 1..=20 {
            let mut redeals = 0;
            walk(id, seed, 500, |before, action, after| {
                if action != Action::Redeal {
                    return;
                }
                let mut columns = piles(before, Tableau);
                let taken = std::mem::take(&mut columns[redeals]);
                for (at, card) in taken.into_iter().enumerate() {
                    columns[(redeals + at) % 8].push(card);
                }
                assert_eq!(piles(after, Tableau), columns, "{id} {seed}");
                redeals += 1;
            });
            last = last.max(redeals);
        }
        assert_eq!(last, 8, "{id}");
    }
}

#[test]
fn devils_foundations_open_one_by_one_and_end_with_their_own_card() {
    let mut ended = 0;
    for seed in 1..=20 {
        walk("devils-solitaire", seed, 500, |_, _, after| {
            let homes = piles(after, Foundation);
            let markers = piles(after, Reserve);
            let open = homes.iter().position(|home| home.len() < 13);
            let fits = |from: Place, card: Face, to: Place, pile: &[Face]| {
                let marker = |at: usize| markers[at][0];
                Some(to.1) == open
                    && match pile {
                        [] => from.0 != "reserve" && follows(card, marker(to.1)),
                        [.., top] if pile.len() < 12 => from.0 != "reserve" && follows(card, *top),
                        _ => from == ("reserve", to.1),
                    }
            };
            let ours = single_moves(after, &[COLUMN, WASTE, RESERVE], &[HOME], fits);
            assert_eq!(legal(after), ours, "{seed}");
            let gaps = piles(after, Tableau).iter().any(Vec::is_empty);
            assert!(!gaps || count(after, Stock) + count(after, Waste) == 0);
            ended += homes.iter().filter(|home| home.len() == 13).count();
        });
    }
    assert!(ended > 0);
}

#[test]
fn rittenhouse_columns_play_to_the_foundation_above_them() {
    let next = |home: usize, pile: &[Face]| match home {
        0..4 => pile.len() as u8 + 1,
        _ => 13 - pile.len() as u8,
    };
    let above = |column: usize, home: usize| match column {
        4 => true,
        0..4 => column == home,
        _ => column == home + 1,
    };
    let mut sent = 0;
    for seed in 1..=20 {
        sent += count(&start("rittenhouse", seed), Foundation);
        walk("rittenhouse", seed, 300, |_, _, after| {
            let fits = |from: Place, card: Face, to: Place, pile: &[Face]| match to.0 {
                "home" => pile.len() < 13 && above(from.1, to.1) && card.0 == next(to.1, pile),
                _ => pile.last().is_none_or(|&top| beside(card, top)),
            };
            let ours = single_moves(after, &[COLUMN], &[COLUMN, HOME], fits);
            assert_eq!(legal(after), ours, "{seed}");
        });
    }
    assert!(sent > 100, "{sent}");
}

#[test]
fn dutch_foundations_turn_round_at_any_card() {
    let mut turned = 0;
    for seed in 1..=10 {
        walk("dutch-solitaire", seed, 500, |_, _, after| {
            let fits = |_: Place, card: Face, to: Place, pile: &[Face]| match (to.0, pile.last()) {
                ("home", Some(&top)) => follows(card, top) || follows(top, card),
                (_, Some(&top)) => beside(card, top),
                (_, None) => true,
            };
            let ours = single_moves(after, &[COLUMN, WASTE], &[COLUMN, HOME], fits);
            assert_eq!(legal(after), ours, "{seed}");
            for home in piles(after, Foundation) {
                turned += home.windows(3).filter(|w| w[0].0 == w[2].0).count();
            }
        });
    }
    assert!(turned > 0);
}

#[test]
fn the_plot_fills_its_first_foundation_before_the_others() {
    let (mut gaps, mut later) = (0, 0);
    for seed in 1..=15 {
        walk("the-plot", seed, 500, |_, _, after| {
            let homes = piles(after, Foundation);
            let base = homes[0][0].0;
            let full = homes[0].len() == 13;
            let fits = |from: Place, card: Face, to: Place, pile: &[Face]| match (to.0, pile) {
                ("home", []) => full && card.0 == base,
                ("home", [.., top]) => pile.len() < 13 && follows(card, *top),
                _ if from.0 == "reserve" => false,
                (_, []) => from.0 == "waste" && (full || card.0 == base),
                (_, [.., top]) => follows(*top, card),
            };
            let ours = single_moves(after, &[COLUMN, WASTE, RESERVE], &[COLUMN, HOME], fits);
            assert_eq!(legal(after), ours, "{seed}");
            gaps += piles(after, Tableau)
                .iter()
                .filter(|c| c.is_empty())
                .count();
            later += homes[1..].concat().len();
        });
    }
    assert!(gaps > 0 && later > 0, "{gaps} {later}");
}

#[test]
fn packs_grow_upwards_by_their_own_rules() {
    for id in [
        "german-patience",
        "bavarian-patience",
        "eight-packs",
        "four-packs",
    ] {
        let (mut built, mut whole) = (0, 0);
        for seed in 1..=6 {
            walk(id, seed, 500, |_, _, after| {
                let columns = piles(after, Tableau);
                for (from, cards, to) in legal(after) {
                    let source = if from.0 == "waste" {
                        &piles(after, Waste)[0]
                    } else {
                        &columns[from.1]
                    };
                    let base = source[source.len() - cards];
                    let last = columns[to.1].last();
                    assert!(last.is_none_or(|&top| follows(base, top)), "{id}");
                    assert!(cards == 1 || id.ends_with("packs"), "{id}");
                    if id.ends_with("packs") {
                        assert!(last.is_none_or(|top| base.1 == top.1), "{id}");
                        assert!(id == "four-packs" || last.is_none() || base.0 > 1);
                    }
                    if id == "four-packs" && from.0 == "column" {
                        assert_eq!(cards, source.len());
                        whole += cards / 2;
                    }
                }
                if id.ends_with("patience") {
                    assert!(columns.iter().all(|column| column.len() <= 13));
                }
                built += columns.iter().filter(|column| column.len() > 2).count();
            });
        }
        assert!(built > 0, "{id}");
        assert!(whole > 0 || id != "four-packs");
    }
}

#[test]
fn amphibian_deals_four_cards_when_the_last_four_are_played() {
    let mut hands = 0;
    for seed in 1..=10 {
        walk("amphibian", seed, 300, |before, _, after| {
            let (old, new) = (count(before, Reserve), count(after, Reserve));
            let from_heap = old == new && count(after, Tableau) < count(before, Tableau);
            let next_hand = (old, new) == (1, 4) || count(after, Stock) == 0;
            assert!(new + 1 == old || from_heap || next_hand);
            hands += usize::from(new > old);
            assert!(legal(after)
                .iter()
                .all(|(from, _, to)| from.0 == "reserve" || to.0 == "home"));
        });
    }
    assert!(hands > 100, "{hands}");
}

/// Cards at home, cards in order, and cards that lie on lower ones.
fn worth(game: &RuleGame) -> i64 {
    let columns = piles(game, Tableau);
    let mut sum = 20 * count(game, Foundation) as i64;
    for pile in &columns {
        let mut low = 14;
        for card in pile {
            sum -= 6 * i64::from(card.0 > low);
            low = low.min(card.0);
        }
        let pairs = pile.windows(2).filter(|two| follows(two[0], two[1]));
        sum += 4 * pairs.count() as i64;
    }
    let gaps = columns.iter().filter(|column| column.is_empty()).count();
    sum + 4 * gaps as i64 - 4 * count(game, Waste) as i64
}

#[test]
fn games_are_won_by_a_search() {
    for (id, seed, width) in [
        ("imaginary-thirteen", 6, 5),
        ("senior-wrangler", 7, 5),
        ("primrose", 3, 5),
        ("devils-solitaire", 6, 5),
        ("double-line", 5, 5),
        ("amphibian", 2, 5),
        ("fanny", 6, 5),
        ("numerica-two-decks", 7, 5),
        ("double-acquaintance", 1, 5),
        ("the-plot", 13, 20),
        ("rittenhouse", 4, 20),
        ("dutch-solitaire", 19, 20),
    ] {
        let won = first_win(start(id, seed), 900, width, worth);
        assert!(won.is_some(), "{id}");
    }
}
