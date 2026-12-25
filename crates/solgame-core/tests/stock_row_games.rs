//! Relatives of Gypsy and a few games with halves or packs of their own, against those
//! rules written again.

mod shared;

use shared::table::{count, legal, piles, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::dead_end::{DeadEndSearch, Verdict};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Discard, Foundation, Reserve, Stock, Tableau, Waste};

/// Clubs are 0, diamonds 1, hearts 2 and spades 3.
fn red(card: Face) -> bool {
    card.1 == 1 || card.1 == 2
}

/// Whether the second card may lie on the first.
type Builds = fn(Face, Face) -> bool;

fn alternating(top: Face, card: Face) -> bool {
    card.0 + 1 == top.0 && red(top) != red(card)
}

fn rising(top: Face, card: Face) -> bool {
    alternating(card, top)
}

fn suited(top: Face, card: Face) -> bool {
    card.0 + 1 == top.0 && top.1 == card.1
}

/// A King goes on an Ace.
fn round(top: Face, card: Face) -> bool {
    card.0 % 13 + 1 == top.0 && red(top) != red(card)
}

fn suited_round(top: Face, card: Face) -> bool {
    card.0 % 13 + 1 == top.0 && top.1 == card.1
}

fn anything(_: Face, _: Face) -> bool {
    true
}

#[derive(Clone, Copy)]
struct Written {
    id: &'static str,
    builds: Builds,
    /// Which cards lie on each other when they move together. `None`: one at a time.
    carries: Option<Builds>,
    /// An empty column takes every card, and not only a King.
    any_fills: bool,
    /// Cards come back from the foundations.
    back: bool,
}

const GYPSY: Written = Written {
    id: "",
    builds: alternating,
    carries: Some(alternating),
    any_fills: true,
    back: true,
};

const WRITTEN: [Written; 13] = [
    Written {
        id: "cone",
        builds: round,
        carries: Some(round),
        ..GYPSY
    },
    Written {
        id: "flamenco",
        ..GYPSY
    },
    Written {
        id: "churchill",
        any_fills: false,
        back: false,
        ..GYPSY
    },
    Written {
        id: "pitt-the-younger",
        any_fills: false,
        back: false,
        ..GYPSY
    },
    Written {
        id: "leprechaun",
        ..GYPSY
    },
    Written {
        id: "surprise",
        any_fills: false,
        ..GYPSY
    },
    Written {
        id: "trapdoor",
        ..GYPSY
    },
    Written {
        id: "die-koenigsbergerin",
        back: false,
        ..GYPSY
    },
    Written {
        id: "phantom-blockade",
        any_fills: false,
        ..GYPSY
    },
    Written {
        id: "bim-bom",
        builds: suited,
        carries: Some(anything),
        ..GYPSY
    },
    Written {
        id: "sanibel",
        carries: Some(anything),
        back: false,
        ..GYPSY
    },
    Written {
        id: "cringle",
        ..GYPSY
    },
    Written {
        id: "double-fives",
        builds: suited_round,
        carries: None,
        back: false,
        ..GYPSY
    },
];

/// What the foundation at this place takes next: its suit, if settled, and the rank.
fn next_home(written: &Written, homes: &[Vec<Face>], at: usize) -> Option<(Option<usize>, u8)> {
    let home = &homes[at];
    let halves = matches!(written.id, "flamenco" | "cringle");
    let falls = halves && at >= 4;
    let suit = match written.id {
        "cone" => Some(at),
        "flamenco" | "cringle" => Some(at % 4),
        "leprechaun" | "double-fives" => Some(at / 2),
        _ => None,
    };
    let most = if written.id == "cone" { 26 } else { 13 };
    if home.len() == most {
        return None;
    }
    let first = if written.id == "double-fives" {
        homes
            .iter()
            .find_map(|home| home.first())
            .map_or(0, |c| c.0)
    } else if falls {
        13
    } else {
        1
    };
    let rank = match home.last() {
        None => first,
        Some(top) if falls => top.0 - 1,
        Some(top) => top.0 % 13 + 1,
    };
    let suit = home.last().map(|top| top.1).or(suit);
    Some((suit, rank))
}

