//! Games that need a rule of their own, checked against rules written out here
//! rather than against the specs.

mod shared;

use shared::{first_win, start};
use solgame_core::engine::{
    assist::proven_finish, save::SaveGame, Action, CardState, Game as _, IllegalMove, RuleGame,
    WinRule, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

fn piles(game: &RuleGame, role: ZoneRole) -> Vec<Vec<CardState>> {
    let zones = game.spec().zones_of(role);
    zones.iter().map(|&z| game.zone(z).to_vec()).collect()
}

fn heights(game: &RuleGame, role: ZoneRole) -> Vec<usize> {
    piles(game, role).iter().map(Vec::len).collect()
}

/// The written rules of one game: may `run` go on this pile?
struct Written {
    id: &'static str,
    /// Which card lies on which in a column.
    builds: fn(Card, Card) -> bool,
    /// What starts an empty column, given the rank that starts the homes.
    starts_column: fn(Card, Rank) -> bool,
    /// Which card follows which at home.
    home: fn(Card, Card) -> bool,
    /// Which cards of a column move together.
    carries: Carries,
}

#[derive(Clone, Copy, PartialEq)]
enum Carries {
    /// A run built as the columns are.
    Run,
    /// A run in one suit.
    Suited,
    /// Anything that lies on an open card.
    Loose,
    Single,
    /// The last card, or the whole column.
    SingleOrAll,
    /// As many as the empty cells and columns could take one at a time.
    ByCells,
}

fn red_on_black(a: Card, b: Card) -> bool {
    a.suit.is_red() != b.suit.is_red()
}

fn up_in_suit(upper: Card, lower: Card) -> bool {
    upper.suit == lower.suit && upper.rank.value() == lower.rank.value() + 1
}

/// The rank after this one, going from King to Ace.
fn after(rank: Rank) -> u8 {
    rank.value() % 13 + 1
}

/// One rank down in the other colour.
fn down_by_colour(upper: Card, lower: Card) -> bool {
    red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
}

/// How far a suit of Abacus goes from card to card.
fn abacus_step(card: Card) -> u8 {
    match card.suit {
        Suit::Clubs => 1,
        Suit::Spades => 2,
        Suit::Hearts => 3,
        Suit::Diamonds => 4,
    }
}

/// Whether `card` comes right after `before` in its suit's order in Abacus.
fn next_in_abacus(card: Card, before: Card) -> bool {
    card.suit == before.suit
        && (before.rank.value() + abacus_step(card) - 1) % 13 + 1 == card.rank.value()
}

/// Whether the suits follow each other as hearts, clubs, diamonds, spades, hearts.
fn follows(card: Card, before: Card) -> bool {
    use Suit::{Clubs, Diamonds, Hearts, Spades};
    [
        (Hearts, Clubs),
        (Clubs, Diamonds),
        (Diamonds, Spades),
        (Spades, Hearts),
    ]
    .contains(&(before.suit, card.suit))
}

const EQUAL_OR_LOWER: Written = Written {
    id: "dumfries",
    carries: Carries::SingleOrAll,
    builds: |upper, lower| {
        red_on_black(upper, lower)
            && (upper.rank == lower.rank || upper.rank.value() + 1 == lower.rank.value())
    },
    starts_column: |_, _| true,
    home: up_in_suit,
};

const DUKE: Written = Written {
    id: "duke",
    carries: Carries::Run,
    builds: down_by_colour,
    starts_column: |_, _| true,
    home: up_in_suit,
};

/// As Duke, from the rank of the first home, with Aces on Kings there.
const ROUND: Written = Written {
    builds: |upper, lower| red_on_black(upper, lower) && after(upper.rank) == lower.rank.value(),
    home: |upper, lower| upper.suit == lower.suit && after(lower.rank) == upper.rank.value(),
    ..DUKE
};

/// Single cards of any suit, and gaps that stay.
const LUCKY: Written = Written {
    id: "lucky-thirteen",
    carries: Carries::Single,
    builds: |upper, lower| upper.rank.value() + 1 == lower.rank.value(),
    starts_column: |_, _| false,
    home: up_in_suit,
};

const WRITTEN: [Written; 45] = [
    EQUAL_OR_LOWER,
    Written {
        id: "galloway",
        ..EQUAL_OR_LOWER
    },
    Written {
        id: "robin",
        ..EQUAL_OR_LOWER
    },
    Written {
        id: "yukonic-plague",
        carries: Carries::Loose,
        builds: down_by_colour,
        starts_column: |card, _| card.rank == Rank::King,
        home: up_in_suit,
    },
    Written {
        id: "tvetes-grandfather",
        carries: Carries::Loose,
        builds: |upper, lower| up_in_suit(lower, upper),
        starts_column: |card, _| card.rank == Rank::King,
        home: up_in_suit,
    },
    Written {
        id: "abacus",
        carries: Carries::Loose,
        builds: |upper, lower| next_in_abacus(lower, upper),
        starts_column: |_, _| true,
        home: next_in_abacus,
    },
    Written {
        id: "ace-of-hearts",
        carries: Carries::Loose,
        builds: |upper, lower| up_in_suit(lower, upper),
        starts_column: |card, _| card.rank == Rank::King,
        home: |upper, lower| after(lower.rank) == upper.rank.value(),
    },
    Written {
        id: "cascade",
        carries: Carries::ByCells,
        builds: down_by_colour,
        starts_column: |_, _| true,
        home: |upper, lower| down_by_colour(lower, upper),
    },
    Written {
        id: "six-by-six",
        carries: Carries::Suited,
        builds: |upper, lower| upper.rank.value() + 1 == lower.rank.value(),
        starts_column: |_, _| true,
        home: up_in_suit,
    },
    Written {
        id: "following",
        carries: Carries::Run,
        builds: |upper, lower| {
            follows(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |_, _| true,
        home: |upper, lower| follows(upper, lower) && upper.rank.value() == lower.rank.value() + 1,
    },
    Written {
        id: "doorway",
        carries: Carries::Single,
        builds: |upper, lower| upper.rank.value() + 1 == lower.rank.value(),
        starts_column: |_, _| true,
        home: up_in_suit,
    },
    Written {
        id: "nine-across",
        carries: Carries::Run,
        builds: |upper, lower| {
            red_on_black(upper, lower) && after(upper.rank) == lower.rank.value()
        },
        starts_column: |card, base| after(card.rank) == base.value(),
        home: |upper, lower| upper.suit == lower.suit && after(lower.rank) == upper.rank.value(),
    },
    Written {
        id: "agnes-bernauer",
        carries: Carries::Run,
        builds: |upper, lower| {
            red_on_black(upper, lower) && after(upper.rank) == lower.rank.value()
        },
        starts_column: |card, base| after(card.rank) == base.value(),
        home: |upper, lower| upper.suit == lower.suit && after(lower.rank) == upper.rank.value(),
    },
    Written {
        id: "usk",
        carries: Carries::Run,
        builds: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |card, _| card.rank == Rank::King,
        home: |upper, lower| {
            upper.suit == lower.suit && upper.rank.value() == lower.rank.value() + 1
        },
    },
    Written {
        id: "swiss",
        carries: Carries::Run,
        // The Ace counts as fourteen everywhere.
        builds: |upper, lower| {
            let high = |card: Card| (card.rank.value() + 11) % 13;
            red_on_black(upper, lower) && high(upper) + 1 == high(lower)
        },
        starts_column: |card, _| card.rank == Rank::Ace,
        home: |upper, lower| {
            let high = |card: Card| (card.rank.value() + 11) % 13;
            upper.suit == lower.suit && high(upper) == high(lower) + 1
        },
    },
    Written {
        id: "bureau",
        carries: Carries::Run,
        builds: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |_, _| false,
        home: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() == lower.rank.value() + 1
        },
    },
    Written {
        id: "cicely",
        carries: Carries::ByCells,
        builds: |a, b| a.suit == b.suit && a.rank.value().abs_diff(b.rank.value()) == 1,
        starts_column: |_, _| false,
        home: up_in_suit,
    },
    Written {
        id: "tournament",
        carries: Carries::Single,
        builds: |_, _| false,
        starts_column: |_, _| false,
        home: up_in_suit,
    },
    Written {
        id: "kingsdown-eights",
        carries: Carries::Single,
        builds: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |_, _| true,
        home: up_in_suit,
    },
    Written {
        id: "seven-by-seven",
        carries: Carries::ByCells,
        builds: |a, b| a.suit == b.suit && a.rank.value().abs_diff(b.rank.value()) == 1,
        starts_column: |_, _| true,
        home: up_in_suit,
    },
    Written {
        id: "stalactites",
        carries: Carries::Single,
        builds: |_, _| false,
        starts_column: |_, _| false,
        home: |upper, lower| after(lower.rank) == upper.rank.value(),
    },
    Written {
        id: "stalactites-by-twos",
        carries: Carries::Single,
        builds: |_, _| false,
        starts_column: |_, _| false,
        home: |upper, lower| (lower.rank.value() + 1) % 13 + 1 == upper.rank.value(),
    },
    Written {
        id: "spidercells",
        carries: Carries::Run,
        builds: |upper, lower| {
            red_on_black(upper, lower) && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |_, _| true,
        home: |_, _| false,
    },
    Written {
        id: "simon-says",
        carries: Carries::Suited,
        builds: |upper, lower| after(upper.rank) == lower.rank.value(),
        starts_column: |_, _| true,
        home: |_, _| false,
    },
    Written {
        id: "yukon-kings",
        carries: Carries::Loose,
        builds: |upper, lower| {
            red_on_black(upper, lower) && after(upper.rank) == lower.rank.value()
        },
        starts_column: |card, _| card.rank == Rank::King,
        home: |_, _| false,
    },
    Written {
        id: "chelicera",
        carries: Carries::Loose,
        builds: |upper, lower| {
            upper.suit == lower.suit && upper.rank.value() + 1 == lower.rank.value()
        },
        starts_column: |card, _| card.rank == Rank::King,
        home: |_, _| false,
    },
    DUKE,
    LUCKY,
    Written {
        id: "dutchess",
        carries: Carries::SingleOrAll,
        ..ROUND
    },
    Written { id: "gate", ..DUKE },
    Written {
        id: "little-gate",
        ..DUKE
    },
    Written {
        id: "can-can",
        starts_column: |card, _| card.rank == Rank::King,
        ..DUKE
    },
    Written {
        id: "jane",
        starts_column: |card, base| after(card.rank) == base.value(),
        ..ROUND
    },
    Written {
        id: "petal",
        carries: Carries::ByCells,
        builds: down_by_colour,
        ..ROUND
    },
    Written {
        id: "flipper",
        ..DUKE
    },
    Written {
        id: "german-freecell",
        carries: Carries::Single,
        ..DUKE
    },
    Written {
        id: "siegecraft",
        carries: Carries::ByCells,
        starts_column: |_, _| true,
        ..LUCKY
    },
    Written {
        id: "morphy",
        carries: Carries::Single,
        builds: |a, b| {
            red_on_black(a, b)
                && (after(a.rank) == b.rank.value() || after(b.rank) == a.rank.value())
        },
        ..ROUND
    },
    Written {
        id: "mancunian",
        builds: |a, b| a.rank.value().abs_diff(b.rank.value()) == 1,
        ..LUCKY
    },
    Written {
        id: "vincent",
        builds: |upper, lower| up_in_suit(lower, upper),
        starts_column: |card, _| card.rank == Rank::King,
        ..DUKE
    },
    Written {
        id: "belvedere",
        home: |upper, lower| upper.rank.value() == lower.rank.value() + 1,
        ..LUCKY
    },
    Written {
        id: "lucky-piles",
        builds: |a, b| a.suit == b.suit && a.rank.value().abs_diff(b.rank.value()) == 1,
        starts_column: |card, _| card.rank == Rank::King,
        ..LUCKY
    },
    Written {
        id: "fascination-fan",
        builds: down_by_colour,
        ..LUCKY
    },
    Written {
        id: "turncoats",
        builds: |a, b| red_on_black(a, b) && a.rank.value().abs_diff(b.rank.value()) == 1,
        ..LUCKY
    },
    Written {
        id: "simplicity",
        carries: Carries::Single,
        ..ROUND
    },
];

/// `None` while the player has not chosen it yet.
fn first_rank(game: &RuleGame) -> Option<Rank> {
    match game.spec().id.as_str() {
        "agnes-bernauer" | "nine-across" | "dutchess" | "jane" | "petal" | "morphy"
        | "simplicity" => {
            let homes = piles(game, Foundation);
            homes.iter().find_map(|h| h.first()).map(|c| c.card.rank)
        }
        "swiss" => Some(Rank::Two),
        _ => Some(Rank::Ace),
    }
}

#[test]
fn moves_match_the_written_rules() {
    for written in &WRITTEN {
        for seed in 0..6 {
            let mut game = start(written.id, seed);
            for turn in 0..160_usize {
                compare(&game, written);
                let actions = game.legal_actions();
                if actions.is_empty() {
                    break;
                }
                game.apply(actions[(turn * 7 + 3) % actions.len()]).unwrap();
            }
        }
    }
}

fn compare(game: &RuleGame, written: &Written) {
    let spec = game.spec();
    let base = first_rank(game);
    let homes = spec.zones_of(Foundation);
    let two_way = matches!(written.id, "cicely" | "tournament" | "mancunian");
    // Dutchess starts with a card from a reserve to a foundation.
    let opening = written.id == "dutchess" && base.is_none();
    let reserves_left = !piles(game, Reserve).concat().is_empty();
    // In Flipper a card in a cell locks the column below it.
    let (columns, cells) = (spec.zones_of(Tableau), spec.zones_of(Cell));
    let locked = |zone: usize| {
        let column = columns.iter().position(|column| column.index() == zone);
        written.id == "flipper" && column.is_some_and(|i| !game.zone(cells[i]).is_empty())
    };
    let empty = |role, but: usize| {
        let zones = spec.zones_of(role).into_iter();
        zones
            .filter(|&z| z.index() != but && game.zone(z).is_empty())
            .count()
    };
    for from in 0..spec.zones.len() {
        let source = game.zone(ZoneId(from as u16));
        let role = spec.zones[from].role;
        for count in 1..=source.len() {
            let run = &source[source.len() - count..];
            let linked = |link: &dyn Fn(Card, Card) -> bool| {
                run.windows(2).all(|pair| link(pair[1].card, pair[0].card))
            };
            let together = match written.carries {
                Carries::Run | Carries::ByCells => linked(&written.builds),
                Carries::Suited => linked(&|a, b| a.suit == b.suit && (written.builds)(a, b)),
                Carries::Loose => true,
                Carries::Single => count == 1,
                Carries::SingleOrAll => {
                    count == 1 || (count == source.len() && linked(&written.builds))
                }
            };
            let movable = together && run.iter().all(|card| card.face_up);
            let lead = run[0].card;
            for (to, destination) in spec.zones.iter().enumerate() {
                let target = game.zone(ZoneId(to as u16));
                let fits = match (role, destination.role) {
                    (Tableau | Waste | Reserve | Cell | Foundation, Tableau)
                        if role != Foundation || written.id == "nine-across" =>
                    {
                        let room = match written.carries {
                            _ if role != Tableau => 1,
                            // Empty columns stay empty in Cicely.
                            Carries::ByCells if written.id == "cicely" => empty(Cell, to) + 1,
                            Carries::ByCells => (empty(Cell, to) + 1) << empty(Tableau, to),
                            _ => 52,
                        };
                        // In Stalactites a cell only empties to a foundation, and so
                        // it does wherever nothing can be built.
                        let gap_open =
                            written.id != "dutchess" || role == Reserve || !reserves_left;
                        count <= room
                            && (gap_open || !target.is_empty())
                            && target.last().map_or_else(
                                || base.is_some_and(|base| (written.starts_column)(lead, base)),
                                |top| (written.builds)(lead, top.card),
                            )
                    }
                    // The two doors take one rank each.
                    (Tableau | Waste, Cell) if written.id == "doorway" => {
                        let door = spec.zones_of(Cell)[0].index() == to;
                        let rank = if door { Rank::King } else { Rank::Queen };
                        count == 1 && target.is_empty() && lead.rank == rank
                    }
                    (Tableau | Cell, Cell)
                        if matches!(written.id, "german-freecell" | "petal" | "flipper") =>
                    {
                        let place = cells.iter().position(|cell| cell.index() == to).unwrap();
                        let suited = written.id == "german-freecell";
                        count == 1
                            && target.is_empty()
                            && (!suited || lead.suit == Suit::ALL[place])
                    }
                    (Tableau, Cell) => count == 1 && target.is_empty(),
                    (Waste, Cell) => count == 1 && target.is_empty() && written.id == "cascade",
                    (from, Foundation) if from != Stock && (from != Foundation || two_way) => {
                        let place = homes.iter().position(|home| home.index() == to).unwrap();
                        let down = two_way && place >= 4;
                        let start = if down { Some(Rank::King) } else { base };
                        let one_home = written.id == "ace-of-hearts";
                        count == 1
                            && destination.fixed_suit.is_none_or(|s| s == lead.suit)
                            && target.len() < if one_home { 52 } else { 13 }
                            && match target.last() {
                                None if one_home => {
                                    lead.rank == Rank::Ace && lead.suit == Suit::Hearts
                                }
                                None => start.is_none_or(|start| lead.rank == start),
                                Some(top) if down => (written.home)(top.card, lead),
                                Some(top) => (written.home)(lead, top.card),
                            }
                    }
                    _ => false,
                };
                let action = Action::Move {
                    from: ZoneId(from as u16),
                    count: count as u8,
                    to: ZoneId(to as u16),
                };
                assert_eq!(
                    game.can_apply(action),
                    from != to
                        && movable
                        && fits
                        && !(locked(from) || locked(to))
                        && (!opening || (role, destination.role) == (Reserve, Foundation))
                        && !game.is_won(),
                    "{}: {action:?}",
                    written.id
                );
            }
        }
    }
}

#[test]
fn openings_match_the_written_rules() {
    let game = start("agnes-bernauer", 4);
    assert_eq!(heights(&game, Tableau), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(heights(&game, Reserve), [1; 7]);
    assert_eq!(heights(&game, Stock), [16]);
    assert_eq!(heights(&game, Foundation).iter().sum::<usize>(), 1);

    let game = start("swiss", 4);
    assert_eq!(heights(&game, Tableau), [1, 2, 3, 4, 5, 4, 3, 2, 1]);
    assert_eq!(heights(&game, Stock), [27]);
    for column in piles(&game, Tableau) {
        let open = column.iter().filter(|card| card.face_up).count();
        assert!(open == 1 && column.last().unwrap().face_up);
    }

    let game = start("bureau", 4);
    assert_eq!(heights(&game, Tableau), [4; 13]);
    assert_eq!(heights(&game, Stock), [52]);
    assert_eq!(heights(&game, Foundation), [0; 8]);
    for column in piles(&game, Tableau) {
        let open: Vec<_> = column.iter().map(|card| card.face_up).collect();
        assert_eq!(open, [false, true, false, true]);
    }
}

/// Cards and open cards of every column, and the cards of the stock.
#[test]
fn yukon_and_klondike_relatives_open_as_written() {
    let stairs = |n: usize, open: fn(usize) -> usize| -> Vec<_> {
        (1..=n).map(|height| (height, open(height))).collect()
    };
    let hill = [(1, 1), (7, 5), (9, 5), (11, 5), (10, 5), (8, 5), (6, 5)];
    let plague = [(1, 1), (4, 2), (5, 3), (6, 4), (7, 5), (8, 6), (8, 6)];
    for (id, columns, stock) in [
        ("yukonic-plague", plague.to_vec(), 0),
        ("tvetes-grandfather", hill.to_vec(), 0),
        ("abacus", stairs(7, |height| height), 20),
        ("ace-of-hearts", stairs(7, |height| height), 24),
        ("cascade", vec![(5, 5); 7], 17),
        ("six-by-six", vec![(6, 6); 6], 16),
        ("following", vec![(1, 1); 6], 46),
        ("doorway", vec![(1, 1); 5], 47),
        ("nine-across", stairs(9, |_| 1), 7),
        ("dumfries", vec![(1, 1); 8], 43),
        ("galloway", vec![(1, 1); 7], 44),
        ("robin", vec![(1, 1); 12], 39),
    ] {
        let game = start(id, 4);
        let dealt = piles(&game, Tableau);
        assert_eq!(dealt.len(), columns.len(), "{id}");
        for (column, (height, open)) in dealt.iter().zip(columns) {
            let faces: Vec<_> = column.iter().map(|card| card.face_up).collect();
            let expected: Vec<_> = (0..height).map(|i| i + open >= height).collect();
            assert_eq!(faces, expected, "{id}");
        }
        assert_eq!(heights(&game, Stock).iter().sum::<usize>(), stock, "{id}");
        let one_home = id == "ace-of-hearts";
        let homes = if one_home { 1 } else { 4 };
        let started = usize::from(id == "abacus");
        assert_eq!(heights(&game, Foundation), vec![started; homes], "{id}");
        let waste = matches!(id, "dumfries" | "galloway" | "robin");
        let on_waste: usize = heights(&game, Waste).iter().sum();
        assert_eq!(on_waste, usize::from(waste), "{id}");
    }
    assert_eq!(heights(&start("yukonic-plague", 4), Reserve), [13]);
}

/// What lies where at the start: columns, their open cards, stock, homes, reserves,
/// cells and waste.
#[test]
fn canfield_and_freecell_relatives_open_as_written() {
    let tuxedo = [8, 7, 7, 8, 7, 7, 8];
    let fans = [vec![3; 17], vec![1]].concat();
    let none = Vec::new;
    for (id, columns, open, stock, homes, reserves, others) in [
        ("dutchess", vec![1; 4], 1, 36, 0, vec![3; 4], 0),
        ("duke", vec![1; 4], 1, 36, 0, vec![3; 4], 0),
        ("gate", vec![1; 8], 1, 34, 0, vec![5; 2], 0),
        ("little-gate", vec![1; 4], 1, 38, 0, vec![5; 2], 0),
        (
            "can-can",
            [vec![4; 10], vec![3; 3]].concat(),
            4,
            0,
            0,
            vec![1; 3],
            0,
        ),
        ("jane", vec![1, 2, 3, 4, 5, 6, 7], 1, 15, 1, vec![1; 7], 1),
        ("petal", vec![6, 6, 6, 6, 5, 5, 5, 5], 6, 0, 4, none(), 4),
        ("flipper", tuxedo.to_vec(), 8, 0, 0, none(), 0),
        (
            "german-freecell",
            vec![8, 8, 8, 7, 7, 7, 7],
            8,
            0,
            0,
            none(),
            0,
        ),
        ("siegecraft", vec![6; 8], 6, 0, 4, none(), 0),
        (
            "morphy",
            vec![6, 6, 5, 5, 5, 5, 5, 5, 5, 5],
            6,
            0,
            0,
            none(),
            0,
        ),
        (
            "mancunian",
            vec![7, 7, 7, 7, 6, 6, 6, 6],
            7,
            0,
            0,
            none(),
            0,
        ),
        ("vincent", vec![3; 8], 3, 28, 0, none(), 0),
        ("belvedere", vec![3; 8], 3, 27, 1, none(), 0),
        ("lucky-thirteen", vec![4; 13], 4, 0, 0, none(), 0),
        ("lucky-piles", vec![4; 13], 4, 0, 0, none(), 0),
        ("fascination-fan", fans, 1, 0, 0, none(), 0),
        ("turncoats", vec![1; 12], 1, 40, 0, none(), 0),
        ("simplicity", vec![1; 12], 1, 39, 1, none(), 0),
    ] {
        for seed in 0..5 {
            let game = start(id, seed);
            assert_eq!(heights(&game, Tableau), columns, "{id}");
            for column in piles(&game, Tableau) {
                let covered = column.len().saturating_sub(open);
                let hidden = column.iter().filter(|card| !card.face_up).count();
                assert_eq!(hidden, covered, "{id}");
            }
            assert_eq!(heights(&game, Stock).iter().sum::<usize>(), stock, "{id}");
            assert_eq!(heights(&game, Reserve), reserves, "{id}");
            let beside: usize = [Cell, Waste]
                .map(|role| heights(&game, role))
                .concat()
                .iter()
                .sum();
            assert_eq!(beside, others, "{id}");
            let started = piles(&game, Foundation).concat();
            assert_eq!(started.len(), homes, "{id}");
            assert!(started
                .iter()
                .all(|card| card.card.rank == started[0].card.rank));
            if matches!(id, "siegecraft" | "belvedere") {
                assert_eq!(started[0].card.rank, Rank::Ace);
            }
            // Bristol and its relatives put Kings at the bottom.
            if matches!(id, "vincent" | "belvedere") {
                for column in piles(&game, Tableau) {
                    let kings = column
                        .iter()
                        .filter(|card| card.card.rank == Rank::King)
                        .count();
                    assert!(column[..kings]
                        .iter()
                        .all(|card| card.card.rank == Rank::King));
                }
            }
        }
    }
}

/// Play this many legal moves, looking at the board after each one.
fn stroll(id: &str, seed: u64, moves: usize, mut look: impl FnMut(&RuleGame, &RuleGame)) {
    let mut game = start(id, seed);
    for turn in 0..moves {
        let actions = game.legal_actions();
        if actions.is_empty() {
            break;
        }
        let before = game.clone();
        game.apply(actions[(turn * 7 + 3) % actions.len()]).unwrap();
        look(&before, &game);
    }
}

#[test]
fn dutchess_starts_with_a_reserve_card() {
    for seed in 0..10 {
        let mut game = start("dutchess", seed);
        assert_eq!(game.legal_actions().len(), 4, "one top of each reserve");
        assert!(!game.can_apply(Action::Draw));
        let first = game.legal_actions()[0];
        game.apply(first).unwrap();
        assert!(game.can_apply(Action::Draw));
        game.undo();
        assert!(!game.can_apply(Action::Draw));
    }
}

#[test]
fn gates_fill_every_gap_from_the_fuller_post_and_then_from_the_waste() {
    let (mut from_posts, mut from_waste) = (0, 0);
    for (id, seed) in ["gate", "little-gate"]
        .iter()
        .flat_map(|id| (0..40).map(move |s| (id, s)))
    {
        let mut game = start(id, seed);
        for turn in 0..120_usize {
            let actions = game.legal_actions();
            if actions.is_empty() {
                break;
            }
            let action = actions[(turn * 7 + 3) % actions.len()];
            let (posts, waste) = (piles(&game, Reserve), piles(&game, Waste).concat());
            let Action::Move { from, count, .. } = action else {
                game.apply(action).unwrap();
                continue;
            };
            let gap = game.spec().zones[from.index()].role == Tableau
                && game.zone(from).len() == usize::from(count);
            game.apply(action).unwrap();
            if gap {
                let fuller = &posts[usize::from(posts[1].len() > posts[0].len())];
                let next = fuller.last().or(waste.last()).map(|state| state.card);
                assert_eq!(
                    game.zone(from).first().map(|state| state.card),
                    next,
                    "{id}"
                );
                from_posts += usize::from(!fuller.is_empty());
                from_waste += usize::from(fuller.is_empty() && next.is_some());
            }
        }
    }
    assert!(
        from_posts > 20 && from_waste > 5,
        "{from_posts} {from_waste}"
    );
}

#[test]
fn jane_shows_the_next_card_and_turncoats_fills_gaps_from_the_stock() {
    let (mut turned, mut filled) = (0, 0);
    for seed in 0..40 {
        stroll("jane", seed, 100, |before, after| {
            let [old, new] = [before, after].map(|game| piles(game, Stock).concat());
            assert!(new.is_empty() || heights(after, Waste) == [1]);
            if old.len() == new.len() + 1 && heights(after, Reserve) == heights(before, Reserve) {
                assert_eq!(piles(after, Waste)[0][0].card, old.last().unwrap().card);
                turned += 1;
            }
        });
        stroll("turncoats", seed, 100, |before, after| {
            assert!(!after.can_apply(Action::Draw) && !after.can_apply(Action::DealRow));
            let left = heights(after, Stock)[0];
            assert!(left == 0 || !heights(after, Tableau).contains(&0));
            filled += heights(before, Stock)[0] - left;
        });
    }
    assert!(turned > 10 && filled > 100, "{turned} {filled}");
}

#[test]
fn flipper_turns_the_last_card_down_below_a_card_in_a_cell() {
    let mut turned = 0;
    for seed in 0..10 {
        stroll("flipper", seed, 100, |_, game| {
            let columns = piles(game, Tableau);
            for (column, cell) in columns.iter().zip(heights(game, Cell)) {
                let down: Vec<_> = column.iter().map(|card| !card.face_up).collect();
                let expected: Vec<_> = (1..=column.len())
                    .map(|place| cell > 0 && place == column.len())
                    .collect();
                assert_eq!(down, expected);
                turned += cell;
            }
        });
    }
    assert!(turned > 50, "{turned}");
}

#[test]
fn fascination_fan_is_shuffled_six_times() {
    let mut game = start("fascination-fan", 3);
    for redeal in 0..6 {
        let before = piles(&game, Tableau);
        game.apply(Action::Redeal).unwrap();
        let after = piles(&game, Tableau);
        assert_ne!(faces(&before), faces(&after), "{redeal}");
        let fans = [vec![3; 17], vec![1]].concat();
        assert_eq!(heights(&game, Tableau), fans);
        assert!(after
            .iter()
            .all(|fan| fan.iter().filter(|card| card.face_up).count() == 1));
    }
    assert!(!game.can_apply(Action::Redeal));
}

#[test]
fn abacus_starts_each_suit_on_the_rank_of_its_step() {
    let first: Vec<_> = piles(&start("abacus", 6), Foundation)
        .concat()
        .iter()
        .map(|state| (state.card.rank.value(), abacus_step(state.card)))
        .collect();
    assert_eq!(first, [(1, 1), (2, 2), (3, 3), (4, 4)]);
}

#[test]
fn six_by_six_deals_onto_the_first_column_even_when_it_is_empty() {
    let written = WRITTEN.iter().find(|written| written.id == "six-by-six");
    let mut game = wins("six-by-six", 38, written.unwrap().builds, 6).unwrap();
    let (mut empty, mut rows) = (0, 0);
    // Look at every position of a won game, from the end.
    while game.undo() {
        let mut expected = faces(&piles(&game, Tableau));
        let next = piles(&game, Stock).concat().last().map(|state| state.card);
        assert_eq!(game.can_apply(Action::DealRow), next.is_some());
        let Some(next) = next else { continue };
        empty += usize::from(expected[0].is_empty());
        rows += 1;
        let mut dealt = game.clone();
        dealt.apply(Action::DealRow).unwrap();
        expected[0].push(next);
        assert_eq!(faces(&piles(&dealt, Tableau)), expected);
    }
    assert!(empty > 0 && rows > 0, "{empty} of {rows}");
}

#[test]
fn the_next_card_turns_up_as_soon_as_the_waste_is_played() {
    let mut turned = 0;
    for seed in 0..10 {
        let mut game = start("dumfries", seed);
        while let Some(action) = game.legal_actions().into_iter().find(
            |action| matches!(action, Action::Move { from, .. } if *from == game.spec().zones_of(Waste)[0]),
        ) {
            let next = piles(&game, Stock).concat().last().map(|state| state.card);
            game.apply(action).unwrap();
            let waste = piles(&game, Waste).concat();
            assert_eq!(waste.last().map(|state| state.card), next);
            assert!(waste.iter().all(|state| state.face_up));
            turned += 1;
        }
        assert!(!game.can_apply(Action::Draw) && !game.can_apply(Action::DealRow));
    }
    assert!(turned > 10, "{turned}");
}

/// First the hidden cards row by row, then the open ones, while there are any.
#[test]
fn tvetes_grandfather_is_dealt_again_like_the_first_time() {
    let hidden = [0, 2, 4, 6, 5, 3, 1];
    let open = [1, 5, 5, 5, 5, 5, 5];
    let mut short = 0;
    for seed in 0..40 {
        let mut game = start("tvetes-grandfather", seed);
        for redeal in 1..=2 {
            for turn in 0..60_usize {
                let actions = game.legal_actions();
                let homes = game.spec().zones_of(Foundation);
                let home = actions
                    .iter()
                    .find(|a| matches!(a, Action::Move { to, .. } if homes.contains(to)));
                let action = *home.unwrap_or(&actions[(turn * 5) % actions.len()]);
                if action != Action::Redeal {
                    game.apply(action).unwrap();
                }
            }
            let mut left: usize = heights(&game, Tableau).iter().sum();
            game.apply(Action::Redeal).unwrap();
            let mut expected = [(0, 0); 7];
            for (shape, face_up) in [(hidden, false), (open, true)] {
                for row in 0..6 {
                    for (column, &most) in expected.iter_mut().zip(&shape) {
                        if row < most && left > 0 {
                            left -= 1;
                            column.0 += 1;
                            column.1 += usize::from(face_up);
                        }
                    }
                }
            }
            for (column, (height, open)) in piles(&game, Tableau).iter().zip(expected) {
                // The last card of a column is always open.
                let open = open.max(height.min(1));
                let faces: Vec<_> = column.iter().map(|card| card.face_up).collect();
                let written: Vec<_> = (0..height).map(|i| i + open >= height).collect();
                assert_eq!(faces, written, "deal {seed}, redeal {redeal}");
            }
            short += usize::from(expected != [1, 5, 5, 5, 5, 5, 5].map(|n| (n, n)));
        }
        assert_eq!(game.check(Action::Redeal), Err(IllegalMove::NoRedeals));
    }
    assert!(short > 10, "{short}");
}

#[test]
fn agnes_bernauer_deals_the_stock_onto_its_reserves() {
    let mut game = start("agnes-bernauer", 2);
    for (left, reserves) in [(9, [2; 7]), (2, [3; 7]), (0, [4, 4, 3, 3, 3, 3, 3])] {
        game.apply(Action::DealRow).unwrap();
        assert_eq!(heights(&game, Stock), [left]);
        assert_eq!(heights(&game, Reserve), reserves);
    }
    assert!(piles(&game, Reserve)
        .concat()
        .iter()
        .all(|card| card.face_up));
    assert!(game.apply(Action::DealRow).is_err());
}

/// The columns of a redeal by rows, worked out one card at a time.
fn by_rows(cards: &[Card], shape: &[usize]) -> Vec<Vec<Card>> {
    let mut cards = cards.iter();
    let mut columns = vec![Vec::new(); shape.len()];
    for row in 0..8 {
        for (column, &height) in columns.iter_mut().zip(shape) {
            if row < height {
                column.extend(cards.next());
            }
        }
    }
    columns
}

fn faces(piles: &[Vec<CardState>]) -> Vec<Vec<Card>> {
    let face = |pile: &Vec<CardState>| pile.iter().map(|state| state.card).collect();
    piles.iter().map(face).collect()
}

#[test]
fn usk_gathers_its_columns_once_and_deals_them_in_order() {
    const SHAPE: [usize; 10] = [8, 8, 8, 7, 6, 5, 4, 3, 2, 1];
    for seed in 0..12 {
        let mut game = start("usk", seed);
        assert_eq!(heights(&game, Tableau), SHAPE);
        let mut save = SaveGame::new(game.deal_id());
        for turn in 0..25_usize {
            let moves: Vec<_> = game
                .legal_actions()
                .into_iter()
                .filter(|&action| action != Action::Redeal)
                .collect();
            let Some(&action) = moves.get((turn * 5) % moves.len().max(1)) else {
                break;
            };
            game.apply(action).unwrap();
            save.actions.push(action);
        }
        let before = game.clone();
        let gathered = faces(&piles(&game, Tableau)).concat();
        assert!(game.legal_actions().contains(&Action::Redeal));
        game.apply(Action::Redeal).unwrap();
        save.actions.push(Action::Redeal);
        assert_eq!(faces(&piles(&game, Tableau)), by_rows(&gathered, &SHAPE));
        assert_eq!(game.check(Action::Redeal), Err(IllegalMove::NoRedeals));
        assert!(!game.legal_actions().contains(&Action::Redeal));

        let saved = SaveGame::decode(&save.encode().unwrap()).unwrap();
        assert_eq!(saved.replay().unwrap().view(), game.view());
        assert!(game.undo());
        assert_eq!(game.view(), before.view());
        assert!(game.can_apply(Action::Redeal));
    }
}

#[test]
fn stocks_deal_four_cards_to_a_pile_at_a_time() {
    for (id, role, first, rows) in [
        ("cicely", Tableau, 4, 2),
        ("tournament", Tableau, 4, 3),
        ("kingsdown-eights", Reserve, 4, 2),
    ] {
        let mut game = start(id, 5);
        let piles_before = heights(&game, role);
        assert!(piles_before.iter().all(|&height| height == first), "{id}");
        for row in 1..=rows {
            let stock: Vec<_> = piles(&game, Stock).concat().iter().rev().copied().collect();
            game.apply(Action::DealRow).unwrap();
            for (pile, dealt) in piles(&game, role).iter().zip(stock.chunks(4)) {
                assert_eq!(pile.len(), first + 4 * row, "{id}");
                let added: Vec<_> = pile[pile.len() - 4..].iter().map(|c| c.card).collect();
                let next: Vec<_> = dealt.iter().map(|c| c.card).collect();
                assert_eq!(added, next, "{id}");
                assert!(pile.iter().all(|card| card.face_up), "{id}");
            }
        }
        assert_eq!(heights(&game, Stock), [0], "{id}");
        assert!(!game.can_apply(Action::DealRow), "{id}");
    }
}

#[test]
fn tournament_starts_with_an_ace_or_king_in_a_cell() {
    for seed in 0..400 {
        let game = start("tournament", seed);
        let cells = piles(&game, Cell).concat();
        assert_eq!(cells.len(), 8);
        assert!(cells
            .iter()
            .any(|state| matches!(state.card.rank, Rank::Ace | Rank::King)));
        let mut copies = std::collections::HashMap::new();
        for zone in 0..game.spec().zones.len() {
            for state in game.zone(ZoneId(zone as u16)) {
                *copies.entry(state.card).or_insert(0) += 1;
            }
        }
        assert!(copies.len() == 52 && copies.values().all(|&n| n == 2));
    }
}

#[test]
fn tournament_fills_a_gap_and_gathers_whole_columns() {
    let (mut fills, mut redeals) = (0, 0);
    for seed in 0..60 {
        let mut game = start("tournament", seed);
        for _ in 0..200 {
            let columns = faces(&piles(&game, Tableau));
            let stock: Vec<_> = piles(&game, Stock)
                .concat()
                .iter()
                .rev()
                .map(|c| c.card)
                .collect();
            // Empty the shortest column first, and deal when nothing else is left.
            let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
            let order = |action: &Action| match *action {
                Action::Move { from, .. } if role(from) == Tableau => game.zone(from).len(),
                Action::Move { from, .. } if role(from) == Cell => 0,
                Action::Move { .. } => 1000,
                _ => 100,
            };
            let Some(action) = game.legal_actions().into_iter().min_by_key(order) else {
                break;
            };
            assert_eq!(
                game.can_apply(Action::Redeal),
                stock.is_empty() && game.redeals_used() < 2
            );
            game.apply(action).unwrap();
            let after = faces(&piles(&game, Tableau));
            match action {
                Action::Redeal => {
                    let gathered = columns.concat();
                    let mut dealt = gathered.chunks(4);
                    for column in &after {
                        assert_eq!(column, dealt.next().unwrap_or_default());
                    }
                    let left: Vec<_> = piles(&game, Stock).concat();
                    assert!(left.iter().all(|card| !card.face_up));
                    let left: Vec<_> = left.iter().rev().map(|c| c.card).collect();
                    assert_eq!(left, dealt.collect::<Vec<_>>().concat());
                    redeals += 1;
                }
                Action::Move { from, .. } => {
                    let zones = game.spec().zones_of(Tableau);
                    let Some(column) = zones.iter().position(|&zone| zone == from) else {
                        continue;
                    };
                    if columns[column].len() == 1 {
                        assert_eq!(after[column], stock[..stock.len().min(4)]);
                        fills += 1;
                    }
                }
                _ => {}
            }
        }
    }
    assert!(fills > 10 && redeals > 10, "{fills} {redeals}");
}

#[test]
fn seven_by_seven_gathers_the_cells_first_and_fills_them_last() {
    for seed in 0..12 {
        let mut game = start("seven-by-seven", seed);
        assert_eq!(heights(&game, Tableau), [7; 7]);
        assert_eq!(heights(&game, Cell), [1; 3]);
        for redeal in 1..=2 {
            for turn in 0..15_usize {
                let actions = game.legal_actions();
                let action = actions[(turn * 5) % actions.len()];
                if action != Action::Redeal {
                    game.apply(action).unwrap();
                }
            }
            let cells = faces(&piles(&game, Cell)).concat();
            let gathered = [cells, faces(&piles(&game, Tableau)).concat()].concat();
            game.apply(Action::Redeal).unwrap();
            let on_columns = gathered.len().min(49);
            let columns = by_rows(&gathered[..on_columns], &[7; 7]);
            assert_eq!(faces(&piles(&game, Tableau)), columns);
            assert_eq!(faces(&piles(&game, Cell)).concat(), gathered[on_columns..]);
            assert_eq!(game.redeals_used(), redeal);
        }
        assert_eq!(game.check(Action::Redeal), Err(IllegalMove::NoRedeals));
    }
}

#[test]
fn chelicera_fills_a_gap_with_three_cards_while_the_stock_lasts() {
    let mut fills = 0;
    for seed in 0..200 {
        let mut game = start("chelicera", seed);
        assert_eq!(heights(&game, Tableau), [4, 4, 4, 4, 7, 7, 7]);
        for _ in 0..60 {
            let stock: Vec<_> = piles(&game, Stock)
                .concat()
                .iter()
                .rev()
                .map(|c| c.card)
                .collect();
            // Whole columns first, to make gaps.
            let actions = game.legal_actions();
            let whole = |action: &&Action| match **action {
                Action::Move { from, count, .. } => game.zone(from).len() == usize::from(count),
                _ => false,
            };
            let Some(&action) = actions.iter().find(whole).or(actions.first()) else {
                break;
            };
            let Action::Move { from, count, .. } = action else {
                panic!("the stock cannot be dealt: {action:?}");
            };
            let gap = game.zone(from).len() == usize::from(count);
            game.apply(action).unwrap();
            if gap {
                let filled: Vec<_> = game.zone(from).iter().map(|c| c.card).collect();
                assert_eq!(filled, stock[..stock.len().min(3)]);
                fills += usize::from(!filled.is_empty());
            }
        }
    }
    assert!(fills > 50, "{fills}");
}

/// What a position is worth to the player below: cards at home or in finished
/// columns, cards that lie in order, open cards and empty cells and columns.
fn worth(game: &RuleGame, builds: fn(Card, Card) -> bool) -> i64 {
    let spec = game.spec();
    let mut worth = 0;
    for (i, zone) in spec.zones.iter().enumerate() {
        let pile = game.zone(ZoneId(i as u16));
        worth += match zone.role {
            Foundation => 20 * pile.len() as i64,
            // Low cards deep down in a pile that nothing can be built on hold up the homes.
            Reserve => pile
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    -((pile.len() - 1 - i) as i64) * i64::from(14 - c.card.rank.value()) / 6
                })
                .sum(),
            Cell if pile.is_empty() => 15,
            Tableau if pile.is_empty() => 10,
            Tableau => {
                let mut value = if pile[0].card.rank == Rank::King {
                    6
                } else {
                    0
                };
                for pair in pile.windows(2) {
                    let (below, above) = (pair[0], pair[1]);
                    if !below.face_up {
                        value -= 10;
                    } else if builds(above.card, below.card) {
                        value += 8;
                    } else if above.card.rank > below.card.rank {
                        value -= 3;
                    }
                }
                value
            }
            // Dealing a row buries what is there, so it is no gain in itself.
            Stock if spec.deal_row.is_some() => -20 * i64::from(game.redeals_used()),
            Stock => -(pile.len() as i64),
            _ => 0,
        };
    }
    worth
}

/// A player that follows the most promising lines side by side.
fn wins(id: &str, seed: u64, builds: fn(Card, Card) -> bool, width: usize) -> Option<RuleGame> {
    first_win(start(id, seed), 500, width, |game| worth(game, builds))
}

/// Seeds that the player above wins while it follows few lines.
#[test]
fn every_game_can_be_won() {
    for (id, seed, width) in [
        ("agnes-bernauer", 8, 10),
        ("usk", 12, 10),
        ("swiss", 28, 10),
        ("bureau", 36, 10),
        ("cicely", 30, 10),
        ("tournament", 49, 15),
        ("kingsdown-eights", 9, 15),
        ("seven-by-seven", 9, 3),
        ("stalactites", 20, 3),
        ("stalactites-by-twos", 11, 3),
        ("spidercells", 7, 10),
        ("simon-says", 2, 20),
        ("yukon-kings", 1, 3),
        ("chelicera", 3, 3),
        ("yukonic-plague", 0, 3),
        ("tvetes-grandfather", 17, 3),
        ("abacus", 1, 3),
        ("ace-of-hearts", 6, 3),
        ("cascade", 0, 3),
        ("six-by-six", 2, 10),
        ("following", 1, 3),
        ("doorway", 2, 3),
        ("nine-across", 34, 3),
        ("galloway", 2, 100),
        ("dutchess", 3, 10),
        ("duke", 0, 10),
        ("gate", 3, 10),
        ("little-gate", 69, 10),
        ("can-can", 0, 10),
        ("jane", 4, 10),
        ("petal", 2, 10),
        ("flipper", 2, 10),
        ("german-freecell", 57, 10),
        ("siegecraft", 2, 3),
        ("morphy", 1, 10),
        ("mancunian", 2, 10),
        ("vincent", 7, 10),
        ("belvedere", 1, 10),
        ("lucky-thirteen", 4, 200),
        ("lucky-piles", 61, 10),
        ("fascination-fan", 0, 10),
        ("turncoats", 7, 10),
        ("simplicity", 0, 10),
    ] {
        let written = WRITTEN.iter().find(|written| written.id == id).unwrap();
        // Any card may be built on in Simon Says, but only suits in order finish it.
        let builds = match id {
            "simon-says" => |upper: Card, lower: Card| {
                upper.suit == lower.suit && upper.rank.value() + 1 == lower.rank.value()
            },
            // An equal card is only a stopgap.
            "galloway" => down_by_colour,
            _ => written.builds,
        };
        let mut won = wins(id, seed, builds, width).unwrap_or_else(|| panic!("{id}"));
        // Auto finds the end by itself where the columns are the goal.
        if matches!(won.spec().win, WinRule::SortedColumns(_)) {
            assert!(won.undo());
            let plan = proven_finish(&won).unwrap_or_else(|| panic!("{id}"));
            for action in plan {
                won.apply(action).unwrap();
            }
            assert!(won.is_won(), "{id}");
        }
    }
}
