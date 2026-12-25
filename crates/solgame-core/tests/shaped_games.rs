//! Tables with a shape of their own, against their rules written again.

mod shared;

use shared::table::{count, legal, piles, place, single_moves, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Foundation, Reserve, Stock, Tableau, Waste};

const GAMES: [&str; 17] = [
    "braid",
    "big-braid",
    "fort",
    "backbone",
    "napoleon-takes-moscow",
    "napoleon-leaves-moscow",
    "carcassonne",
    "casket",
    "sultan",
    "well",
    "step-up",
    "twelve-sleeping-maids",
    "lady-of-the-manor",
    "archway",
    "heads-and-tails",
    "long-braid",
    "small-backbone",
];

/// The rank `steps` further on, round the corner.
fn after(rank: u8, steps: usize, up: bool) -> u8 {
    let steps = (steps % 13) as u8;
    (rank - 1 + if up { steps } else { 13 - steps }) % 13 + 1
}

struct Table<'a> {
    id: &'static str,
    columns: Vec<Vec<Face>>,
    reserves: Vec<Vec<Face>>,
    cells: Vec<Vec<Face>>,
    homes: Vec<Vec<Face>>,
    /// The first card on a foundation in the deal.
    base: u8,
    game: &'a RuleGame,
}

impl<'a> Table<'a> {
    fn of(id: &'static str, base: u8, game: &'a RuleGame) -> Self {
        Self {
            id,
            columns: piles(game, Tableau),
            reserves: piles(game, Reserve),
            cells: piles(game, Cell),
            homes: piles(game, Foundation),
            base,
            game,
        }
    }

    /// Whether other cards lie across this pile of the reserve.
    fn is_locked(&self, at: usize) -> bool {
        match self.id {
            "backbone" | "small-backbone" => at < 2 && !self.reserves[2].is_empty(),
            "napoleon-takes-moscow" | "napoleon-leaves-moscow" | "carcassonne" => {
                // Rows of one and two in turn, each across the one before.
                let row = |at: usize| at / 3 * 2 + usize::from(!at.is_multiple_of(3));
                let over = |&other: &usize| row(other) == row(at) + 1;
                (0..16)
                    .filter(over)
                    .any(|other| !self.reserves[other].is_empty())
            }
            // Only the first maid can wake.
            "twelve-sleeping-maids" => {
                let zone = self.game.spec().zones_of(Reserve)[at];
                !self.game.zone(zone).last().unwrap().face_up
            }
            // It only fills the rows.
            "heads-and-tails" => true,
            _ => false,
        }
    }

    fn takes_home(&self, at: usize, card: Face) -> bool {
        let pile = &self.homes[at];
        let held = pile.len();
        let suited = |rank: u8, up: bool| card == (after(rank, held, up), at % 4);
        match self.id {
            "braid" | "big-braid" | "long-braid" => {
                let started = self.homes.iter().find(|pile| pile.len() > 1);
                let ways = match started {
                    Some(pile) => vec![pile[1].0 == after(pile[0].0, 1, true)],
                    None => vec![true, false],
                };
                held < 13 && ways.into_iter().any(|up| suited(self.base, up))
            }
            "fort" | "carcassonne" | "archway" | "heads-and-tails" => {
                held < 13 && suited(if at < 4 { 1 } else { 13 }, at < 4)
            }
            "sultan" if at == 8 => held < 12 && card == (after(1, held, true), 2),
            "sultan" => at != 6 && held < 13 && suited(13, true),
            "well" => held < 26 && suited(13, false),
            "step-up" => held < 13 && suited(self.base, true),
            "twelve-sleeping-maids" => held < 13 && suited(13, true),
            "lady-of-the-manor" => held < 13 && card.0 == held as u8 + 1,
            _ => held < 13 && suited(1, true),
        }
    }