/// The open cards at the end of every pile of this kind.
fn open_ends(game: &RuleGame, role: ZoneRole) -> Vec<Vec<Face>> {
    let zones = game.spec().zones_of(role).into_iter();
    let ends = zones.zip(piles(game, role)).map(|(zone, faces)| {
        let cards = game.zone(zone).iter().rev();
        let open = cards.take_while(|card| card.face_up).count();
        faces[faces.len() - open..].to_vec()
    });
    ends.collect()
}

fn expected(game: &RuleGame, written: &Written) -> BTreeSet<(Place, usize, Place)> {
    let columns = piles(game, Tableau);
    let homes = piles(game, Foundation);
    // In Cringle the four columns on the right are built up.
    let rises = |column: usize| written.id == "cringle" && column >= 4;
    let way = |column: usize, link: Builds| if rises(column) { rising } else { link };
    let mut moves = BTreeSet::new();
    let sources = [
        ("column", Tableau),
        ("waste", Waste),
        ("reserve", Reserve),
        ("cell", Cell),
        ("home", Foundation),
    ];
    for (name, role) in sources {
        if role == Foundation && !written.back {
            continue;
        }
        for (at, end) in open_ends(game, role).into_iter().enumerate() {
            let from = (name, at);
            for size in 1..=end.len() {
                let run = &end[end.len() - size..];
                let Some(holds) = written.carries.filter(|_| role == Tableau) else {
                    if size > 1 {
                        break;
                    }
                    single_card(written, &columns, &homes, from, run[0], &mut moves);
                    continue;
                };
                if !run.windows(2).all(|two| way(at, holds)(two[0], two[1])) {
                    continue;
                }
                for (spot, column) in columns.iter().enumerate() {
                    let fits = match column.last() {
                        Some(&top) => way(spot, written.builds)(top, run[0]),
                        None => written.any_fills || run[0].0 == 13,
                    };
                    let same_way = size == 1 || rises(at) == rises(spot);
                    if at != spot && fits && same_way {
                        moves.insert((from, size, ("column", spot)));
                    }
                }
                if size == 1 {
                    go_home(written, &homes, from, run[0], &mut moves);
                    let pocket = piles(game, Cell);
                    let room = pocket.first().is_some_and(|cards| cards.len() < 3);
                    if room && count(game, Stock) == 0 {
                        moves.insert((from, 1, ("cell", 0)));
                    }
                }
            }
        }
    }
    moves
}

fn go_home(
    written: &Written,
    homes: &[Vec<Face>],
    from: Place,
    card: Face,
    moves: &mut BTreeSet<(Place, usize, Place)>,
) {
    for spot in 0..homes.len() {
        let Some((suit, rank)) = next_home(written, homes, spot) else {
            continue;
        };
        if suit.is_none_or(|suit| suit == card.1) && (rank == 0 || rank == card.0) {
            moves.insert((from, 1, ("home", spot)));
        }
    }
}

/// The places for a card that is not taken from a run.
fn single_card(
    written: &Written,
    columns: &[Vec<Face>],
    homes: &[Vec<Face>],
    from: Place,
    card: Face,
    moves: &mut BTreeSet<(Place, usize, Place)>,
) {
    let devil = from.0 == "reserve" && matches!(written.id, "churchill" | "pitt-the-younger");
    for (spot, column) in columns.iter().enumerate() {
        let link = if written.id == "cringle" && spot >= 4 {
            rising
        } else {
            written.builds
        };
        let fits = match column.last() {
            Some(&top) => link(top, card),
            None => written.any_fills || card.0 == 13,
        };
        if fits && !devil && from != ("column", spot) {
            moves.insert((from, 1, ("column", spot)));
        }
    }
    if from.0 != "home" {
        go_home(written, homes, from, card, moves);
    }
}

