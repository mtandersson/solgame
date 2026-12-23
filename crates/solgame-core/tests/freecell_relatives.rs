//! Openings, building rules, cells and homes of the FreeCell relatives added in
//! #869, checked against rules written out here rather than against the specs.
use solgame_core::engine::{
    registry, save::SaveGame, Action, Game as _, Outcome, RuleGame, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank, Suit};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Build {
    Alternating,
    Suit,
    OtherSuit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gap {
    Any,
    Kings,
    /// One rank below the first cards of the homes.
    BelowBase,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Home {
    /// Ace to King in suit.
    Plain,
    /// From a dealt Ace to the second King.
    Twice,
    /// Alternating colours, one home per colour of the first Ace.
    Colours,
    /// The first card home chooses the first rank of all homes.
    Chosen,
    /// Three homes are started by the deal.
    Beak,
}

struct Case {
    id: &'static str,
    heights: Vec<usize>,
    /// Cells, and how many of them start with a card.
    cells: (usize, usize),
    homes: usize,
    build: Build,
    gap: Gap,
    /// Runs of any length move, whatever the cells hold.
    free_runs: bool,
    home: Home,
}

fn cases() -> Vec<Case> {
    use Build::*;
    use Gap::*;
    let case = |id, heights: &[(usize, usize)], cells, homes, build, gap| Case {
        id,
        heights: heights
            .iter()
            .flat_map(|&(n, height)| vec![height; n])
            .collect(),
        cells,
        homes,
        build,
        gap,
        free_runs: false,
        home: Home::Plain,
    };
    let eight = [(4, 7), (4, 6)];
    let bath = [
        (1, 1),
        (1, 2),
        (1, 3),
        (1, 4),
        (1, 5),
        (1, 6),
        (1, 7),
        (3, 8),
    ];
    let tuxedo = [(1, 8), (2, 7), (1, 8), (2, 7), (1, 8)];
    let penguin = |id, cells| Case {
        free_runs: true,
        home: Home::Beak,
        ..case(id, &[(7, 7)], (cells, 0), 4, Suit, BelowBase)
    };
    vec![
        case("bakers-two-deck", &[(4, 11), (6, 10)], (8, 0), 8, Suit, Any),
        case("bath", &bath, (2, 0), 4, Alternating, Kings),
        case("challenge-freecell", &eight, (4, 0), 4, Alternating, Any),
        case(
            "super-challenge-freecell",
            &eight,
            (4, 0),
            4,
            Alternating,
            Kings,
        ),
        case(
            "chinese-freecell",
            &[(1, 8), (10, 7)],
            (4, 0),
            6,
            OtherSuit,
            Kings,
        ),
        Case {
            home: Home::Twice,
            ..case("double-freecell", &[(10, 10)], (6, 0), 4, Alternating, Any)
        },
        case("double-sea-towers", &[(11, 9)], (9, 5), 8, Suit, Any),
        case("eight-on", &[(4, 6), (4, 5)], (8, 8), 4, Suit, Kings),
        case("four-by-ten", &[(4, 13)], (10, 0), 4, Alternating, Any),
        Case {
            home: Home::Colours,
            ..case("halfcell", &eight, (4, 0), 2, Alternating, Any)
        },
        case("repair", &[(10, 10)], (4, 4), 8, Alternating, Any),
        Case {
            home: Home::Chosen,
            ..case("selective-freecell", &eight, (4, 0), 4, Alternating, Any)
        },
        case(
            "six-by-four",
            &[(4, 9), (2, 8)],
            (4, 0),
            4,
            Alternating,
            Any,
        ),
        case("two-cell", &eight, (2, 0), 4, Alternating, Any),
        case("three-cell", &eight, (3, 0), 4, Alternating, Any),
        case("ten-by-one", &[(2, 6), (8, 5)], (1, 0), 4, Alternating, Any),
        Case {
            free_runs: true,
            ..case("tuxedo", &tuxedo, (7, 0), 4, Suit, Kings)
        },
        penguin("penguin", 7),
        penguin("opus", 5),
        case(
            "freecell-duplex",
            &[(8, 9), (4, 8)],
            (8, 0),
            8,
            Alternating,
            Any,
        ),
    ]
}

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

fn zones(game: &RuleGame, role: ZoneRole) -> Vec<ZoneId> {
    game.spec().zones_of(role)
}

fn all_cards(game: &RuleGame) -> usize {
    game.view().zones.iter().map(|zone| zone.cards.len()).sum()
}

/// First rank of the homes, once a card lies there.
fn base(game: &RuleGame) -> Option<u8> {
    zones(game, ZoneRole::Foundation)
        .iter()
        .find_map(|&home| game.zone(home).first())
        .map(|card| card.card.rank.value())
}

fn before(rank: u8) -> u8 {
    (rank + 11) % 13 + 1
}

impl Case {
    fn fits(&self, card: Card, on: Card) -> bool {
        let wraps = matches!(self.home, Home::Chosen | Home::Beak);
        let (rank, under) = (card.rank.value(), on.rank.value());
        (rank + 1 == under || wraps && rank == 13 && under == 1)
            && match self.build {
                Build::Alternating => card.suit.is_red() != on.suit.is_red(),
                Build::Suit => card.suit == on.suit,
                Build::OtherSuit => card.suit != on.suit,
            }
    }

    fn fills_gap(&self, game: &RuleGame, card: Card) -> bool {
        match self.gap {
            Gap::Any => true,
            Gap::Kings => card.rank == Rank::King,
            Gap::BelowBase => card.rank.value() == before(base(game).unwrap()),
        }
    }

    /// Longest run the empty cells and columns can carry onto `to`.
    fn reach(&self, game: &RuleGame, to: ZoneId) -> usize {
        if self.free_runs {
            return usize::MAX;
        }
        let vacant = |role| {
            zones(game, role)
                .iter()
                .filter(|&&zone| zone != to && game.zone(zone).is_empty())
                .count()
        };
        let columns = match self.gap {
            Gap::Any => vacant(ZoneRole::Tableau),
            _ => 0,
        };
        (vacant(ZoneRole::Cell) + 1) << columns
    }

    fn goes_home(&self, game: &RuleGame, card: Card, to: ZoneId) -> bool {
        let pile = game.zone(to);
        let rank = card.rank.value();
        let Some(top) = pile.last().map(|top| top.card) else {
            let suited = |suit| game.spec().zones[to.index()].fixed_suit == Some(suit);
            return match self.home {
                Home::Plain => rank == 1 && suited(card.suit),
                Home::Twice => false,
                Home::Colours => {
                    rank == 1
                        && zones(game, ZoneRole::Foundation)
                            .iter()
                            .filter_map(|&home| game.zone(home).first())
                            .all(|first| first.card.suit.is_red() != card.suit.is_red())
                }
                Home::Chosen | Home::Beak => {
                    base(game).is_none_or(|base| base == rank) && suited(card.suit)
                }
            };
        };
        let full = match self.home {
            Home::Twice | Home::Colours => 26,
            _ => 13,
        };
        pile.len() < full
            && before(rank) == top.rank.value()
            && if self.home == Home::Colours {
                card.suit.is_red() != top.suit.is_red()
            } else {
                card.suit == top.suit
            }
    }

    /// Compare every move the board could offer; returns the legal ones by kind.
    fn check(&self, game: &RuleGame) -> [usize; 4] {
        let [columns, cells, homes] =
            [ZoneRole::Tableau, ZoneRole::Cell, ZoneRole::Foundation].map(|r| zones(game, r));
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
        for &from in columns.iter().chain(&cells) {
            let cards = game.zone(from);
            let Some(last) = cards.last().map(|card| card.card) else {
                continue;
            };
            for &to in columns.iter().filter(|&&to| to != from) {
                for count in 1..=cards.len() {
                    let run = &cards[cards.len() - count..];
                    let lands = match game.zone(to).last() {
                        Some(top) => self.fits(run[0].card, top.card),
                        None => self.fills_gap(game, run[0].card),
                    };
                    let ordered = run
                        .windows(2)
                        .all(|pair| self.fits(pair[1].card, pair[0].card));
                    let legal = lands && ordered && count <= self.reach(game, to);
                    seen[usize::from(count > 1)] += expect(from, to, count, legal);
                }
            }
            for &to in &homes {
                seen[2] += expect(from, to, 1, self.goes_home(game, last, to));
                // Nothing comes back from the homes.
                expect(to, from, 1, false);
            }
            if columns.contains(&from) {
                for &to in &cells {
                    seen[3] += expect(from, to, 1, game.zone(to).is_empty());
                }
            }
        }
        seen
    }
}

#[test]
fn openings_match_the_written_rules() {
    for case in cases() {
        for seed in 0..20 {
            let game = start(case.id, seed);
            let lengths = |role| -> Vec<usize> {
                zones(&game, role)
                    .iter()
                    .map(|&zone| game.zone(zone).len())
                    .collect()
            };
            assert_eq!(lengths(ZoneRole::Tableau), case.heights, "{}", case.id);
            let cells = lengths(ZoneRole::Cell);
            let filled = cells.iter().filter(|&&n| n == 1).count();
            assert_eq!((cells.len(), filled), case.cells, "{}", case.id);
            let homes = lengths(ZoneRole::Foundation);
            let dealt = match case.home {
                Home::Twice => 4,
                Home::Beak => 3,
                _ => 0,
            };
            assert_eq!(
                (homes.len(), homes.iter().sum()),
                (case.homes, dealt),
                "{}",
                case.id
            );
            assert!(game
                .view()
                .zones
                .iter()
                .flat_map(|zone| zone.cards)
                .all(|card| card.face_up));

            let bottoms: Vec<_> = zones(&game, ZoneRole::Tableau)
                .iter()
                .map(|&column| game.zone(column)[0].card.rank.value())
                .collect();
            match case.id {
                "challenge-freecell" | "super-challenge-freecell" => {
                    assert_eq!(bottoms, [1, 1, 1, 1, 2, 2, 2, 2])
                }
                "eight-on" => assert_eq!(bottoms[..4], [1; 4]),
                "double-freecell" => assert_eq!(base(&game), Some(1)),
                "penguin" | "opus" => {
                    // The buried card is the fourth of the rank that starts the homes.
                    let beak = game.zone(zones(&game, ZoneRole::Tableau)[0])[0].card;
                    for &home in &zones(&game, ZoneRole::Foundation) {
                        let suit = game.spec().zones[home.index()].fixed_suit.unwrap();
                        let expected = (suit != beak.suit).then_some(Card { suit, ..beak });
                        assert_eq!(game.zone(home).first().map(|c| c.card), expected);
                    }
                }
                _ => {}
            }
        }
    }
}

#[test]
fn chinese_freecell_has_two_decks_without_clubs() {
    let game = start("chinese-freecell", 5);
    let view = game.view();
    for suit in Suit::ALL {
        for rank in Rank::ALL {
            let copies = view
                .zones
                .iter()
                .flat_map(|zone| zone.cards)
                .filter(|card| card.card == Card { suit, rank })
                .count();
            assert_eq!(copies, if suit == Suit::Clubs { 0 } else { 2 });
        }
    }
}

#[test]
fn moves_follow_the_written_rules_during_play() {
    for case in cases() {
        let mut seen = [0; 4];
        // Eight On starts with full cells and buried Aces, so few deals get far.
        let deals = if case.id == "eight-on" { 48 } else { 8 };
        for seed in 0..deals {
            let mut game = start(case.id, seed);
            let mut save = SaveGame::new(game.deal_id());
            let (opening, total) = (game.clone(), all_cards(&game));
            let homes = zones(&game, ZoneRole::Foundation);
            let columns = zones(&game, ZoneRole::Tableau);
            let mut pick: u64 = seed + 1;
            for _ in 0..60 {
                for (sum, found) in seen.iter_mut().zip(case.check(&game)) {
                    *sum += found;
                }
                let actions = game.legal_actions();
                if actions.is_empty() || game.outcome() != Outcome::Playing {
                    break;
                }
                // Go home at once and prefer the table to the cells, to get far.
                let to = |action: &Action, zones: &[ZoneId]| matches!(action, Action::Move { to, .. } if zones.contains(to));
                pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let mut choice: Vec<_> =
                    actions.iter().filter(|action| to(action, &homes)).collect();
                if choice.is_empty() && !pick.is_multiple_of(4) {
                    choice = actions
                        .iter()
                        .filter(|action| to(action, &columns))
                        .collect();
                }
                if choice.is_empty() {
                    choice = actions.iter().collect();
                }
                let action = *choice[(pick >> 33) as usize % choice.len()];
                game.apply(action).unwrap();
                save.actions.push(action);
                assert_eq!(all_cards(&game), total, "{}", case.id);
            }
            let restored = SaveGame::decode(&save.encode().unwrap()).unwrap();
            assert_eq!(restored.replay().unwrap(), game, "{}", case.id);
            while game.undo() {}
            assert_eq!(game.view(), opening.view(), "{}", case.id);
        }
        assert!(
            seen.iter().all(|&count| count > 0),
            "{}: columns, runs, homes, cells {seen:?}",
            case.id
        );
    }
}
