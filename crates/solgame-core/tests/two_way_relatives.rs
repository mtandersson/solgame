//! Openings and rules of the games of #879 and the plain ones of #1011, whose foundations build in several
//! ways, checked against rules written out here rather than against the specs.
use solgame_core::engine::{
    demo::caption, registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};

use Suit::{Clubs, Diamonds, Hearts, Spades};
use ZoneRole::{Foundation, Reserve, Stock, Tableau, Waste};

const ALL: &[Suit] = &[Clubs, Diamonds, Hearts, Spades];
const TWICE: &[Suit] = &[
    Clubs, Diamonds, Hearts, Spades, Clubs, Diamonds, Hearts, Spades,
];
const UP: &str = "A23456789TJQK";
const DOWN: &str = "KQJT98765432A";
const FOUR_TIMES_UP: &str = "A23456789TJQKA23456789TJQKA23456789TJQKA23456789TJQK";
const ODD: &str = "A3579JK";
const EVEN: &str = "2468TQ";
const ODD_FIRST: &str = "A3579JK2468TQ";
const EVEN_FIRST: &str = "2468TQA3579JK";

/// What a card must lie on in a column: the ranks, counted from one.
type Fits = fn(Card, Card) -> bool;
const NOTHING: Fits = |_, _| false;
const ANYTHING: Fits = |_, _| true;

fn rank(card: Card) -> i8 {
    card.rank.value() as i8
}

/// Neighbouring ranks, with or without King and Ace.
const NEAR: Fits = |a, b| (rank(a) - rank(b)).abs() == 1 && a.suit == b.suit;
const NEAR_ROUND: Fits = |a, b| matches!((rank(a) - rank(b)).abs(), 1 | 12);

const ALTERNATING: Fits = |a, b| rank(a) + 1 == rank(b) && a.suit.is_red() != b.suit.is_red();