#[test]
fn every_move_follows_the_rules() {
    for written in &WRITTEN {
        let mut runs = 0;
        for seed in 1..=8 {
            walk(written.id, seed, 250, |before, _, _| {
                let expected = expected(before, written);
                runs += expected.iter().filter(|(_, size, _)| *size > 1).count();
                assert_eq!(legal(before), expected, "{} {seed}", written.id);
            });
        }
        assert_eq!(runs > 0, written.carries.is_some(), "{}", written.id);
    }
}

/// How many cards the columns hold, how many of each are open, and how many cards lie
/// in the stock, the foundations and the reserves.
#[test]
fn games_open_as_written() {
    let pyramid = vec![1, 2, 3, 4, 5, 5, 4, 3, 2, 1];
    for (id, columns, open, stock, homes, reserves) in [
        ("cone", vec![1, 2, 3, 4, 3, 2, 1], 4, 88, 0, vec![0; 4]),
        ("flamenco", vec![3; 8], 3, 72, 8, vec![]),
        ("churchill", pyramid.clone(), 1, 68, 0, vec![6]),
        ("pitt-the-younger", pyramid, 1, 63, 0, vec![11]),
        ("leprechaun", vec![3; 8], 1, 48, 0, vec![4; 8]),
        (
            "surprise",
            vec![1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1],
            1,
            68,
            0,
            vec![],
        ),
        ("trapdoor", vec![3; 8], 1, 72, 0, vec![1; 8]),
        ("phantom-blockade", vec![3; 13], 3, 65, 0, vec![]),
        ("bim-bom", vec![5; 8], 5, 64, 0, vec![]),
        ("sanibel", vec![10; 10], 7, 4, 0, vec![]),
        ("cringle", vec![5; 8], 5, 64, 0, vec![]),
        ("double-fives", vec![5; 10], 5, 52, 0, vec![1; 2]),
    ] {
        let game = start(id, 3);
        let heights = |role| -> Vec<_> { piles(&game, role).iter().map(Vec::len).collect() };
        assert_eq!(heights(Tableau), columns, "{id}");
        let ends: Vec<_> = open_ends(&game, Tableau).iter().map(Vec::len).collect();
        let shown: Vec<_> = columns.iter().map(|&all| all.min(open)).collect();
        assert_eq!(ends, shown, "{id}");
        assert_eq!(heights(Reserve), reserves, "{id}");
        assert_eq!(
            (count(&game, Stock), count(&game, Foundation)),
            (stock, homes),
            "{id}"
        );
    }
}

/// Look at every row that is dealt in a few games: the cards that lay in the stock,
/// the next one first, and the piles before and after.
fn rows(id: &str, mut look: impl FnMut(&RuleGame, &[Face], &RuleGame)) -> usize {
    let mut dealt = 0;
    for seed in 1..=12 {
        walk(id, seed, 400, |before, action, after| {
            if action == Action::DealRow {
                look(before, &stock(before), after);
                dealt += 1;
            }
        });
    }
    dealt
}

/// Put the next cards on these columns.
fn add(columns: &mut [Vec<Face>], cards: impl IntoIterator<Item = Face>) {
    for (column, card) in columns.iter_mut().zip(cards) {
        column.push(card);
    }
}