    /// Whether a column that holds these cards builds on with this one.
    fn builds(&self, at: usize, top: Face, card: Face) -> bool {
        let down_in_suit = (card.0 + 1, card.1) == top;
        let red = |card: Face| card.1 == 1 || card.1 == 2;
        match self.id {
            "backbone"
            | "small-backbone"
            | "napoleon-takes-moscow"
            | "napoleon-leaves-moscow"
            | "casket"
            | "twelve-sleeping-maids" => down_in_suit,
            "carcassonne" => card.0.abs_diff(top.0) == 1,
            "well" => card == (after(top.0, 1, true), top.1),
            "step-up" => card.0 == after(top.0, 1, false) && red(card) != red(top),
            "heads-and-tails" if at < 8 => card == (top.0 + 1, top.1),
            "heads-and-tails" => down_in_suit,
            _ => false,
        }
    }

    fn starts_column(&self, from: Place, at: usize, card: Face) -> bool {
        match self.id {
            "braid" | "big-braid" | "long-braid" | "fort" => from.0 == "waste" || from.0 == "cell",
            "napoleon-takes-moscow" | "napoleon-leaves-moscow" => card.0 == 13,
            "casket" => from.0 != "reserve",
            "well" => at < 4 || card.0 == 1,
            "backbone"
            | "small-backbone"
            | "step-up"
            | "twelve-sleeping-maids"
            | "heads-and-tails" => true,
            _ => false,
        }
    }

    fn takes_in_cell(&self, from: Place, at: usize) -> bool {
        let open = self.id == "casket" || self.cells[at].is_empty();
        open && (from.0 == "waste" || self.id == "step-up" && from.0 == "column")
    }

    fn moves(&self) -> BTreeSet<(Place, usize, Place)> {
        let from = [
            ("column", Tableau),
            ("reserve", Reserve),
            ("cell", Cell),
            ("waste", Waste),
            ("home", Foundation),
        ];
        let gap = self.cells.iter().any(Vec::is_empty);
        let mut moves = single_moves(
            self.game,
            &from,
            &[("column", Tableau), ("cell", Cell), ("home", Foundation)],
            |from, card, to, pile| {
                if from.0 == "reserve" && self.is_locked(from.1)
                    || from.0 == "home" && (self.id != "carcassonne" || to.0 != "home")
                {
                    return false;
                }
                match to.0 {
                    "home" if self.id == "step-up" && from.0 == "column" && !gap => false,
                    "home" => self.takes_home(to.1, card),
                    "cell" => self.takes_in_cell(from, to.1),
                    _ if self.id == "step-up" && from.0 == "cell" => false,
                    _ => match pile.last() {
                        Some(&top) => self.builds(to.1, top, card),
                        None => self.starts_column(from, to.1, card),
                    },
                }
            },
        );
        if matches!(self.id, "napoleon-leaves-moscow" | "twelve-sleeping-maids") {
            for (a, source) in self.columns.iter().enumerate() {
                let linked = |two: &&[Face]| two[0] == (two[1].0 + 1, two[1].1);
                let run = 1 + source.windows(2).rev().take_while(linked).count();
                for length in 2..=run.min(source.len()) {
                    let card = source[source.len() - length];
                    for (b, pile) in self.columns.iter().enumerate().filter(|&(b, _)| a != b) {
                        if match pile.last() {
                            Some(&top) => self.builds(b, top, card),
                            None => self.starts_column(("column", a), b, card),
                        } {
                            moves.insert((("column", a), length, ("column", b)));
                        }
                    }
                }
            }
        }
        moves
    }
}

