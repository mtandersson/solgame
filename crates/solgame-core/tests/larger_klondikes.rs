//! Klondike and its relatives with two decks or more, against those rules written
//! again.

mod shared;

use shared::table::{count, legal, piles, place, single_moves, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

/// Clubs are 0, diamonds 1, hearts 2 and spades 3.
fn red(card: Face) -> bool {
    card.1 == 1 || card.1 == 2
}

/// Whether the second card may lie on the first.
type Builds = fn(Face, Face) -> bool;

/// One rank down.
fn down(top: Face, card: Face) -> bool {
    card.0 + 1 == top.0
}

fn alternating(top: Face, card: Face) -> bool {
    down(top, card) && red(top) != red(card)
}

fn suited(top: Face, card: Face) -> bool {
    down(top, card) && top.1 == card.1
}

fn other_suit(top: Face, card: Face) -> bool {
    down(top, card) && top.1 != card.1
}

/// Alternating, and a King goes on an Ace.
fn round(top: Face, card: Face) -> bool {
    card.0 % 13 + 1 == top.0 && red(top) != red(card)
}

/// One rank down in a deck without Twos to Sixes.
fn short_down(top: Face, card: Face) -> bool {
    let place = |card: Face| if card.0 == 1 { 6 } else { card.0 };
    place(card) + 1 == place(top)
}

/// Alternating in such a deck.
fn short(top: Face, card: Face) -> bool {
    short_down(top, card) && red(top) != red(card)
}

/// In suit, and a King goes on an Ace.
fn suited_round(top: Face, card: Face) -> bool {
    card.0 % 13 + 1 == top.0 && top.1 == card.1
}

#[derive(Clone, Copy, PartialEq)]
enum Homes {
    /// Up in suit, from Ace to King or from the rank of the first card dealt.
    Suits,
    /// Two red and two black ones go up in their colour, and four take whole runs.
    ColoursAndRuns,
    /// One of each suit goes up, and four take whole runs.
    SuitsAndRuns,
}

#[derive(Clone, Copy)]
struct Written {
    id: &'static str,
    /// The first foundation starts with a card from the deal, whatever its rank.
    dealt_base: bool,
    builds: Builds,
    /// Which cards lie on each other when they move together. `None`: one at a time.
    carries: Option<Builds>,
    /// Whether an empty column takes every card, and not just the first rank down.
    any_fills: bool,
    homes: Homes,
    /// Cards come back from the foundations.
    back: bool,
}

const PLAIN: Written = Written {
    id: "",
    dealt_base: false,
    builds: alternating,
    carries: Some(alternating),
    any_fills: false,
    homes: Homes::Suits,
    back: true,
};
const LADY: Written = Written {
    builds: down,
    carries: Some(suited),
    ..PLAIN
};
const IN_SUIT: Written = Written {
    builds: suited,
    carries: Some(suited),
    ..PLAIN
};
const ROUND: Written = Written {
    dealt_base: true,
    builds: round,
    carries: Some(round),
    ..PLAIN
};

const WRITTEN: [Written; 39] = [
    Written {
        id: "arabella",
        ..LADY
    },
    Written {
        id: "double-jane",
        ..LADY
    },
    Written {
        id: "great-triangle",
        any_fills: true,
        ..PLAIN
    },
    Written {
        id: "three-bears",
        ..IN_SUIT
    },
    Written {
        id: "triple-triangle",
        ..PLAIN
    },
    Written {
        id: "scarp",
        any_fills: true,
        ..PLAIN
    },
    Written {
        id: "big-deal",
        ..PLAIN
    },
    Written {
        id: "eight-by-eight",
        builds: down,
        carries: Some(down),
        any_fills: true,
        ..PLAIN
    },
    Written {
        id: "right-triangle",
        ..PLAIN
    },
    Written {
        id: "agnes-two",
        back: false,
        ..ROUND
    },
    Written {
        id: "senate",
        any_fills: true,
        back: false,
        ..IN_SUIT
    },
    Written {
        id: "seven-devils",
        carries: None,
        any_fills: true,
        ..PLAIN
    },
    Written {
        id: "barrier",
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "bad-seven",
        builds: short,
        carries: Some(short),
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "sally",
        ..ROUND
    },
    Written {
        id: "tripleharp",
        carries: None,
        ..PLAIN
    },
    Written {
        id: "moving-left",
        ..PLAIN
    },
    Written {
        id: "souter",
        ..PLAIN
    },
    Written {
        id: "triple-left",
        ..PLAIN
    },
    Written {
        id: "trigon-left",
        ..IN_SUIT
    },
    Written {
        id: "darwin",
        carries: Some(|_, _| true),
        ..IN_SUIT
    },
    Written {
        id: "chinese-klondike",
        builds: other_suit,
        carries: Some(other_suit),
        ..PLAIN
    },
    Written {
        id: "triple-minerva",
        back: false,
        ..PLAIN
    },
    Written {
        id: "rouge-et-noir",
        homes: Homes::ColoursAndRuns,
        back: false,
        ..PLAIN
    },
    Written {
        id: "rouge-forty",
        homes: Homes::ColoursAndRuns,
        back: false,
        ..PLAIN
    },
    Written {
        id: "diavolo",
        homes: Homes::ColoursAndRuns,
        back: false,
        ..PLAIN
    },
    Written {
        id: "lady-cadogan",
        homes: Homes::SuitsAndRuns,
        back: false,
        ..LADY
    },
    Written {
        id: "boost",
        ..PLAIN
    },
    Written {
        id: "half-klondike",
        ..PLAIN
    },
    Written {
        id: "taking-silk",
        builds: down,
        carries: Some(down),
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "final-battle",
        builds: down,
        carries: Some(down),
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "double-gold-rush",
        ..PLAIN
    },
    Written {
        id: "quizzie",
        any_fills: true,
        ..IN_SUIT
    },
    Written {
        id: "open-gargantua",
        ..PLAIN
    },
    Written {
        id: "artic-garden",
        back: false,
        ..PLAIN
    },
    Written {
        id: "thirty",
        builds: short_down,
        carries: Some(|top, card| short_down(top, card) && top.1 == card.1),
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "locked-cards",
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "topsy-turvy-queens",
        builds: suited_round,
        carries: Some(suited_round),
        any_fills: true,
        back: false,
        ..PLAIN
    },
    Written {
        id: "kings-secrets",
        builds: suited_round,
        carries: Some(suited_round),
        back: false,
        ..PLAIN
    },
];

/// The other one is written like this too, but for the open table.
const FORTY_DEVILS: Written = Written {
    id: "forty-devils",
    any_fills: true,
    homes: Homes::SuitsAndRuns,
    back: false,
    ..IN_SUIT
};

/// The rank that starts the foundations, as the opening shows it.
fn first_rank(game: &RuleGame, written: &Written) -> u8 {
    if written.dealt_base {
        let homes = piles(game, Foundation);
        homes.iter().find_map(|home| home.first()).unwrap().0
    } else if ["topsy-turvy-queens", "kings-secrets"].contains(&written.id) {
        13
    } else {
        1
    }
}

fn goes_home(written: &Written, base: u8, at: usize, homes: &[Vec<Face>], card: Face) -> bool {
    let home = &homes[at];
    let next = |top: Face| match (written.id, top.0) {
        ("bad-seven" | "thirty", 1) => 7,
        (_, rank) => rank % 13 + 1,
    };
    let follows = home
        .last()
        .map_or(card.0 == base, |&top| card.0 == next(top));
    let same = home.last().is_none_or(|top| match written.homes {
        Homes::ColoursAndRuns => red(*top) == red(card),
        _ => top.1 == card.1,
    });
    let own = match written.homes {
        Homes::Suits if written.dealt_base || written.id == "barrier" || homes.len() == 4 => {
            at % 4 == card.1
        }
        Homes::Suits => true,
        Homes::ColoursAndRuns => at < 4 && (at < 2) == red(card),
        Homes::SuitsAndRuns => at < 4 && at == card.1,
    };
    follows && same && own && home.len() < 13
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

fn expected(game: &RuleGame, written: &Written, base: u8) -> BTreeSet<(Place, usize, Place)> {
    let filler = if base == 1 { 13 } else { base - 1 };
    let any = written.any_fills || (written.id == "darwin" && count(game, Stock) == 0);
    let columns = piles(game, Tableau);
    let homes = piles(game, Foundation);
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
                if size > 1 && (role != Tableau || written.carries.is_none()) {
                    break;
                }
                let holds = written.carries.unwrap_or(|_, _| true);
                if !run.windows(2).all(|two| holds(two[0], two[1])) {
                    continue;
                }
                let card = run[0];
                let devil = written.id == "seven-devils" && role == Reserve;
                for (spot, column) in columns.iter().enumerate() {
                    let to = ("column", spot);
                    let fits = match column.last() {
                        Some(&top) => (written.builds)(top, card),
                        None if written.id == "eight-by-eight" => size == 1,
                        None => any || card.0 == filler,
                    };
                    if from != to && fits && !devil {
                        moves.insert((from, size, to));
                    }
                }
                if size == 1 && role != Foundation {
                    for spot in 0..homes.len() {
                        if goes_home(written, base, spot, &homes, card) {
                            moves.insert((from, 1, ("home", spot)));
                        }
                    }
                }
                let pocket = written.id == "right-triangle" && count(game, Stock) == 0;
                if size == 1 && role == Tableau && pocket {
                    moves.insert((from, 1, ("cell", 0)));
                }
            }
        }
    }
    moves
}