#[test]
fn cone_needs_full_columns_and_puts_the_last_four_cards_beside_them() {
    let mut last = 0;
    let dealt = rows("cone", |before, cards, after| {
        if cards.len() == 4 {
            last += 1;
            let beside: Vec<_> = cards.iter().map(|&card| vec![card]).collect();
            assert_eq!(piles(after, Reserve), beside);
            assert_eq!(piles(after, Tableau), piles(before, Tableau));
            return;
        }
        let mut columns = piles(before, Tableau);
        assert!(columns.iter().all(|column| !column.is_empty()));
        add(&mut columns, cards.iter().copied());
        assert_eq!(piles(after, Tableau), columns);
    });
    assert!(last > 0 && dealt > last);
    let mut waits = 0;
    for seed in 1..=60 {
        walk("cone", seed, 60, |game, _, _| {
            let gap = piles(game, Tableau).iter().any(Vec::is_empty);
            if gap && count(game, Stock) > 4 {
                waits += 1;
                assert!(!game.can_apply(Action::DealRow));
            }
        });
    }
    assert!(waits > 0);
}

#[test]
fn churchill_deals_past_the_runs_from_a_king() {
    let mut skipped = 0;
    for id in ["churchill", "pitt-the-younger"] {
        rows(id, |before, cards, after| {
            let ends_in_king_run = |column: &Vec<Face>| {
                let mut cards = column.iter().rev();
                let Some(mut card) = cards.next() else {
                    return false;
                };
                for next in cards {
                    if !alternating(*next, *card) {
                        break;
                    }
                    card = next;
                }
                card.0 == 13
            };
            let mut columns = open_ends(before, Tableau);
            let mut full = piles(before, Tableau);
            let mut cards = cards.iter();
            for (column, open) in full.iter_mut().zip(&mut columns) {
                if ends_in_king_run(open) {
                    skipped += 1;
                } else {
                    column.extend(cards.next());
                }
            }
            assert_eq!(piles(after, Tableau), full, "{id}");
        });
    }
    assert!(skipped > 0);
}

#[test]
fn each_pot_opens_with_its_own_foundation() {
    let (mut opened, mut closed) = (0, 0);
    for seed in 1..=8 {
        let mut started = [false; 8];
        walk("leprechaun", seed, 400, |_, _, after| {
            let homes = piles(after, Foundation);
            let open = open_ends(after, Reserve);
            for (at, pot) in piles(after, Reserve).iter().enumerate() {
                started[at] |= !homes[at].is_empty();
                if homes[at].is_empty() && !started[at] {
                    closed += 1;
                    assert_eq!((pot.len(), open[at].len()), (4, 0));
                } else if !homes[at].is_empty() {
                    opened += 1;
                    assert_eq!(open[at].len(), pot.len().min(1));
                }
            }
        });
    }
    assert!(opened > 0 && closed > 0);
}

#[test]
fn a_row_in_trapdoor_drops_the_one_before_it() {
    let dealt = rows("trapdoor", |before, cards, after| {
        let mut columns = piles(before, Tableau);
        for (column, waiting) in columns.iter_mut().zip(piles(before, Reserve)) {
            column.extend(waiting);
        }
        assert_eq!(piles(after, Tableau), columns);
        let next: Vec<_> = cards[..8].iter().map(|&card| vec![card]).collect();
        assert_eq!(piles(after, Reserve), next);
    });
    assert!(dealt > 20, "{dealt}");
}

/// A card in a reserve is not stuck for good, since the next row drops it. In these
/// deals, found among nine thousand, it was the only way on.
#[test]
fn no_row_in_trapdoor_saves_a_deal_that_was_called_lost() {
    let lost = |game: &RuleGame| DeadEndSearch::new(game).step() == Some(Verdict::Dead);
    let mut dealt = 0;
    for seed in [2109, 3627, 4833, 8896] {
        let mut game = start("trapdoor", seed);
        let mut random = seed;
        for _ in 0..150 {
            random = random
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let moves = game.legal_actions();
            let at = (random >> 33) as usize % (moves.len() + 1);
            if at < moves.len() && moves[at] != Action::DealRow {
                game.apply(moves[at]).unwrap();
            } else if count(&game, Stock) > 0 {
                let before = count(&game, Stock) <= 16 && lost(&game);
                game.apply(Action::DealRow).unwrap();
                dealt += 1;
                assert!(!before || lost(&game), "{seed}");
            }
        }
    }
    assert!(dealt > 8);
}