#[test]
fn every_move_follows_the_rules() {
    for id in GAMES {
        let mut kinds = BTreeSet::new();
        for seed in 1..=12 {
            let opening = start(id, seed);
            let base = piles(&opening, Foundation).concat();
            let base = base.first().map_or(1, |card| card.0);
            walk(id, seed, 300, |before, _, _| {
                let table = Table::of(id, base, before);
                let mut expected = table.moves();
                let mut allowed = legal(before);
                if id == "archway" {
                    // A card anywhere in the arch.
                    let actions = before.legal_actions().into_iter();
                    allowed.extend(actions.filter_map(|action| match action {
                        Action::ExtractBuried { from, index, to } => {
                            let deep = before.zone(from).len() - usize::from(index);
                            Some((place(before, from), deep, place(before, to)))
                        }
                        _ => None,
                    }));
                    for (at, pile) in table.reserves.iter().enumerate() {
                        for (deep, &card) in pile.iter().rev().enumerate() {
                            for home in (0..8).filter(|&home| table.takes_home(home, card)) {
                                expected.insert((("reserve", at), deep + 1, ("home", home)));
                            }
                        }
                    }
                }
                assert_eq!(allowed, expected, "{id} {seed}");
                kinds.extend(expected.iter().map(|(from, _, to)| (from.0, to.0)));
            });
        }
        let from_reserve = kinds.iter().any(|(from, _)| *from == "reserve");
        let asleep = matches!(id, "sultan" | "step-up" | "heads-and-tails");
        assert_eq!(from_reserve, !asleep, "{id}: {kinds:?}");
        assert!(kinds.iter().any(|(_, to)| *to == "home"), "{id}: {kinds:?}");
    }
}

/// How many cards a game has in its reserves, columns, cells and foundations.
type Heights = (
    &'static str,
    &'static [usize],
    &'static [usize],
    usize,
    usize,
);

/// No heights are given where the deal decides them.
const HEIGHTS: [Heights; 17] = [
    ("braid", &[20], &[1; 4], 8, 1),
    ("big-braid", &[20], &[1; 4], 8, 1),
    ("long-braid", &[24], &[1; 4], 8, 1),
    ("small-backbone", &[9, 9, 1], &[1; 8], 0, 0),
    ("fort", &[21], &[1; 4], 8, 8),
    ("backbone", &[11, 11, 1], &[1; 8], 0, 0),
    ("napoleon-takes-moscow", &[1; 16], &[4; 8], 0, 0),
    ("napoleon-leaves-moscow", &[1; 16], &[5; 8], 0, 0),
    ("casket", &[1; 5], &[1; 8], 0, 0),
    ("sultan", &[], &[], 6, 9),
    ("well", &[10; 4], &[1, 1, 1, 1, 0], 0, 0),
    ("step-up", &[], &[1; 9], 13, 1),
    ("twelve-sleeping-maids", &[4; 12], &[1; 8], 0, 0),
    ("heads-and-tails", &[11; 8], &[1; 16], 0, 0),
    ("carcassonne", &[1; 16], &[], 0, 8),
    ("lady-of-the-manor", &[], &[12; 4], 0, 8),
    ("archway", &[], &[12; 4], 0, 8),
];

#[test]
fn each_table_is_dealt_in_its_shape() {
    for seed in 1..=20 {
        for (id, reserves, columns, cells, homes) in HEIGHTS {
            let game = start(id, seed);
            let heights = |role| -> Vec<_> { piles(&game, role).iter().map(Vec::len).collect() };
            if !reserves.is_empty() {
                assert_eq!(heights(Reserve), reserves, "{id}");
            }
            if !columns.is_empty() {
                assert_eq!(heights(Tableau), columns, "{id}");
            }
            assert_eq!(count(&game, Cell), cells, "{id}");
            let sent = count(&game, Foundation) - homes;
            assert!(sent == 0 || matches!(id, "casket" | "carcassonne"), "{id}");
            let roles = [Reserve, Tableau, Cell, Foundation, Waste, Stock];
            let hidden = if id == "casket" { 13 } else { 0 };
            let cards: usize = roles.iter().map(|&role| count(&game, role)).sum();
            let deck = if id == "big-braid" { 156 } else { 104 };
            assert_eq!(cards + hidden, deck, "{id}");
        }
        // No card at the end of a column fits a foundation.
        for id in ["casket", "carcassonne"] {
            let game = start(id, seed);
            let table = Table::of(id, 1, &game);
            for card in table.columns.iter().filter_map(|pile| pile.last()) {
                let fits = (0..8).any(|home| table.takes_home(home, *card));
                assert!(!fits, "{id} {seed} {card:?}");
            }
        }
        let game = start("carcassonne", seed);
        for (at, pile) in piles(&game, Tableau).iter().enumerate() {
            let lowest = if at < 4 { 1 } else { 13 };
            assert!(pile.first().is_none_or(|card| card.0 == lowest));
        }
        for (id, first) in [("lady-of-the-manor", 2), ("archway", 1)] {
            for (at, pile) in piles(&start(id, seed), Reserve).iter().enumerate() {
                assert!(pile.iter().all(|card| card.0 == first + at as u8), "{id}");
            }
        }
    }
}