#[derive(Clone, Copy, PartialEq)]
enum Gaps {
    Any,
    /// Only the waste fills them.
    FromWaste,
    Only(&'static str),
    Never,
}

struct Case {
    id: &'static str,
    /// The ranks each foundation takes in order, its suits, and whether the
    /// first card is dealt there.
    homes: &'static [(&'static str, &'static [Suit], bool)],
    any_suit: bool,
    /// Whether the foundations alternate in colour, whatever the suits.
    alternating: bool,
    columns: Vec<usize>,
    reserves: &'static [usize],
    /// Face-up cards at the end of each reserve and column.
    open: (usize, usize),
    stock: usize,
    /// How many cards a draw turns and how often the waste is turned over.
    waste: Option<(usize, Option<usize>)>,
    from_waste: Fits,
    between: Fits,
    /// Whether an ordered run moves as one.
    runs: bool,
    /// Whether runs move over empty columns.
    buffered: bool,
    most: usize,
    gaps: Gaps,
    refill: &'static [ZoneRole],
    /// Whether foundation cards may leave again.
    leaves: bool,
    /// How often the columns can be gathered and dealt again.
    gathers: usize,
}

fn case(
    id: &'static str,
    homes: &'static [(&'static str, &'static [Suit], bool)],
    columns: Vec<usize>,
    stock: usize,
) -> Case {
    Case {
        id,
        homes,
        any_suit: false,
        alternating: false,
        columns,
        reserves: &[],
        open: (0, 1),
        stock,
        waste: None,
        from_waste: NOTHING,
        between: NOTHING,
        runs: false,
        buffered: false,
        most: usize::MAX,
        gaps: Gaps::Never,
        refill: &[],
        leaves: false,
        gathers: 0,
    }
}

fn cases() -> Vec<Case> {
    let singles = |id, homes, columns, stock, passes| Case {
        waste: Some((1, Some(passes))),
        most: 1,
        ..case(id, homes, vec![1; columns], stock)
    };
    let fed = |id, homes, columns, stock, passes, reserves, open| Case {
        reserves,
        open: (open, 1),
        refill: &[Waste, Stock],
        ..singles(id, homes, columns, stock, passes)
    };
    let red_up: &'static [(&'static str, &'static [Suit], bool)] = &[
        (UP, &[Diamonds, Hearts], true),
        (DOWN, &[Clubs, Spades], true),
    ];
    vec![
        Case {
            gaps: Gaps::Any,
            ..singles(
                "sixes-and-sevens",
                &[("65432A", TWICE, true), ("789TJQK", TWICE, true)],
                9,
                79,
                0,
            )
        },
        singles(
            "captive-queens",
            &[
                ("5432AK", ALL, false),
                ("6789TJ", ALL, false),
                ("Q", ALL, false),
            ],
            0,
            52,
            2,
        ),
        singles(
            "contradance",
            &[("5432AK", TWICE, false), ("6789TJQ", TWICE, false)],
            0,
            104,
            1,
        ),
        singles(
            "dorothy",
            &[
                ("9753A", ALL, false),
                ("T8642", ALL, false),
                ("JQK", ALL, false),
            ],
            0,
            52,
            1,
        ),
        fed(
            "boulevard",
            &[(ODD_FIRST, ALL, false), (EVEN_FIRST, ALL, false)],
            9,
            77,
            2,
            &[6; 3],
            1,
        ),
        Case {
            any_suit: true,
            ..fed(
                "even-and-odd",
                &[(ODD, ALL, false), (EVEN, ALL, false)],
                9,
                25,
                0,
                &[6; 3],
                1,
            )
        },
        fed(
            "royal-cotillion",
            &[(ODD_FIRST, ALL, true), (EVEN_FIRST, ALL, true)],
            16,
            68,
            0,
            &[3; 4],
            3,
        ),
        fed(
            "royal-rendezvous",
            &[
                (UP, ALL, true),
                ("A3579J", ALL, true),
                (EVEN, ALL, true),
                ("K", ALL, false),
            ],
            16,
            76,
            0,
            &[],
            0,
        ),
        Case {
            gaps: Gaps::Any,
            refill: &[Stock],
            ..case(
                "twenty",
                &[(UP, ALL, true), (DOWN, ALL, true)],
                vec![1; 20],
                76,
            )
        },
        Case {
            between: |a, b| rank(a) + 2 == rank(b) && a.suit == b.suit,
            runs: true,
            gaps: Gaps::Any,
            refill: &[Stock],
            ..case(
                "mount-olympus",
                &[(ODD, TWICE, true), (EVEN, TWICE, true)],
                vec![1; 9],
                79,
            )
        },
        Case {
            between: |a, b| (rank(a) + 1) % 13 + 1 == rank(b),
            runs: true,
            gaps: Gaps::Any,
            ..case(
                "double-dot",
                &[
                    (ODD_FIRST, &[Clubs, Spades], true),
                    (EVEN_FIRST, &[Diamonds, Hearts], true),
                ],
                vec![1; 8],
                40,
            )
        },
        Case {
            between: NEAR_ROUND,
            ..case(
                "box-kite",
                &[(UP, ALL, true), (DOWN, ALL, true)],
                vec![8; 12],
                0,
            )
        },
        Case {
            between: NEAR,
            open: (0, 3),
            gaps: Gaps::Only("AK"),
            ..case("clover-leaf", red_up, vec![3; 16], 0)
        },
        Case {
            between: NEAR,
            open: (0, 3),
            ..case("alternative", red_up, vec![3; 16], 0)
        },
        Case {
            any_suit: true,
            reserves: &[13; 2],
            open: (13, 1),
            gaps: Gaps::Any,
            refill: &[Stock],
            leaves: true,
            ..singles(
                "acey-and-kingsley",
                &[(UP, ALL, true), (DOWN, ALL, true)],
                4,
                66,
                0,
            )
        },
        Case {
            any_suit: true,
            reserves: &[13; 3],
            open: (13, 1),
            from_waste: NEAR_ROUND,
            between: NEAR_ROUND,
            most: usize::MAX,
            refill: &[Stock],
            leaves: true,
            ..singles(
                "deuces-and-queens",
                &[("23456789TJQKA", ALL, false), ("QJT98765432AK", ALL, false)],
                4,
                61,
                0,
            )
        },
        Case {
            between: NEAR,
            buffered: true,
            open: (0, 7),
            gaps: Gaps::Any,
            ..case(
                "fifteen",
                &[(UP, ALL, false), (DOWN, ALL, false)],
                [vec![7; 14], vec![6]].concat(),
                0,
            )
        },
        Case {
            from_waste: ANYTHING,
            most: 2,
            gaps: Gaps::FromWaste,
            refill: &[Stock],
            ..singles(
                "grandfather",
                &[(UP, ALL, false), (DOWN, ALL, false)],
                20,
                84,
                1,
            )
        },
        Case {
            from_waste: ANYTHING,
            most: 2,
            gaps: Gaps::FromWaste,
            ..singles("father", &[(UP, ALL, false), (DOWN, ALL, false)], 12, 92, 1)
        },
        Case {
            waste: Some((3, None)),
            from_waste: |a, b| rank(a) + 1 == rank(b) && a.suit.is_red() != b.suit.is_red(),
            between: |a, b| rank(a) + 1 == rank(b) && a.suit.is_red() != b.suit.is_red(),
            runs: true,
            gaps: Gaps::Only("7"),
            ..case(
                "gilbert",
                &[(UP, ALL, false), (DOWN, ALL, false)],
                (1..=7).collect(),
                24,
            )
        },
        Case {
            any_suit: true,
            leaves: true,
            refill: &[Waste, Stock],
            ..singles(
                "windmill",
                &[(FOUR_TIMES_UP, &[Clubs], true), (DOWN, ALL, false)],
                8,
                95,
                0,
            )
        },
        fed(
            "patriarchs",
            &[(UP, ALL, true), (DOWN, ALL, true)],
            9,
            87,
            1,
            &[],
            0,
        ),
        fed(
            "picture-patience",
            &[(UP, ALL, false), (DOWN, ALL, false)],
            9,
            95,
            0,
            &[],
            0,
        ),
        fed("khedive", &[(UP, TWICE, false)], 25, 79, 0, &[], 0),
        Case {
            gaps: Gaps::Any,
            ..case(
                "desert-island",
                &[("A23456789T", TWICE, true)],
                vec![1; 24],
                72,
            )
        },
        Case {
            leaves: true,
            gathers: 2,
            ..case(
                "toni",
                &[(UP, ALL, true), (DOWN, ALL, true)],
                vec![1; 12],
                84,
            )
        },
        Case {
            gathers: 1,
            ..case(
                "two-rings",
                &[("789TJQK", TWICE, true), ("65432A", TWICE, true)],
                vec![1; 8],
                80,
            )
        },
        singles(
            "idle-aces",
            &[
                (DOWN, ALL, true),
                ("23456789TJQK", ALL, true),
                ("A", ALL, false),
            ],
            0,
            96,
            2,
        ),
        singles(
            "boudoir",
            &[
                ("Q", ALL, true),
                ("J", ALL, false),
                (UP, ALL, false),
                ("T98765432AK", ALL, false),
            ],
            0,
            100,
            2,
        ),
        Case {
            any_suit: true,
            columns: vec![0; 2],
            from_waste: ANYTHING,
            most: usize::MAX,
            gaps: Gaps::FromWaste,
            ..singles("s-patience", each_rank_first(), 0, 91, 0)
        },
        Case {
            any_suit: true,
            ..fed(
                "kingdom",
                &[
                    (UP, &[Clubs], true),
                    (
                        UP,
                        &[Clubs, Clubs, Clubs, Clubs, Clubs, Clubs, Clubs],
                        false,
                    ),
                ],
                8,
                95,
                0,
                &[],
                0,
            )
        },
        Case {
            any_suit: true,
            alternating: true,
            waste: Some((1, None)),
            from_waste: ALTERNATING,
            between: ALTERNATING,
            reserves: &[10; 4],
            open: (10, 0),
            gaps: Gaps::Only("K"),
            ..case("royal-aids", &[(UP, TWICE, true)], vec![0; 2], 56)
        },
        Case {
            refill: &[Stock],
            ..singles(
                "thirty-two-cards",
                &[(UP, ALL, false), (DOWN, ALL, false)],
                32,
                72,
                0,
            )
        },
    ]
}