#[test]
fn aces_never_stay_on_the_columns_of_the_koenigsbergerin() {
    let mut aces = 0;
    for seed in 1..=20 {
        let game = start("die-koenigsbergerin", seed);
        let columns = piles(&game, Tableau);
        assert!(columns.iter().all(|column| column.len() == 3));
        assert!(columns.concat().iter().all(|card| card.0 != 1));
        assert_eq!(count(&game, Stock) + count(&game, Foundation), 80);
    }
    rows("die-koenigsbergerin", |before, cards, after| {
        let mut columns = piles(before, Tableau);
        let mut cards = cards.iter().copied();
        for column in &mut columns {
            let next = cards.by_ref().find(|card| {
                aces += usize::from(card.0 == 1);
                card.0 != 1
            });
            column.extend(next);
        }
        assert_eq!(piles(after, Tableau), columns);
    });
    assert!(aces > 0);
}

#[test]
fn double_fives_deals_one_pack_after_the_other() {
    let mut seen = [0; 3];
    for seed in 1..=6 {
        let game = start("double-fives", seed);
        for pack in [
            piles(&game, Stock).concat(),
            [piles(&game, Tableau), piles(&game, Reserve)]
                .concat()
                .concat(),
        ] {
            assert_eq!(pack.iter().collect::<BTreeSet<_>>().len(), 52);
        }
        assert!(!game.can_apply(Action::DealRow));
        walk("double-fives", seed, 600, |before, action, after| {
            if count(before, Foundation) == 0 || action != Action::DealRow {
                assert!(action != Action::DealRow);
                return;
            }
            let round = before.redeals_used();
            let cards = stock(before);
            let wastes = piles(before, Waste);
            let mut aside = piles(before, Discard).concat();
            if round == 0 {
                aside.extend(wastes.concat());
            }
            if cards.is_empty() {
                seen[0] += 1;
                assert_eq!((round, after.redeals_used()), (0, 1));
                assert_eq!(stock(after), aside);
                assert_eq!(count(after, Waste) + count(after, Discard), 0);
            } else if round == 0 {
                seen[1] += 1;
                let next: Vec<_> = (0..5).map(|i| cards.get(i).copied()).collect();
                let next: Vec<Vec<_>> = next.iter().map(|c| c.iter().copied().collect()).collect();
                assert_eq!(piles(after, Waste), next);
                assert_eq!(piles(after, Discard).concat(), aside);
            } else {
                seen[2] += 1;
                let mut wastes = wastes;
                wastes[0].push(cards[0]);
                assert_eq!(piles(after, Waste), wastes);
            }
        });
    }
    assert!(seen.iter().all(|&times| times > 0), "{seen:?}");
}

/// Cards at home count most, then ordered pairs, open cards and gaps.
fn worth(game: &RuleGame) -> i64 {
    let id = game.spec().id.as_str();
    let written = WRITTEN.iter().find(|written| written.id == id).unwrap();
    let mut points = 60 * count(game, Foundation) as i64 + 5 * count(game, Stock) as i64;
    for (zone, column) in game.spec().zones_of(Tableau).into_iter().enumerate() {
        let cards = game.zone(column);
        let faces = &piles(game, Tableau)[zone];
        let link = if id == "cringle" && zone >= 4 {
            rising
        } else {
            written.builds
        };
        points -= 15 * cards.iter().filter(|card| !card.face_up).count() as i64;
        points += 8 * faces.windows(2).filter(|two| link(two[0], two[1])).count() as i64;
        points += 20 * i64::from(cards.is_empty());
    }
    points
}

#[test]
fn games_are_won_by_a_search() {
    for (id, seed) in [
        ("flamenco", 3),
        ("die-koenigsbergerin", 54),
        ("double-fives", 1),
    ] {
        assert!(first_win(start(id, seed), 900, 30, worth).is_some(), "{id}");
    }
}