/// Where the card comes from that fills this column, if any does.
fn supplier(id: &str, at: usize, reserves: &[Vec<Face>]) -> Option<usize> {
    let mut sources = match id {
        "braid" | "big-braid" | "long-braid" | "fort" => vec![0],
        "well" if at < 4 => vec![at],
        "heads-and-tails" => (0..8).collect(),
        _ => vec![],
    };
    let away = |&other: &usize| {
        let own = at % 8;
        (other.abs_diff(own), other < own)
    };
    if sources.len() > 1 {
        sources.sort_by_key(away);
    }
    sources
        .into_iter()
        .find(|&source| !reserves[source].is_empty())
}

#[test]
fn an_empty_place_is_filled_at_once() {
    for id in [
        "braid",
        "big-braid",
        "long-braid",
        "fort",
        "well",
        "heads-and-tails",
    ] {
        let (mut filled, mut left_empty) = (0, 0);
        for seed in 1..=12 {
            walk(id, seed, 400, |before, action, after| {
                let Action::Move { from, count, to } = action else {
                    return;
                };
                let (mut columns, mut reserves) = (piles(before, Tableau), piles(before, Reserve));
                let (from, to) = (place(before, from), place(before, to));
                let mut taken = Vec::new();
                for (name, piles) in [("column", &mut columns), ("reserve", &mut reserves)] {
                    if from.0 == name {
                        let pile = &mut piles[from.1];
                        taken = pile.split_off(pile.len() - usize::from(count));
                    }
                }
                if to.0 == "column" {
                    let waste = piles(before, Waste);
                    let cells = piles(before, Cell);
                    if taken.is_empty() {
                        let pile = if from.0 == "waste" { &waste } else { &cells };
                        taken = vec![*pile[from.1].last().unwrap()];
                    }
                    columns[to.1].extend(taken);
                }
                for (at, column) in columns.iter_mut().enumerate() {
                    if !column.is_empty() {
                        continue;
                    }
                    if let Some(source) = supplier(id, at, &reserves) {
                        column.push(reserves[source].pop().unwrap());
                        filled += 1;
                    } else {
                        left_empty += 1;
                    }
                }
                assert_eq!(piles(after, Tableau), columns, "{id} {seed}");
                assert_eq!(piles(after, Reserve), reserves, "{id} {seed}");
            });
        }
        assert!(filled > 10, "{id}: {filled}");
        assert!(id != "well" || left_empty > 0);
    }
}

#[test]
fn a_jewel_takes_the_place_of_a_card_from_the_lid() {
    let mut played = 0;
    for seed in 1..=12 {
        walk("casket", seed, 300, |before, action, after| {
            // The turned card has to be played before the next one is turned.
            let turns = count(before, Waste) == 0 && count(before, Stock) > 0;
            assert_eq!(before.can_apply(Action::Draw), turns);
            let Action::Move { from, .. } = action else {
                return;
            };
            if place(before, from).0 != "reserve" {
                return;
            }
            let jewels = |game: &RuleGame| count(game, ZoneRole::Discard);
            played += 1;
            assert_eq!(jewels(after), jewels(before).saturating_sub(1));
            let jewel = piles(before, ZoneRole::Discard)[0].last().copied();
            assert_eq!(after.zone(from).is_empty(), jewel.is_none());
            let at = place(before, from).1;
            assert_eq!(piles(after, Reserve)[at].last().copied(), jewel);
            assert!(after.zone(from).iter().all(|card| card.face_up));
        });
    }
    assert!(played > 10, "{played}");
}

