//! Openings, building rules, stock rows and finished runs of the Spider,
//! Scorpion and Yukon relatives added in #870, #1000, #1001 and #1020, checked against rules written
//! out here rather than against the specs.
use solgame_core::engine::{
    registry, save::SaveGame, Action, CardState, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Build {
    AnySuit,
    Suit,
    Alternating,
    /// The same, up or down.
    UpOrDown,
    /// Any suit, and a King goes on an Ace.
    Round,
    /// The same in one suit.
    SuitRound,
}
use Build::{Alternating, AnySuit, Round, Suit as InSuit, SuitRound, UpOrDown};

impl Build {
    fn fits(self, card: Card, on: Card) -> bool {
        let corner = matches!(self, Self::Round | Self::SuitRound)
            && (card.rank, on.rank) == (Rank::King, Rank::Ace);
        let up = self == Self::UpOrDown && card.rank.value() == on.rank.value() + 1;
        (corner || up || card.rank.value() + 1 == on.rank.value())
            && match self {
                Self::AnySuit | Self::Round => true,
                Self::Suit | Self::SuitRound => card.suit == on.suit,
                Self::Alternating | Self::UpOrDown => card.suit.is_red() != on.suit.is_red(),
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rows {
    None,
    /// Onto every column, vacant or not.
    All,
    /// Onto every column, once none is vacant.
    WhenFull,
    /// Onto the columns that hold cards.
    Occupied,
    /// Onto every column but those that end in an alternating run from a King.
    NotOnKingRuns,
    /// One card at a time to a waste, with this many redeals.
    Waste(usize),
}

struct Case {
    id: &'static str,
    decks: usize,
    /// Open cards are the even ones from the bottom, instead of the last ones.
    by_turns: bool,
    /// Cards and open cards of each column.
    columns: Vec<(usize, usize)>,
    onto: Build,
    /// Which open groups move; `None` for any open tail.
    group: Option<Build>,
    kings_only: bool,
    /// Runs that go home whole; `None` where single cards go home.
    runs: Option<Build>,
    rows: Rows,
    /// Cells, and how many cards they start with.
    cells: (usize, usize),
    /// A cell takes any number of cards.
    deep: bool,
    /// Nothing goes home: the cards are sorted in the columns.
    sorted: bool,
    /// The waste, or else the stock, fills empty columns.
    refill: bool,
    reserves: usize,
}

fn cases() -> Vec<Case> {
    let spider = |id, columns: &[(usize, (usize, usize))], rows| Case {
        id,
        decks: 1,
        by_turns: false,
        columns: columns
            .iter()
            .flat_map(|&(n, column)| vec![column; n])
            .collect(),
        onto: AnySuit,
        group: Some(InSuit),
        kings_only: false,
        runs: Some(InSuit),
        rows,
        cells: (0, 0),
        deep: false,
        sorted: false,
        refill: false,
        reserves: 0,
    };
    let scorpion = |id, columns: &[(usize, (usize, usize))], rows| Case {
        onto: InSuit,
        group: None,
        kings_only: true,
        ..spider(id, columns, rows)
    };
    let russian = |id, columns: &[(usize, (usize, usize))], rows| Case {
        runs: None,
        ..scorpion(id, columns, rows)
    };
    let alternating = |case: Case| Case {
        onto: Alternating,
        group: case.group.map(|_| Alternating),
        runs: case.runs.map(|_| Alternating),
        ..case
    };
    let seven = [(4, (7, 4)), (3, (7, 7))];
    let mice = [(7, (5, 5)), (3, (5, 2))];
    let yukon = [
        (1, (1, 1)),
        (1, (6, 5)),
        (1, (7, 5)),
        (1, (8, 5)),
        (1, (9, 5)),
        (1, (10, 5)),
        (1, (11, 5)),
    ];
    let steps = |heights: std::ops::RangeInclusive<usize>, open: Option<usize>| -> Vec<_> {
        heights
            .map(|height| (1, (height, open.unwrap_or(height))))
            .collect()
    };
    let mut jester = vec![(1, (13, 13))];
    jester.extend(steps(1..=13, None).into_iter().rev());
    let mut double_russian = vec![(1, (5, 5))];
    double_russian.extend(steps(7..=15, Some(6)));
    let square = [(3, 7), (1, 4), (1, 3), (1, 2), (1, 1)].map(|(n, open)| (n, (7, open)));
    let across = [5, 4, 3, 2, 1, 1, 2, 3, 4, 5].map(|open| (1, (5, open)));
    let round = |case: Case| Case {
        onto: Round,
        group: Some(SuitRound),
        runs: Some(SuitRound),
        ..case
    };
    let any_suit = |case: Case| Case {
        group: Some(AnySuit),
        runs: Some(AnySuit),
        ..case
    };
    let mut cases = vec![
        spider("beetle", &[(4, (6, 6)), (6, (5, 5))], Rows::WhenFull),
        Case {
            onto: AnySuit,
            ..alternating(spider("fair-maids", &[(7, (4, 1))], Rows::Occupied))
        },
        alternating(spider("trillium", &[(13, (4, 1))], Rows::All)),
        Case {
            kings_only: true,
            ..alternating(spider("lily", &[(13, (4, 1))], Rows::All))
        },
        spider("chinese-spider", &[(12, (6, 1))], Rows::WhenFull),
        Case {
            runs: None,
            ..spider("freds-spider", &[(10, (5, 5))], Rows::All)
        },
        Case {
            runs: None,
            ..spider("incompatibility", &[(10, (5, 1))], Rows::Occupied)
        },
        Case {
            runs: None,
            kings_only: true,
            ..spider("spidike", &steps(1..=7, Some(1)), Rows::All)
        },
        spider("simon-jester", &jester, Rows::None),
        spider("mrs-mop", &[(13, (8, 8))], Rows::None),
        Case {
            kings_only: false,
            ..scorpion("wasp", &seven, Rows::All)
        },
        alternating(scorpion("scorpion-tail", &seven, Rows::All)),
        Case {
            cells: (4, 0),
            ..scorpion("scorpion-head", &[(3, (8, 8)), (4, (7, 3))], Rows::None)
        },
        scorpion(
            "double-scorpion",
            &[(4, (11, 7)), (1, (10, 6)), (5, (10, 10))],
            Rows::None,
        ),
        Case {
            reserves: 3,
            ..scorpion("applegate", &[(1, (7, 7)), (6, (7, 5))], Rows::None)
        },
        Case {
            reserves: 2,
            ..scorpion("three-blind-mice", &mice, Rows::None)
        },
        Case {
            reserves: 2,
            ..alternating(scorpion("farmers-wife", &mice, Rows::None))
        },
        Case {
            cells: (2, 2),
            ..scorpion("how-they-run", &mice, Rows::None)
        },
        alternating(russian("chinese-solitaire", &square, Rows::All)),
        Case {
            kings_only: false,
            ..russian(
                "dragon",
                &[
                    (1, (8, 8)),
                    (1, (8, 7)),
                    (1, (8, 6)),
                    (1, (7, 4)),
                    (1, (7, 3)),
                    (1, (7, 2)),
                    (1, (7, 1)),
                ],
                Rows::None,
            )
        },
        russian("double-russian", &double_russian, Rows::None),
        Case {
            cells: (2, 0),
            ..russian("russian-cell", &yukon, Rows::None)
        },
        Case {
            cells: (2, 2),
            ..russian("ten-across", &across, Rows::None)
        },
        russian("yukon-one-suit", &yukon, Rows::None),
        russian("outback", &[(8, (7, 7))], Rows::Waste(0)),
        russian("adelaide", &[(8, (7, 7))], Rows::Waste(1)),
        russian("rushdike", &steps(1..=7, Some(1)), Rows::All),
        Case {
            kings_only: false,
            ..russian(
                "queensland",
                &[
                    (1, (5, 5)),
                    (1, (6, 5)),
                    (1, (7, 5)),
                    (1, (7, 4)),
                    (1, (8, 4)),
                    (1, (9, 4)),
                    (1, (10, 4)),
                ],
                Rows::None,
            )
        },
        russian("geoffrey", &[(4, (7, 7)), (4, (6, 2))], Rows::None),
        Case {
            onto: UpOrDown,
            ..russian("roslin", &yukon, Rows::None)
        },
        Case {
            cells: (4, 4),
            ..russian(
                "panopticon",
                &[5, 4, 3, 2, 2, 3, 4, 5].map(|open| (1, (6, open))),
                Rows::None,
            )
        },
        Case {
            kings_only: false,
            ..russian("raw-prawn", &[(7, (4, 4))], Rows::Waste(0))
        },
        russian("canberra", &[(7, (4, 4))], Rows::Waste(1)),
        spider("spider-four-deck", &[(13, (6, 1))], Rows::WhenFull),
        spider("spider-3x3", &[(13, (5, 1))], Rows::WhenFull),
        round(spider(
            "york",
            &[(2, (8, 8)), (8, (9, 9)), (2, (8, 8))],
            Rows::None,
        )),
        round(spider(
            "big-york",
            &[(1, (12, 12)), (12, (11, 11)), (1, (12, 12))],
            Rows::None,
        )),
        round(spider("big-divorce", &[(13, (6, 1))], Rows::Occupied)),
        round(spider("very-big-divorce", &[(12, (6, 1))], Rows::Occupied)),
        Case {
            runs: None,
            ..spider("freds-spider-three-deck", &[(13, (5, 5))], Rows::All)
        },
        spider("grandmothers-game", &[(10, (6, 6))], Rows::All),
        spider("brush", &[(10, (4, 4))], Rows::Waste(0)),
        Case {
            runs: None,
            kings_only: true,
            sorted: true,
            refill: true,
            ..round(spider("brown-recluse", &[(10, (1, 1))], Rows::Waste(0)))
        },
        Case {
            cells: (1, 2),
            deep: true,
            ..spider("short-tail", &[(8, (1, 1))], Rows::All)
        },
        any_suit(spider("wake-robin", &[(9, (4, 1))], Rows::All)),
        any_suit(spider("wake-robin-three-deck", &[(13, (4, 1))], Rows::All)),
        Case {
            kings_only: true,
            ..alternating(spider(
                "fechters-game",
                &[(12, (4, 1))],
                Rows::NotOnKingRuns,
            ))
        },
        scorpion("double-russian-spider", &double_russian, Rows::None),
        scorpion("ukrainian-solitaire", &yukon, Rows::None),
        Case {
            kings_only: false,
            ..scorpion("kiev", &[(7, (4, 1))], Rows::All)
        },
        Case {
            onto: SuitRound,
            kings_only: false,
            ..scorpion("dnieper", &[(7, (4, 1))], Rows::All)
        },
        Case {
            kings_only: false,
            ..scorpion(
                "sevastopol",
                &[3, 4, 3, 4, 3, 4, 3].map(|height| (1, (height, 1))),
                Rows::All,
            )
        },
        scorpion("scorpion-ii", &[(3, (7, 4)), (4, (7, 7))], Rows::All),
        Case {
            group: Some(AnySuit),
            ..spider("rachel", &[(6, (1, 1))], Rows::Waste(0))
        },
        Case {
            group: Some(AnySuit),
            ..spider("baby-spiderette", &steps(1..=7, Some(1)), Rows::WhenFull)
        },
        Case {
            cells: (1, 2),
            deep: true,
            ..spider("long-tail", &[(5, (1, 1))], Rows::All)
        },
        Case {
            cells: (1, 0),
            ..spider("spider-web", &[(3, (4, 4)), (4, (3, 3))], Rows::All)
        },
        Case {
            group: Some(Round),
            runs: Some(AnySuit),
            cells: (1, 0),
            ..round(spider("manx", &[(4, (1, 1))], Rows::All))
        },
    ];
    for case in &mut cases {
        case.decks = match case.id {
            "very-big-divorce" | "spider-four-deck" => 4,
            // Chinese Spider: four decks without the clubs, 156 cards as in three decks.
            "chinese-spider"
            | "big-york"
            | "big-divorce"
            | "freds-spider-three-deck"
            | "wake-robin-three-deck" => 3,
            "beetle"
            | "trillium"
            | "lily"
            | "freds-spider"
            | "incompatibility"
            | "simon-jester"
            | "mrs-mop"
            | "double-scorpion"
            | "double-russian"
            | "outback"
            | "adelaide"
            | "york"
            | "grandmothers-game"
            | "brush"
            | "brown-recluse"
            | "short-tail"
            | "wake-robin"
            | "fechters-game"
            | "double-russian-spider" => 2,
            _ => 1,
        };
        case.by_turns = matches!(
            case.id,
            "trillium" | "lily" | "wake-robin" | "wake-robin-three-deck" | "fechters-game"
        );
    }
    cases
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn zones(game: &RuleGame, role: ZoneRole) -> Vec<ZoneId> {
    game.spec().zones_of(role)
}

fn sizes(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    zones(game, role)
        .iter()
        .map(|&zone| game.zone(zone).len())
        .collect()
}

fn all_cards(game: &RuleGame) -> usize {
    game.view().zones.iter().map(|zone| zone.cards.len()).sum()
}

fn ordered(cards: &[CardState], build: Build) -> bool {
    cards
        .windows(2)
        .all(|pair| build.fits(pair[1].card, pair[0].card))
}

#[test]
fn openings_match_the_written_rules() {
    for case in cases() {
        let game = start(case.id, 3);
        let columns = zones(&game, ZoneRole::Tableau);
        assert_eq!(columns.len(), case.columns.len(), "{}", case.id);
        for (&column, &(height, open)) in columns.iter().zip(&case.columns) {
            let cards = game.zone(column);
            assert_eq!(cards.len(), height, "{}", case.id);
            for (i, card) in cards.iter().enumerate() {
                let up = if case.by_turns {
                    i % 2 == 1
                } else {
                    i + open >= height
                };
                assert_eq!(card.face_up, up, "{}: card {i} of {height}", case.id);
            }
        }
        let cells = sizes(&game, ZoneRole::Cell);
        assert_eq!((cells.len(), cells.iter().sum()), case.cells, "{}", case.id);
        let reserves = sizes(&game, ZoneRole::Reserve);
        assert_eq!(reserves, vec![1; case.reserves], "{}", case.id);
        // Spider 3x3 has nine suits.
        let total = if case.id == "spider-3x3" {
            117
        } else {
            52 * case.decks
        };
        assert_eq!(all_cards(&game), total, "{}", case.id);
        assert_eq!(
            sizes(&game, ZoneRole::Foundation),
            vec![0; if case.sorted { 0 } else { total / 13 }],
            "{}",
            case.id
        );
        let dealt = case.columns.iter().map(|column| column.0).sum::<usize>()
            + case.cells.1
            + case.reserves;
        let stock: usize = sizes(&game, ZoneRole::Stock).iter().sum();
        assert_eq!(stock, total - dealt, "{}", case.id);
        assert_eq!(stock > 0, case.rows != Rows::None, "{}", case.id);
    }
}

#[test]
fn special_decks_hold_the_named_suits() {
    for (id, suits, copies) in [
        (
            "chinese-spider",
            &[Suit::Spades, Suit::Hearts, Suit::Diamonds][..],
            4,
        ),
        (
            "spider-3x3",
            &[Suit::Spades, Suit::Hearts, Suit::Diamonds],
            3,
        ),
        ("yukon-one-suit", &[Suit::Spades], 4),
    ] {
        let game = start(id, 9);
        let view = game.view();
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                let found = view
                    .zones
                    .iter()
                    .flat_map(|zone| zone.cards)
                    .filter(|card| card.card == Card { suit, rank })
                    .count();
                let expected = if suits.contains(&suit) { copies } else { 0 };
                assert_eq!(found, expected, "{id}");
            }
        }
    }
}

/// Whether the open cards on top are a run in alternating colours from a King.
fn ends_in_king_run(cards: &[CardState]) -> bool {
    let king = cards.iter().rposition(|card| card.card.rank == Rank::King);
    king.is_some_and(|at| {
        cards[at..].iter().all(|c| c.face_up) && ordered(&cards[at..], Alternating)
    })
}

impl Case {
    fn lands(&self, game: &RuleGame, card: Card, to: ZoneId) -> bool {
        match game.zone(to).last() {
            Some(top) => self.onto.fits(card, top.card),
            None => !self.kings_only || card.rank == Rank::King,
        }
    }

    /// Compare every move the board could offer; returns the legal ones by kind.
    fn check(&self, game: &RuleGame) -> [usize; 4] {
        let [columns, cells, homes, reserves, waste] = [
            ZoneRole::Tableau,
            ZoneRole::Cell,
            ZoneRole::Foundation,
            ZoneRole::Reserve,
            ZoneRole::Waste,
        ]
        .map(|role| zones(game, role));
        let mut seen = [0; 4];
        let expect = |from, to, count: usize, legal: bool| {
            let action = Action::Move {
                from,
                to,
                count: count as u8,
            };
            assert_eq!(game.can_apply(action), legal, "{}: {action:?}", self.id);
            usize::from(legal)
        };
        for &from in columns.iter().chain(&cells).chain(&reserves).chain(&waste) {
            let cards = game.zone(from);
            let Some(last) = cards.last().map(|card| card.card) else {
                continue;
            };
            let on_table = columns.contains(&from);
            for &to in columns.iter().filter(|&&to| to != from) {
                for count in 1..=cards.len() {
                    let moving = &cards[cards.len() - count..];
                    let together = (on_table || count == 1)
                        && moving.iter().all(|card| card.face_up)
                        && self.group.is_none_or(|build| ordered(moving, build));
                    let legal = together && self.lands(game, moving[0].card, to);
                    seen[usize::from(count > 1)] += expect(from, to, count, legal);
                }
            }
            for &to in &homes {
                let next = match game.zone(to).last() {
                    Some(top) => InSuit.fits(top.card, last),
                    None => {
                        last.rank == Rank::Ace
                            && game.spec().zones[to.index()].fixed_suit == Some(last.suit)
                    }
                };
                seen[2] += expect(from, to, 1, self.runs.is_none() && next);
                expect(to, from, 1, false);
            }
            if on_table {
                for &to in &cells {
                    seen[3] += expect(from, to, 1, self.deep || game.zone(to).is_empty());
                }
                // Reserve cards leave but nothing takes their place.
                for &to in &reserves {
                    expect(from, to, 1, false);
                }
            }
        }
        seen
    }

    /// Finished runs are home, whole, and never left on a column.
    fn check_runs(&self, game: &RuleGame) {
        let Some(build) = self.runs else { return };
        for home in zones(game, ZoneRole::Foundation) {
            let cards = game.zone(home);
            assert!(matches!(cards.len(), 0 | 13), "{}", self.id);
            assert!(ordered(cards, build), "{}", self.id);
        }
        for column in zones(game, ZoneRole::Tableau) {
            let cards = game.zone(column);
            assert!(
                cards.last().is_none_or(|card| card.face_up),
                "{}: a hidden card was uncovered",
                self.id
            );
            if let Some(from) = cards.len().checked_sub(13) {
                let tail = &cards[from..];
                assert!(
                    !(tail.iter().all(|card| card.face_up) && ordered(tail, build)),
                    "{}",
                    self.id
                );
            }
        }
    }

    /// No column stays empty while the waste or the stock can fill it.
    fn check_refill(&self, game: &RuleGame) {
        let supply = |role| sizes(game, role).iter().sum::<usize>();
        if self.refill && supply(ZoneRole::Waste) + supply(ZoneRole::Stock) > 0 {
            assert!(
                sizes(game, ZoneRole::Tableau).iter().all(|&n| n > 0),
                "{}",
                self.id
            );
        }
    }

    fn check_rows(&self, game: &RuleGame) {
        let columns = sizes(game, ZoneRole::Tableau);
        let stock: usize = sizes(game, ZoneRole::Stock).iter().sum();
        let legal = stock > 0
            && match self.rows {
                Rows::All | Rows::Occupied => true,
                Rows::WhenFull => columns.iter().all(|&n| n > 0),
                Rows::NotOnKingRuns => zones(game, ZoneRole::Tableau)
                    .iter()
                    .any(|&column| !ends_in_king_run(game.zone(column))),
                Rows::None | Rows::Waste(_) => false,
            };
        assert_eq!(game.can_apply(Action::DealRow), legal, "{}", self.id);
        if !legal {
            return;
        }
        let mut after = game.clone();
        after.apply(Action::DealRow).unwrap();
        let gone: usize = sizes(&after, ZoneRole::Foundation).iter().sum::<usize>()
            - sizes(game, ZoneRole::Foundation).iter().sum::<usize>();
        if gone > 0 || columns.iter().all(|&n| n == 0) {
            return;
        }
        let mut left = stock;
        let expected: Vec<_> = columns
            .iter()
            .zip(zones(game, ZoneRole::Tableau))
            .map(|(&n, column)| {
                let takes = left > 0
                    && match self.rows {
                        Rows::Occupied => n > 0,
                        Rows::NotOnKingRuns => !ends_in_king_run(game.zone(column)),
                        _ => true,
                    };
                left -= usize::from(takes);
                n + usize::from(takes)
            })
            .collect();
        assert_eq!(sizes(&after, ZoneRole::Tableau), expected, "{}", self.id);
        assert_eq!(sizes(&after, ZoneRole::Stock), [left], "{}", self.id);
    }
}

#[test]
fn play_follows_the_written_rules() {
    for case in cases() {
        let mut seen = [0; 4];
        for seed in 0..10_u64 {
            let mut game = start(case.id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let (opening, total) = (game.clone(), all_cards(&game));
            let homes = zones(&game, ZoneRole::Foundation);
            let mut pick = seed + 1;
            for _ in 0..70 {
                for (sum, found) in seen.iter_mut().zip(case.check(&game)) {
                    *sum += found;
                }
                case.check_runs(&game);
                case.check_rows(&game);
                case.check_refill(&game);
                let actions = game.legal_actions();
                if actions.is_empty() || game.outcome() != Outcome::Playing {
                    break;
                }
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                // Cards that can go home do, so that the homes grow.
                let home = actions
                    .iter()
                    .find(|action| matches!(action, Action::Move { to, .. } if homes.contains(to)));
                let action = *home.unwrap_or(&actions[(pick >> 33) as usize % actions.len()]);
                game.apply(action).unwrap();
                save.actions.push(action);
                assert_eq!(all_cards(&game), total, "{}", case.id);
            }
            let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(restored.replay().unwrap(), game, "{}", case.id);
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{}", case.id);
        }
        let expected = [
            true,
            true,
            case.runs.is_none() && !case.sorted,
            case.cells.0 > 0,
        ];
        assert_eq!(seen.map(|n| n > 0), expected, "{}: {seen:?}", case.id);
    }
}

#[test]
fn wastes_turn_over_as_often_as_written() {
    for case in cases() {
        let Rows::Waste(redeals) = case.rows else {
            assert!(!start(case.id, 0).can_apply(Action::Draw), "{}", case.id);
            continue;
        };
        let mut game = start(case.id, 0);
        for pass in 0..=redeals {
            for _ in 0..sizes(&game, ZoneRole::Stock)[0] {
                game.apply(Action::Draw).unwrap();
            }
            assert_eq!(sizes(&game, ZoneRole::Stock), [0]);
            assert_eq!(game.can_apply(Action::Draw), pass < redeals, "{}", case.id);
            if pass < redeals {
                game.apply(Action::Draw).unwrap();
            }
        }
    }
}

/// Play joins that do not break a join, deal when none is left, and count the
/// cards that reach the homes.
fn play_joins(case: &Case, seed: u64) -> usize {
    let mut game = start(case.id, seed);
    let columns = zones(&game, ZoneRole::Tableau);
    for _ in 0..200 {
        let joins = |action: &Action| {
            let Action::Move { from, to, count } = *action else {
                return false;
            };
            let cards = game.zone(from);
            let at = cards.len() - usize::from(count);
            columns.contains(&to)
                && !(at == 0 && game.zone(to).is_empty())
                && (at == 0
                    || !cards[at - 1].face_up
                    || !case.onto.fits(cards[at].card, cards[at - 1].card))
        };
        let actions = game.legal_actions();
        let Some(&action) = actions
            .iter()
            .find(|action| joins(action))
            .or_else(|| actions.iter().find(|action| **action == Action::DealRow))
        else {
            break;
        };
        game.apply(action).unwrap();
        case.check_runs(&game);
    }
    sizes(&game, ZoneRole::Foundation).iter().sum()
}

#[test]
fn whole_runs_go_home_in_the_written_order() {
    for id in [
        "scorpion-tail",
        "farmers-wife",
        "wasp",
        "double-scorpion",
        "wake-robin",
        "fechters-game",
    ] {
        let case = cases().into_iter().find(|case| case.id == id).unwrap();
        let home = (0..400).map(|seed| play_joins(&case, seed)).max();
        assert!(home >= Some(13), "{id}: no run went home");
    }
}

#[test]
fn a_new_row_leaves_runs_from_a_king_alone() {
    let mut skipped = 0;
    for seed in 0..40 {
        let mut game = start("fechters-game", seed);
        for _ in 0..200 {
            let columns = zones(&game, ZoneRole::Tableau);
            // Build on Kings where that is possible, and deal otherwise.
            let on_king = |action: &Action| {
                matches!(*action, Action::Move { from, to, count }
                    if (ends_in_king_run(game.zone(to)) && !ends_in_king_run(game.zone(from)))
                        || (game.zone(to).is_empty() && usize::from(count) < game.zone(from).len()))
            };
            let actions = game.legal_actions();
            let Some(&action) = actions
                .iter()
                .find(|action| on_king(action))
                .or_else(|| actions.iter().find(|action| **action == Action::DealRow))
            else {
                break;
            };
            let kept: Vec<_> = columns
                .iter()
                .filter(|&&column| ends_in_king_run(game.zone(column)))
                .map(|&column| (column, game.zone(column).to_vec()))
                .collect();
            game.apply(action).unwrap();
            if action == Action::DealRow {
                skipped += kept.len();
                for (column, cards) in kept {
                    assert_eq!(game.zone(column), cards);
                }
            }
        }
    }
    assert!(skipped > 0);
}