/// Thirteen foundations of eight cards, starting with one rank each.
fn each_rank_first() -> &'static [(&'static str, &'static [Suit], bool)] {
    let homes = (0..13).map(|first| {
        let ranks: String = UP.chars().cycle().skip(first).take(8).collect();
        let suits: &'static [Suit] = &[Clubs];
        (&*ranks.leak(), suits, true)
    });
    homes.collect::<Vec<_>>().leak()
}

fn letter(rank: Rank) -> char {
    UP.as_bytes()[usize::from(rank.value()) - 1].into()
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&zone| game.zone(zone).len()).collect()
}

fn held(game: &RuleGame, role: ZoneRole) -> usize {
    sizes(game, role).iter().sum()
}

/// The ranks and the suit of the foundation `zone`.
fn home(game: &RuleGame, case: &Case, zone: ZoneId) -> (&'static str, Suit, bool) {
    let homes = game.spec().zones_of(Foundation);
    let at = homes.iter().position(|&home| home == zone).unwrap();
    case.homes
        .iter()
        .flat_map(|&(ranks, suits, dealt)| suits.iter().map(move |&suit| (ranks, suit, dealt)))
        .nth(at)
        .unwrap()
}

fn legal(game: &RuleGame, case: &Case, from: ZoneId, to: ZoneId, count: usize) -> bool {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let pile = game.zone(from);
    let moved = &pile[pile.len() - count..];
    if !moved.iter().all(|card| card.face_up) {
        return false;
    }
    let card = moved[0].card;
    let target = game.zone(to);
    if role(from) == Stock || (role(from) == Foundation && !case.leaves) {
        return false;
    }
    match role(to) {
        Foundation => {
            let (ranks, suit, _) = home(game, case, to);
            count == 1
                && ranks.chars().nth(target.len()) == Some(letter(card.rank))
                && (case.any_suit || suit == card.suit)
                && target.last().is_none_or(|top| {
                    !case.alternating || top.card.suit.is_red() != card.suit.is_red()
                })
        }
        Tableau => {
            let within = role(from) == Tableau;
            let spare = sizes(game, Tableau).iter().filter(|&&n| n == 0).count()
                - usize::from(target.is_empty());
            let together = count == 1
                || (within && case.runs)
                || (within && case.buffered && count <= 1 << spare);
            together
                && target.len() + count <= case.most
                && moved
                    .windows(2)
                    .all(|two| (case.between)(two[1].card, two[0].card))
                && match target.last() {
                    Some(top) if role(from) == Waste => (case.from_waste)(card, top.card),
                    Some(top) => (case.between)(card, top.card),
                    None => match case.gaps {
                        Gaps::Any => true,
                        Gaps::FromWaste => role(from) == Waste,
                        Gaps::Only(ranks) => ranks.contains(letter(card.rank)),
                        Gaps::Never => false,
                    },
                }
        }
        _ => false,
    }
}