#[test]
fn an_empty_column_wakes_one_maid() {
    let open = |game: &RuleGame| -> Vec<usize> {
        let maids = game.spec().zones_of(Reserve).into_iter().enumerate();
        let awake = maids.filter(|&(_, maid)| game.zone(maid).iter().any(|card| card.face_up));
        awake.map(|(at, _)| at).collect()
    };
    let mut woken = 0;
    for seed in 1..=20 {
        assert_eq!(open(&start("twelve-sleeping-maids", seed)), []);
        walk(
            "twelve-sleeping-maids",
            seed,
            300,
            |before, action, after| {
                let gap = piles(after, Tableau).iter().any(Vec::is_empty);
                let first = piles(after, Reserve).iter().position(|p| !p.is_empty());
                let (was, is) = (open(before), open(after));
                if gap {
                    assert_eq!(is, Vec::from_iter(first));
                    woken += usize::from(was.is_empty());
                } else if let Action::Move { from, .. } = action {
                    // The one that is awake stays so until it goes.
                    let left = was.iter().filter(|_| place(before, from).0 != "reserve");
                    assert_eq!(is, left.copied().collect::<Vec<_>>());
                }
            },
        );
    }
    assert!(woken > 5, "{woken}");
}

#[test]
fn the_well_deals_to_one_waste_fewer_in_each_pass() {
    let mut game = start("well", 1);
    let mut passes = Vec::new();
    while game.can_apply(Action::DealRow) {
        if count(&game, Stock) == 0 {
            let wastes = piles(&game, Waste);
            passes.push(wastes.iter().filter(|pile| !pile.is_empty()).count());
        }
        game.apply(Action::DealRow).unwrap();
    }
    passes.push(piles(&game, Waste).iter().filter(|p| !p.is_empty()).count());
    assert_eq!(passes, [5, 4, 3, 2, 1]);
}

#[test]
fn three_turns_past_an_empty_step_are_the_limit() {
    let mut stops = 0;
    for seed in 1..=30 {
        let mut past = 0;
        walk("step-up", seed, 300, |before, action, _| {
            let gap = piles(before, Cell).iter().any(Vec::is_empty);
            let may = count(before, Stock) > 0 && !(gap && past >= 3);
            assert_eq!(before.can_apply(Action::Draw), may, "{seed}");
            stops += usize::from(count(before, Stock) > 0 && !may);
            if action == Action::Draw {
                past = if gap { past + 1 } else { 0 };
            }
        });
    }
    assert!(stops > 0);
}

/// A deal that the search wins, and how many boards it looks at side by side. In
/// some hundred deals it found none in Big Braid, Backbone and Archway.
const WINNABLE: [(&str, u64, usize); 12] = [
    ("braid", 30, 40),
    ("fort", 1, 60),
    ("napoleon-takes-moscow", 1, 100),
    ("napoleon-leaves-moscow", 4, 40),
    ("carcassonne", 1, 60),
    ("casket", 22, 60),
    ("sultan", 6, 100),
    ("well", 2, 40),
    ("step-up", 11, 15),
    ("twelve-sleeping-maids", 2, 100),
    ("lady-of-the-manor", 1, 40),
    ("heads-and-tails", 1, 60),
];

#[test]
fn twelve_of_these_games_are_won_by_a_search() {
    // Cards at home, short columns where nothing is built, and runs where it is.
    let worth = |game: &RuleGame| {
        let columns = piles(game, Tableau);
        let digs = matches!(game.spec().id.as_str(), "lady-of-the-manor" | "archway");
        let locked = if digs {
            columns.concat().len()
        } else {
            count(game, Reserve) + 2 * count(game, ZoneRole::Discard)
        };
        let linked = |two: &&[Face]| two[0].0.abs_diff(two[1].0) == 1;
        let runs = columns
            .iter()
            .map(|pile| pile.windows(2).filter(linked).count());
        let gaps = piles(game, Cell).iter().filter(|p| p.is_empty()).count();
        let good = 20 * count(game, Foundation) + 5 * runs.sum::<usize>() + 6 * gaps;
        good as i64 - 8 * locked as i64 - 25 * i64::from(game.redeals_used())
    };
    std::thread::scope(|scope| {
        for (id, seed, width) in WINNABLE {
            scope.spawn(move || {
                let won = first_win(start(id, seed), 700, width, worth).is_some();
                assert!(won, "{id} {seed}");
            });
        }
    });
}