#[test]
fn every_move_follows_the_rules() {
    for written in WRITTEN.iter().chain([&FORTY_DEVILS]) {
        let mut runs = 0;
        for seed in 1..=8 {
            let base = first_rank(&start(written.id, seed), written);
            walk(written.id, seed, 250, |before, _, _| {
                let expected = expected(before, written, base);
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
    let stairs = |n: usize| (1..=n).collect::<Vec<_>>();
    let forty = || vec![4; 10];
    for (id, columns, open, stock, homes, reserves) in [
        ("arabella", stairs(13), 13, 65, 0, vec![]),
        ("double-jane", stairs(13), 13, 117, 0, vec![]),
        ("great-triangle", stairs(13), 13, 65, 0, vec![]),
        ("three-bears", stairs(13), 1, 65, 0, vec![]),
        ("triple-triangle", stairs(13), 13, 65, 0, vec![]),
        ("scarp", stairs(13), 13, 65, 0, vec![]),
        ("big-deal", stairs(12), 1, 130, 0, vec![]),
        ("eight-by-eight", stairs(8), 1, 68, 0, vec![]),
        ("right-triangle", stairs(10), 1, 49, 0, vec![]),
        ("agnes-two", stairs(10), 10, 38, 1, vec![1; 10]),
        ("senate", vec![1; 4], 1, 84, 8, vec![1; 8]),
        ("seven-devils", stairs(7), 1, 69, 0, vec![1; 7]),
        (
            "barrier",
            vec![2; 10],
            2,
            0,
            0,
            [vec![19; 4], vec![1; 8]].concat(),
        ),
        ("sally", stairs(9), 1, 58, 1, vec![]),
        ("tripleharp", stairs(12), 1, 78, 0, vec![]),
        ("moving-left", stairs(10), 1, 49, 0, vec![]),
        ("souter", stairs(10), 1, 49, 0, vec![]),
        ("triple-left", stairs(12), 1, 78, 0, vec![]),
        ("trigon-left", stairs(7), 1, 24, 0, vec![]),
        ("darwin", vec![8; 10], 8, 76, 0, vec![]),
        ("chinese-klondike", stairs(12), 1, 39, 0, vec![]),
        (
            "rouge-et-noir",
            vec![8, 7, 6, 5, 4, 3, 2, 1, 1, 0],
            1,
            67,
            0,
            vec![],
        ),
        ("rouge-forty", forty(), 1, 64, 0, vec![]),
        ("diavolo", stairs(9), 1, 59, 0, vec![]),
        ("lady-cadogan", stairs(10), 1, 49, 0, vec![]),
        ("forty-devils", forty(), 4, 64, 0, vec![]),
        ("boost", stairs(4), 1, 42, 0, vec![]),
        ("half-klondike", stairs(4), 1, 16, 0, vec![]),
        ("taking-silk", vec![4; 6], 4, 80, 0, vec![]),
        ("final-battle", vec![1; 6], 1, 98, 0, vec![]),
        ("single-left", stairs(7), 1, 24, 0, vec![]),
        ("double-gold-rush", stairs(10), 1, 49, 0, vec![]),
        ("quizzie", stairs(10), 10, 49, 0, vec![]),
        ("open-gargantua", stairs(9), 9, 59, 0, vec![]),
        ("artic-garden", stairs(8), 8, 0, 0, vec![1; 16]),
        ("willow", stairs(7), 7, 0, 0, vec![6; 4]),
        ("thirty", vec![5; 6], 5, 0, 0, vec![1; 2]),
        ("locked-cards", vec![5; 8], 5, 57, 0, vec![1; 7]),
        ("topsy-turvy-queens", vec![4; 8], 4, 65, 0, vec![1; 7]),
        ("kings-secrets", vec![5; 8], 5, 57, 0, vec![1; 7]),
        ("bakers-dozen-two-decks", vec![4; 26], 4, 0, 0, vec![]),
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
    // Open and hidden cards take turns, with the last one open.
    for (id, height, rest) in [("bad-seven", 7, 15), ("triple-minerva", 4, 93)] {
        let game = start(id, 3);
        for column in game.spec().zones_of(Tableau) {
            let faces: Vec<_> = game.zone(column).iter().map(|card| card.face_up).collect();
            let turns: Vec<_> = (0..height).map(|i| (height - i) % 2 == 1).collect();
            assert_eq!(faces, turns, "{id}");
        }
        assert_eq!(count(&game, Stock), rest, "{id}");
    }
    let clubs = |card: &Face| card.1 == 0;
    let left = start("chinese-klondike", 3);
    let cards = [piles(&left, Tableau), piles(&left, Stock)]
        .concat()
        .concat();
    assert_eq!((cards.len(), cards.iter().any(clubs)), (117, false));
}

fn moved_cards(game: &RuleGame, action: Action) -> Option<(Place, usize, Place)> {
    match action {
        Action::Move { from, count, to } => {
            Some((place(game, from), count.into(), place(game, to)))
        }
        _ => None,
    }
}

#[test]
fn empty_columns_take_the_open_cards_on_their_right() {
    let (mut one, mut more, mut on) = (0, 0, 0);
    for id in [
        "moving-left",
        "souter",
        "triple-left",
        "trigon-left",
        "single-left",
    ] {
        for seed in 1..=30 {
            walk(id, seed, 300, |before, action, after| {
                let Some((from, size, to)) = moved_cards(before, action) else {
                    return;
                };
                let mut columns = piles(before, Tableau);
                let mut open: Vec<_> = open_ends(before, Tableau).iter().map(Vec::len).collect();
                let mut run = Vec::new();
                if from.0 == "column" {
                    let rest = columns[from.1].len() - size;
                    run = columns[from.1].split_off(rest);
                    open[from.1] = (open[from.1] - size).max(rest.min(1));
                }
                if to.0 == "column" {
                    if run.is_empty() {
                        let role = if from.0 == "waste" { Waste } else { Foundation };
                        run.push(*piles(before, role)[from.1].last().unwrap());
                    }
                    open[to.1] += run.len();
                    columns[to.1].append(&mut run);
                }
                let mut filled = 0;
                let gap = |columns: &[Vec<Face>]| {
                    let mut pairs = columns.windows(2);
                    pairs.position(|two| two[0].is_empty() && !two[1].is_empty())
                };
                while let Some(i) = gap(&columns) {
                    let rest = columns[i + 1].len() - open[i + 1];
                    columns[i] = columns[i + 1].split_off(rest);
                    one += usize::from(columns[i].len() == 1);
                    more += usize::from(columns[i].len() > 1);
                    open[i] = open[i + 1];
                    open[i + 1] = rest.min(1);
                    filled += 1;
                }
                on += usize::from(filled > 1);
                assert_eq!(piles(after, Tableau), columns, "{id} {seed}");
                let ends: Vec<_> = open_ends(after, Tableau).iter().map(Vec::len).collect();
                assert_eq!(ends, open, "{id} {seed}");
                let mut undone = after.clone();
                undone.undo();
                assert_eq!(piles(&undone, Tableau), piles(before, Tableau));
            });
        }
    }
    assert!(one > 5 && more > 5 && on > 5, "{one} {more} {on}");
}

/// The goal that suits a search in all of these games.
fn promise(game: &RuleGame, holds: Builds) -> i64 {
    let columns = game.spec().zones_of(Tableau);
    let cards = columns.iter().flat_map(|&column| game.zone(column));
    let hidden = cards.filter(|card| !card.face_up).count() as i64;
    let runs = open_ends(game, Tableau);
    let linked = |two: &&[Face]| holds(two[0], two[1]);
    let runs = runs.iter().map(|end| end.windows(2).filter(linked).count());
    let waiting = count(game, Waste) + count(game, Reserve);
    20 * count(game, Foundation) as i64 - 15 * hidden + 6 * runs.sum::<usize>() as i64
        - 2 * waiting as i64
}

const RUNS_HOME: [(&str, Builds); 3] = [
    ("diavolo", alternating),
    ("lady-cadogan", suited),
    ("forty-devils", suited),
];

#[test]
fn whole_runs_go_to_foundations_of_their_own() {
    for (id, holds) in RUNS_HOME {
        let mut sent = 0;
        let homes = start(id, 1).spec().zones_of(Foundation);
        for seed in 1..=3 {
            let look = |game: &RuleGame| {
                for (at, home) in homes[4..].iter().enumerate() {
                    let run: Vec<_> = piles(game, Foundation)[at + 4].clone();
                    assert_eq!(run.len(), game.zone(*home).len());
                    let Some(&king) = run.first() else { continue };
                    assert_eq!((king.0, run.len()), (13, 13), "{id}");
                    assert!(run.windows(2).all(|two| holds(two[0], two[1])), "{id}");
                    let own = if id == "lady-cadogan" || id == "forty-devils" {
                        king.1 == at
                    } else {
                        red(king) == (at < 2)
                    };
                    assert!(own, "{id} {at} {king:?}");
                }
                promise(game, holds)
            };
            let mut runs = std::cell::Cell::new(0);
            first_win(start(id, seed), 260, 12, |game| {
                let full = piles(game, Foundation)[4..].iter().flatten().count();
                runs.set(runs.get().max(full));
                look(game)
            });
            sent += *runs.get_mut() / 13;
        }
        assert!(sent > 0, "{id}");
    }
}

#[test]
fn the_pocket_opens_when_the_stock_has_run_out() {
    let mut full = 0;
    for seed in 1..=6 {
        walk("right-triangle", seed, 400, |before, _, _| {
            let pocket = before.spec().zones_of(Cell)[0];
            assert_eq!(before.is_open(pocket), count(before, Stock) == 0);
            full = full.max(before.zone(pocket).len());
        });
    }
    assert!(full > 1, "{full}");
}

#[test]
fn each_barrier_fills_its_own_two_gates() {
    let mut filled = 0;
    for seed in 1..=10 {
        walk("barrier", seed, 300, |before, action, after| {
            let mut reserves = piles(before, Reserve);
            if let Some((("reserve", at), 1, _)) = moved_cards(before, action) {
                assert!(at >= 4, "a barrier plays through its gates");
                reserves[at].pop();
                if let Some(card) = reserves[(at - 4) / 2].pop() {
                    reserves[at].push(card);
                    filled += 1;
                }
            }
            assert_eq!(piles(after, Reserve), reserves);
        });
    }
    assert!(filled > 50, "{filled}");
}

#[test]
fn bad_seven_is_shuffled_and_dealt_again_once() {
    let mut redealt = 0;
    for seed in 1..=10 {
        walk("bad-seven", seed, 200, |before, action, after| {
            if action == Action::Draw || before.can_apply(Action::Redeal) {
                let first = before.redeals_used() == 0;
                let done = first && count(before, Stock) == 0;
                assert_eq!(before.can_apply(Action::Redeal), done);
            }
            if action != Action::Redeal {
                return;
            }
            redealt += 1;
            let sorted = |game: &RuleGame| {
                let mut cards = piles(game, Tableau).concat();
                cards.sort_unstable();
                cards
            };
            assert_eq!(sorted(before), sorted(after));
            assert_ne!(piles(before, Tableau), piles(after, Tableau));
            let total = count(after, Tableau);
            for (i, column) in after.spec().zones_of(Tableau).into_iter().enumerate() {
                let faces: Vec<_> = after.zone(column).iter().map(|card| card.face_up).collect();
                let whole = total / 7;
                assert_eq!(faces.len(), whole + usize::from(i < total % 7));
                for (row, face) in faces.into_iter().enumerate() {
                    assert_eq!(face, row == whole || (whole - row) % 2 == 1, "{seed} {row}");
                }
            }
        });
    }
    assert!(redealt > 2, "{redealt}");
}

#[test]
fn eight_by_eight_turns_one_card_fewer_in_each_round() {
    let mut game = start("eight-by-eight", 1);
    for draw in [3, 2, 1] {
        for left in (0..68_usize.div_ceil(draw)).rev() {
            assert_eq!(usize::from(game.cards_per_draw()), draw);
            game.apply(Action::Draw).unwrap();
            assert_eq!(
                stock(&game).len(),
                68_usize.min(68 - 68_usize.min(draw * (68_usize.div_ceil(draw) - left)))
            );
        }
        assert_eq!(game.can_apply(Action::Draw), draw > 1);
        if draw > 1 {
            game.apply(Action::Draw).unwrap();
        }
    }
}

/// Darwin with nine columns, where cards move one at a time.
#[test]
fn a_smaller_darwin_can_move_single_cards() {
    use solgame_core::engine::house_rules::{HouseRules, Together};
    let own = HouseRules {
        columns: Some(9),
        together: Some(Together::One),
        ..HouseRules::default()
    };
    let moves = own.apply("darwin").unwrap().metadata().rules.moves;
    let kings = "Only a King can fill an empty column until the stock is empty.";
    assert!(
        moves.iter().any(|line| line.starts_with(kings)),
        "{moves:?}"
    );
}

/// Cards of one rank wait on the fans of Willow, one at a time.
#[test]
fn a_fan_takes_a_card_of_its_rank() {
    let written = Written {
        any_fills: true,
        back: false,
        ..PLAIN
    };
    for seed in 1..=4 {
        walk("willow", seed, 150, |before, _, _| {
            let mut expected = expected(before, &written, 1);
            let fans = piles(before, Reserve);
            for (name, role) in [("column", Tableau), ("reserve", Reserve)] {
                for (at, pile) in piles(before, role).iter().enumerate() {
                    for (spot, fan) in fans.iter().enumerate() {
                        let ranks = pile.last().zip(fan.last());
                        let equal = ranks.is_some_and(|(card, top)| card.0 == top.0);
                        if equal && (name, at) != ("reserve", spot) {
                            expected.insert(((name, at), 1, ("reserve", spot)));
                        }
                    }
                }
            }
            assert_eq!(legal(before), expected, "{seed}");
        });
    }
}

/// A locked card turns up with the last card of its foundation, and not before.
#[test]
fn a_full_foundation_unlocks_a_card() {
    let holds: Builds = suited_round;
    let opened = std::cell::Cell::new(0);
    for seed in 1..=3 {
        let first = start("topsy-turvy-queens", seed);
        let home = |game: &RuleGame| count(game, Foundation) as i64 * 20;
        first_win(first, 400, 12, |game| {
            let locks = game.spec().zones_of(Reserve).into_iter();
            for (lock, home) in locks.zip(piles(game, Foundation)) {
                if let [card] = game.zone(lock) {
                    assert_eq!(card.face_up, home.len() == 13);
                    opened.set(opened.get() + usize::from(card.face_up));
                }
            }
            promise(game, holds) + home(game)
        });
    }
    assert!(opened.get() > 0);
}

/// Baker's Dozen with 26 columns: single cards, and nothing in an empty column.
#[test]
fn kings_lie_at_the_bottom_of_26_columns() {
    let game = start("bakers-dozen-two-decks", 5);
    for column in piles(&game, Tableau) {
        let kings = column.iter().filter(|card| card.0 == 13).count();
        assert!(column[..kings].iter().all(|card| card.0 == 13));
    }
    walk("bakers-dozen-two-decks", 5, 80, |before, _, _| {
        let moves = single_moves(
            before,
            &[("column", Tableau)],
            &[("column", Tableau), ("home", Foundation)],
            |_, card, to, pile| match (to.0, pile.last()) {
                ("column", Some(&top)) => down(top, card),
                ("home", Some(&top)) => suited(card, top),
                (place, _) => place == "home" && card.0 == 1 && to.1 % 4 == card.1,
            },
        );
        assert_eq!(legal(before), moves);
    });
}

/// Single Spark: columns go up in suit, foundations down from the King, and three
/// cards go to each of two wastes.
#[test]
fn sparks_go_up_and_home_from_king_to_ace() {
    let mut game = start("single-spark", 2);
    game.apply(Action::DealRow).unwrap();
    let wastes: Vec<_> = piles(&game, Waste).iter().map(Vec::len).collect();
    assert_eq!(wastes, [3, 3]);
    walk("single-spark", 2, 120, |before, _, _| {
        let moves = single_moves(
            before,
            &[("column", Tableau), ("waste", Waste)],
            &[("column", Tableau), ("home", Foundation)],
            |_, card, to, pile| match (to.0, pile.last()) {
                ("column", Some(&top)) => suited(card, top),
                ("home", Some(&top)) => suited(top, card),
                (place, _) => place == "column" || card.0 == 13 && to.1 == card.1,
            },
        );
        assert_eq!(legal(before), moves);
    });
}

/// One covered card comes to the top of its column, once in the whole game.
#[test]
fn fortress_of_mercy_raises_one_card() {
    let mut game = start("fortress-of-mercy", 1);
    let raises = |game: &RuleGame| {
        let actions = game.legal_actions().into_iter();
        actions
            .filter(|action| matches!(action, Action::ExtractBuried { .. }))
            .collect::<Vec<_>>()
    };
    let all = raises(&game);
    let covered = |column: &Vec<Face>| column.len() - 1;
    assert_eq!(all.len(), piles(&game, Tableau).iter().map(covered).sum());
    let Action::ExtractBuried { from, index, to } = all[7] else {
        unreachable!()
    };
    let card = game.zone(from)[usize::from(index)].card;
    game.apply(all[7]).unwrap();
    assert_eq!((from, game.zone(from).last().unwrap().card), (to, card));
    assert!(raises(&game).is_empty());
}

#[test]
fn games_are_won_by_a_search() {
    for (id, seed, holds) in [
        ("senate", 1, suited as Builds),
        ("barrier", 3, alternating),
        ("bad-seven", 3, short),
        ("trigon-left", 1, suited),
    ] {
        let won = first_win(start(id, seed), 700, 20, |game| promise(game, holds));
        assert!(won.is_some(), "{id}");
    }
}
