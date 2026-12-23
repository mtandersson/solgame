//! Games that need a rule of their own, checked against rules written out here
//! rather than against the specs.

use solgame_core::engine::{
    assist::proven_finish, registry, save::SaveGame, Action, CardState, Game as _, IllegalMove,
    RuleGame, WinRule, ZoneId, ZoneRole,
};
use solgame_core::{Card, Rank};
use std::hash::{Hash, Hasher};
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

fn start(id: &str, seed: u64) -> RuleGame {
    registry::lookup_str(id).unwrap().start(seed).unwrap()
}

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

const WRITTEN: [Written; 14] = [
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
        carries: Carries::Single,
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
];

fn first_rank(game: &RuleGame) -> Rank {
    match game.spec().id.as_str() {
        "agnes-bernauer" => {
            let homes = piles(game, Foundation);
            homes.iter().find_map(|h| h.first()).unwrap().card.rank
        }
        "swiss" => Rank::Two,
        _ => Rank::Ace,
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
    let two_way = matches!(written.id, "cicely" | "tournament");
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
            };
            let movable = together && run.iter().all(|card| card.face_up);
            let lead = run[0].card;
            for (to, destination) in spec.zones.iter().enumerate() {
                let target = game.zone(ZoneId(to as u16));
                let fits = match (role, destination.role) {
                    (Tableau | Waste | Reserve | Cell, Tableau) => {
                        let room = match written.carries {
                            _ if role != Tableau => 1,
                            Carries::ByCells => (empty(Cell, to) + 1) << empty(Tableau, to),
                            _ => 52,
                        };
                        // In Stalactites a cell only empties to a foundation, and so
                        // it does wherever nothing can be built.
                        count <= room
                            && target.last().map_or_else(
                                || (written.starts_column)(lead, base),
                                |top| (written.builds)(lead, top.card),
                            )
                    }
                    (Tableau, Cell) => count == 1 && target.is_empty(),
                    (from, Foundation) if from != Stock && (from != Foundation || two_way) => {
                        let place = homes.iter().position(|home| home.index() == to).unwrap();
                        let down = two_way && place >= 4;
                        let start = if down { Rank::King } else { base };
                        count == 1
                            && destination.fixed_suit.is_none_or(|s| s == lead.suit)
                            && target.len() < 13
                            && match target.last() {
                                None => lead.rank == start,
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
                    from != to && movable && fits && !game.is_won(),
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
    let mut seen = std::collections::HashSet::new();
    let mut lines = vec![start(id, seed)];
    for _ in 0..500 {
        let mut next = Vec::new();
        for (line, game) in lines.iter_mut().enumerate() {
            for action in game.legal_actions() {
                if matches!(action, Action::CompoundMove { .. }) {
                    continue;
                }
                game.apply(action).unwrap();
                if game.is_won() {
                    return Some(game.clone());
                }
                let mut hash = std::hash::DefaultHasher::new();
                game.redeals_used().hash(&mut hash);
                for zone in 0..game.spec().zones.len() {
                    for state in game.zone(ZoneId(zone as u16)) {
                        (zone, state.card).hash(&mut hash);
                    }
                }
                if seen.insert(hash.finish()) {
                    next.push((worth(game, builds), line, action));
                }
                game.undo();
            }
        }
        next.sort_by_key(|&(worth, ..)| std::cmp::Reverse(worth));
        next.truncate(width);
        lines = next
            .into_iter()
            .map(|(_, line, action)| {
                let mut game = lines[line].clone();
                game.apply(action).unwrap();
                game
            })
            .collect();
    }
    None
}

/// Seeds that the player above wins while it follows few lines.
#[test]
fn every_game_can_be_won() {
    for (id, seed, width) in [
        ("agnes-bernauer", 8, 10),
        ("usk", 12, 10),
        ("swiss", 28, 10),
        ("bureau", 36, 10),
        ("cicely", 30, 15),
        ("tournament", 49, 15),
        ("kingsdown-eights", 9, 15),
        ("seven-by-seven", 9, 3),
        ("stalactites", 20, 3),
        ("stalactites-by-twos", 11, 3),
        ("spidercells", 7, 10),
        ("simon-says", 2, 20),
        ("yukon-kings", 1, 3),
        ("chelicera", 3, 3),
    ] {
        let written = WRITTEN.iter().find(|written| written.id == id).unwrap();
        // Any card may be built on in Simon Says, but only suits in order finish it.
        let builds = match id {
            "simon-says" => |upper: Card, lower: Card| {
                upper.suit == lower.suit && upper.rank.value() + 1 == lower.rank.value()
            },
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