fn check(game: &RuleGame, case: &Case) {
    let zones = (0..game.spec().zones.len() as u16).map(ZoneId);
    for from in zones.clone() {
        for to in zones.clone().filter(|&to| to != from) {
            for count in 1..=game.zone(from).len().min(14) {
                let expected = legal(game, case, from, to, count);
                let count = count as u8;
                let action = if case.buffered && count > 1 {
                    if count > 13 {
                        continue;
                    }
                    Action::CompoundMove { from, to, count }
                } else {
                    Action::Move { from, to, count }
                };
                assert_eq!(game.can_apply(action), expected, "{}: {action:?}", case.id);
            }
        }
    }
    // Gaps are filled for as long as there is something to fill them with.
    if sizes(game, Tableau).contains(&0) {
        for &role in case.refill {
            assert_eq!(held(game, role), 0, "{}", case.id);
        }
    }
}

fn opens_as_written(game: &RuleGame, case: &Case) {
    let id = case.id;
    assert_eq!(sizes(game, Tableau), case.columns, "{id}");
    assert_eq!(sizes(game, Reserve), case.reserves, "{id}");
    assert_eq!(held(game, Stock), case.stock, "{id}");
    assert_eq!(held(game, Waste), 0, "{id}");
    for (role, open) in [(Reserve, case.open.0), (Tableau, case.open.1)] {
        for zone in game.spec().zones_of(role) {
            let cards = game.zone(zone);
            for (depth, card) in cards.iter().rev().enumerate() {
                assert_eq!(card.face_up, depth < open, "{id}");
            }
        }
    }
    let homes = game.spec().zones_of(Foundation);
    let written: usize = case.homes.iter().map(|(_, suits, _)| suits.len()).sum();
    assert_eq!(homes.len(), written, "{id}");
    for zone in homes {
        let (ranks, suit, dealt) = home(game, case, zone);
        assert_eq!(game.zone(zone).len(), usize::from(dealt), "{id}");
        if let Some(first) = game.zone(zone).first() {
            assert_eq!(Some(letter(first.card.rank)), ranks.chars().next(), "{id}");
            assert!(case.any_suit || first.card.suit == suit, "{id}");
        }
    }
}

fn follow_the_written_rules(cases: impl IntoIterator<Item = Case>) {
    for case in cases {
        let id = case.id;
        let mut best = 0;
        for seed in 0..10 {
            let mut game = start(id, seed);
            opens_as_written(&game, &case);
            let opening = game.clone();
            let mut save = SaveGame::new(game.deal_id());
            let mut pick = seed + 1;
            for _ in 0..300 {
                if game.outcome() != Outcome::Playing {
                    break;
                }
                check(&game, &case);
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let homes = game.spec().zones_of(Foundation);
                let homeward = actions.iter().copied().find(|action| {
                    matches!(action, Action::Move { from, to, .. }
                        if homes.contains(to) && !homes.contains(from))
                });
                let action = match homeward {
                    Some(action) if pick >> 62 != 0 => action,
                    _ => actions[(pick >> 33) as usize % actions.len()],
                };
                assert!(!caption(&game, action).is_empty());
                game.apply(action).unwrap();
                save.actions.push(action);
            }
            best = best.max(held(&game, Foundation));
            if game.outcome() != Outcome::Won {
                let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
                assert_eq!(restored.replay().unwrap(), game, "{id}");
            }
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{id}");
        }
        println!("{id}: at most {best} cards home");
        assert!(best > 8, "{id}");
    }
}

// Three parts, so that they run side by side.
#[test]
fn the_first_games_follow_the_written_rules() {
    follow_the_written_rules(cases().into_iter().take(7));
}

#[test]
fn the_next_games_follow_the_written_rules() {
    follow_the_written_rules(cases().into_iter().skip(7).take(7));
}

#[test]
fn the_last_games_follow_the_written_rules() {
    follow_the_written_rules(cases().into_iter().skip(14).take(6));
}

#[test]
fn single_cards_that_only_go_home_follow_the_written_rules() {
    follow_the_written_rules(cases().into_iter().skip(20).take(7));
}

#[test]
fn the_rest_follow_the_written_rules() {
    follow_the_written_rules(cases().into_iter().skip(27));
}

/// Turning the stock over, dealing rows and dealing the fans again.
#[test]
fn stocks_work_as_written() {
    for case in cases() {
        let id = case.id;
        let mut game = start(id, 3);
        match case.waste {
            Some((draw, passes)) => {
                assert!(!game.can_apply(Action::DealRow), "{id}");
                for pass in 0..=passes.unwrap_or(5) {
                    for _ in 0..case.stock.div_ceil(draw) {
                        let left = held(&game, Stock);
                        assert!(left > 0, "{id}");
                        game.apply(Action::Draw).unwrap();
                        assert_eq!(held(&game, Stock), left.saturating_sub(draw), "{id}");
                    }
                    let again = passes.is_none_or(|passes| pass < passes);
                    assert_eq!(game.can_apply(Action::Draw), again, "{id}");
                    if again {
                        game.apply(Action::Draw).unwrap();
                        assert_eq!(held(&game, Waste), 0, "{id}");
                    }
                }
            }
            None => {
                assert!(!game.can_apply(Action::Draw), "{id}");
                let mut left = case.stock;
                while left > 0 {
                    game.apply(Action::DealRow).unwrap();
                    left = left.saturating_sub(case.columns.len());
                    assert_eq!(held(&game, Stock), left, "{id}");
                }
                assert!(!game.can_apply(Action::DealRow), "{id}");
            }
        }
        for _ in 0..case.gathers {
            let from_the_left: Vec<_> = game
                .spec()
                .zones_of(Tableau)
                .into_iter()
                .flat_map(|zone| game.zone(zone))
                .map(|state| state.card)
                .collect();
            game.apply(Action::Redeal).unwrap();
            assert_eq!(sizes(&game, Tableau), case.columns, "{id}");
            for (at, zone) in game.spec().zones_of(Tableau).into_iter().enumerate() {
                assert_eq!(game.zone(zone)[0].card, from_the_left[at], "{id}");
            }
            while game.can_apply(Action::DealRow) {
                game.apply(Action::DealRow).unwrap();
            }
            assert_eq!(held(&game, Stock), 0, "{id}");
        }
        assert_eq!(game.can_apply(Action::Redeal), id == "alternative", "{id}");
    }
    let mut game = start("alternative", 3);
    game.apply(Action::Redeal).unwrap();
    assert_eq!(sizes(&game, Tableau), [3; 16]);
    assert!(!game.can_apply(Action::Redeal));
}
