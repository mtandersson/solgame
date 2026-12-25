//! Relatives of FreeCell, Yukon and others in which one thing is not as usual: a
//! joker in the way, a cell that vanishes, or two halves with their own rules.

mod shared;

use shared::table::{count, piles, place, stock, walk, Face, Place};
use shared::{first_win, start};
use solgame_core::engine::dead_end::{DeadEndSearch, Verdict};
use solgame_core::engine::house_rules::{HouseRules, Together};
use solgame_core::engine::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use std::collections::BTreeSet;
use ZoneRole::{Cell, Discard, Foundation, Stock, Tableau, Waste};

const JOKER: u8 = 100;

const GAMES: [&str; 12] = [
    "obstruction",
    "ephemeral-freecell",
    "antares",
    "kings",
    "wildcards",
    "thieves",
    "choice",
    "club",
    "zodiac",
    "autumn-leaves",
    "wave",
    "yakutat-bay",
];

fn is_red(card: Face) -> bool {
    matches!(card.1, 1 | 2)
}

fn alternating(card: Face, on: Face) -> bool {
    card.0 + 1 == on.0 && is_red(card) != is_red(on)
}

fn in_suit(card: Face, on: Face) -> bool {
    card.0 + 1 == on.0 && card.1 == on.1
}

fn built(run: &[Face], fits: impl Fn(Face, Face) -> bool) -> bool {
    run.windows(2).all(|two| fits(two[1], two[0]))
}

/// The table as the rules below see it.
struct Table<'a> {
    game: &'a RuleGame,
    columns: Vec<Vec<Face>>,
    cells: Vec<Vec<Face>>,
    homes: Vec<Vec<Face>>,
    /// The last cell of Ephemeral FreeCell has been used.
    cell_gone: bool,
}

impl<'a> Table<'a> {
    fn new(game: &'a RuleGame, cell_gone: bool) -> Self {
        Self {
            game,
            columns: piles(game, Tableau),
            cells: piles(game, Cell),
            homes: piles(game, Foundation),
            cell_gone,
        }
    }

    /// How many cards the empty cells and the first columns carry to column `to`.
    fn carried(&self, to: usize, columns: usize) -> usize {
        let cells = self.cells.iter().filter(|cell| cell.is_empty()).count();
        let columns = self.columns[..columns].iter().enumerate();
        let spare = columns.filter(|&(at, column)| at != to && column.is_empty());
        (cells - usize::from(self.cell_gone) + 1) << spare.count()
    }

    fn takes_home(&self, id: &str, card: Face, at: usize) -> bool {
        let home = &self.homes[at];
        let next = home.len() as u8 + 1;
        match id {
            "choice" => {
                let set = self.homes.iter().find_map(|other| other.get(home.len()));
                card.0 == at as u8 + 6 && set.is_none_or(|other| other.1 == card.1)
            }
            "zodiac" => {
                let rank = if at < 4 { next } else { 14 - next };
                self.waiting() == 0 && card == (rank, at % 4) && next <= 13
            }
            "club" | "wave" => card.0 == next && home.last().is_none_or(|top| top.1 == card.1),
            _ => card == (next, at % 4),
        }
    }

    /// Cards that have not come to the table yet.
    fn waiting(&self) -> usize {
        count(self.game, Stock) + count(self.game, Waste)
    }

    fn takes(&self, id: &str, from: Place, run: &[Face], to: Place) -> bool {
        let card = run[0];
        let single = run.len() == 1;
        let joker = card.0 == JOKER;
        if to.0 == "home" {
            return single && self.takes_home(id, card, to.1);
        }
        if to.0 == "cell" {
            let open = self.cells[to.1].is_empty() && !(self.cell_gone && to.1 == 3);
            let source = if id == "zodiac" { "waste" } else { "column" };
            let changes = from.0 == "cell" && ["antares", "kings"].contains(&id);
            return single && open && (from.0 == source || changes);
        }
        if to.0 == "waste" {
            let near = |top: &Face| joker || top.0 == JOKER || card.0.abs_diff(top.0) == 1;
            let waste = piles(self.game, Waste).concat();
            return id == "thieves" && single && waste.last().is_some_and(near);
        }
        if to.0 != "column" {
            return false;
        }
        let column = &self.columns[to.1];
        let top = column.last().copied();
        let usual = top.is_none_or(|top| alternating(card, top));
        match id {
            "obstruction" | "ephemeral-freecell" => {
                let run_fits = built(run, alternating) && run.len() <= self.carried(to.1, 8);
                usual && run_fits && !joker
            }
            "antares" => {
                let fits = match top {
                    Some(top) if to.1 < 4 => alternating(card, top),
                    Some(top) => in_suit(card, top),
                    None => to.1 < 4 || card.0 == 13,
                };
                let right = from.0 == "column" && from.1 >= 4;
                let carried = run.len() <= self.carried(to.1, 4);
                fits && (right || built(run, alternating) && carried)
            }
            "kings" => top.is_some() && usual && built(run, alternating),
            "wildcards" => single && (usual || joker || top.unwrap().0 == JOKER),
            "choice" => usual && built(run, alternating),
            "club" => single && usual && !(from.0 == "column" && from.1 < 3 && to.1 >= 3),
            "zodiac" => {
                let near = |top: Face| top.1 == card.1 && top.0.abs_diff(card.0) == 1;
                let late = from.0 == "column" && self.waiting() > 0;
                single && top.is_some_and(near) && !late
            }
            "autumn-leaves" => {
                let higher = |top: Face| top.1 == card.1 && top.0 > card.0;
                top.is_none_or(higher) && built(run, in_suit)
            }
            "wave" => usual,
            "yakutat-bay" => match top {
                Some(top) => alternating(card, top),
                None => card.0 == 13,
            },
            _ => false,
        }
    }

    fn check(&self, id: &str) -> BTreeSet<(&'static str, usize, &'static str)> {
        let game = self.game;
        let mut kinds = BTreeSet::new();
        let zones = || (0..game.spec().zones.len() as u16).map(ZoneId);
        let names: Vec<Place> = zones().map(|zone| place(game, zone)).collect();
        for from in zones() {
            let name = names[from.index()];
            // An open card under a hidden one cannot move.
            let cards = game.zone(from);
            let hidden = cards.iter().rposition(|card| !card.face_up);
            let open: Vec<Face> = cards[hidden.map_or(0, |at| at + 1)..]
                .iter()
                .map(|c| (c.card.rank.value(), c.card.suit as usize))
                .collect();
            for (run, to) in (1..=open.len()).flat_map(|run| zones().map(move |to| (run, to))) {
                let count = run as u8;
                let action = Action::Move { from, count, to };
                let source = matches!(name.0, "column" | "cell" | "waste") && id != "thieves"
                    || name.0 == "column";
                let cards = &open[open.len() - run..];
                let target = names[to.index()];
                let written = source
                    && from != to
                    && (run == 1 || name.0 == "column")
                    && self.takes(id, name, cards, target)
                    && !game.is_won();
                assert_eq!(
                    game.can_apply(action),
                    written,
                    "{id}: {cards:?} from {name:?} to {target:?}"
                );
                if written {
                    kinds.insert((name.0, run.min(2), target.0));
                }
            }
        }
        kinds
    }
}

#[test]
fn every_move_follows_the_rules() {
    for id in GAMES {
        let mut kinds = BTreeSet::new();
        let mut gone_and_back = 0;
        for seed in 1..=20 {
            let mut gone = false;
            walk(id, seed, 200, |before, action, after| {
                kinds.extend(Table::new(before, gone).check(id));
                let Action::Move { from, .. } = action else {
                    return;
                };
                if id == "ephemeral-freecell" && !gone && place(before, from) == ("cell", 3) {
                    gone = true;
                    Table::new(after, true).check(id);
                    let mut undone = after.clone();
                    undone.undo();
                    Table::new(&undone, false).check(id);
                    gone_and_back += 1;
                }
            });
        }
        let singles = ["wildcards", "thieves", "club", "zodiac"].contains(&id);
        let runs = kinds.contains(&("column", 2, "column"));
        assert_eq!(runs, !singles, "{id}: {kinds:?}");
        assert!(kinds.len() > usize::from(id != "thieves"), "{id}");
        assert_eq!(gone_and_back > 5, id == "ephemeral-freecell", "{id}");
    }
}

/// Which cards of each pile are open.
fn open(game: &RuleGame, role: ZoneRole) -> Vec<Vec<bool>> {
    let zones = game.spec().zones_of(role).into_iter();
    let faces = |zone| game.zone(zone).iter().map(|card| card.face_up).collect();
    zones.map(faces).collect()
}

#[test]
fn a_wave_hides_a_card_under_an_open_one() {
    let mut game = start("wave", 3);
    assert_eq!(open(&game, Tableau), vec![[true, false, true]; 8]);
    for deals in 1..=5 {
        let coming = stock(&game);
        let old = piles(&game, Tableau);
        game.apply(Action::DealRow).unwrap();
        for (at, column) in piles(&game, Tableau).into_iter().enumerate() {
            let mut dealt = column[old[at].len()..].to_vec();
            dealt.sort_unstable();
            let ways = [
                [coming[at], coming[at + 8]],
                [coming[2 * at], coming[2 * at + 1]],
            ];
            assert!(ways.iter().any(|way| {
                let mut way = way.to_vec();
                way.sort_unstable();
                way == dealt
            }));
            assert_eq!(column.len(), 3 + 2 * deals);
            assert!(open(&game, Tableau)[at].ends_with(&[false, true]));
        }
    }
    assert!(!game.can_apply(Action::DealRow));
}

#[test]
fn columns_of_yakutat_bay_drift_to_the_left() {
    let mut drifts = 0;
    for seed in 1..=60 {
        walk("yakutat-bay", seed, 200, |before, action, after| {
            let Action::Move { from, count, .. } = action else {
                return;
            };
            let ("column", at) = place(before, from) else {
                return;
            };
            if at == 6 || before.zone(from).len() > usize::from(count) {
                return;
            }
            let next = before.spec().zones_of(Tableau)[at + 1];
            if place(before, next) == target(before, action) {
                return;
            }
            let cards = before.zone(next).iter();
            let drift: Vec<_> = cards.copied().filter(|card| card.face_up).collect();
            if !drift.is_empty() {
                assert_eq!(after.zone(from), drift, "{seed}");
                drifts += 1;
            }
        });
    }
    assert!(drifts > 5, "{drifts}");
}

fn target(game: &RuleGame, action: Action) -> Place {
    match action {
        Action::Move { to, .. } => place(game, to),
        _ => unreachable!(),
    }
}

/// The pairs that can be taken, by the cards on top of the open piles.
fn pairs(game: &RuleGame, from: &[ZoneRole], fits: impl Fn(u8, u8) -> bool) {
    let zones: Vec<_> = from
        .iter()
        .flat_map(|&role| game.spec().zones_of(role))
        .filter(|&zone| !game.zone(zone).is_empty())
        .collect();
    let rank = |zone| game.zone(zone).last().unwrap().card.rank.value();
    for (i, &a) in zones.iter().enumerate() {
        for &b in &zones[i + 1..] {
            let taken = game.can_apply(Action::Pair(a, b)) || game.can_apply(Action::Pair(b, a));
            assert_eq!(taken, fits(rank(a), rank(b)) && !game.is_won());
        }
    }
}

#[test]
fn doublet_cell_takes_equal_cards_and_never_lets_a_cell_card_back() {
    for seed in 1..=20 {
        walk("doublet-cell", seed, 200, |before, action, after| {
            pairs(before, &[Tableau, Cell], |a, b| a == b);
            let taken = count(after, Discard) - count(before, Discard);
            match action {
                Action::Pair(..) => assert_eq!(taken, 2),
                Action::Move { from, to, count } => {
                    let ways = (place(before, from).0, place(before, to).0);
                    assert_eq!((ways, count, taken), (("column", "cell"), 1, 0));
                    assert!(before.zone(to).is_empty());
                }
                _ => panic!("{action:?}"),
            }
        });
    }
}

#[test]
fn fifteen_rush_takes_fifteens_and_fills_its_gaps() {
    let (mut from_stock, mut from_waste) = (0, 0);
    for seed in 1..=20 {
        walk("fifteen-rush", seed, 300, |before, action, after| {
            pairs(before, &[Tableau, Waste], |a, b| a + b == 15 || a + b == 2);
            let (coming, waste) = (stock(before), piles(before, Waste).concat());
            match action {
                Action::Draw if coming.is_empty() => {
                    assert_eq!(stock(after), waste);
                }
                Action::Draw => {
                    let three = &coming[..coming.len().min(3)];
                    assert_eq!(piles(after, Waste)[0], [&waste[..], three].concat());
                }
                Action::Pair(..) => {
                    let kept = |zone: &ZoneId| !before.zone(*zone).is_empty();
                    let mut columns = before.spec().zones_of(Tableau).into_iter().filter(kept);
                    let used = coming.len() - stock(after).len();
                    // A gap stays only when nothing is left to fill it.
                    assert!(
                        columns.all(|zone| !after.zone(zone).is_empty())
                            || count(after, Stock) + count(after, Waste) == 0
                    );
                    let cards = |game| count(game, Tableau) + count(game, Waste);
                    assert_eq!(cards(after) + 2, cards(before) + used);
                    from_stock += used;
                    let of_waste = waste.len() - count(after, Waste);
                    from_waste += usize::from(coming.is_empty() && of_waste > 1);
                }
                _ => panic!("{action:?}"),
            }
        });
    }
    assert!(
        from_stock > 5 && from_waste > 0,
        "{from_stock} {from_waste}"
    );
}

#[test]
fn quadrennial_gathers_its_columns_twice() {
    let mut game = start("quadrennial", 5);
    for round in 0..=2 {
        while game.can_apply(Action::DealRow) {
            assert!(!game.can_apply(Action::Redeal));
            game.apply(Action::DealRow).unwrap();
        }
        assert_eq!(game.can_apply(Action::Redeal), round < 2);
        if round < 2 {
            let gathered = piles(&game, Tableau).concat();
            game.apply(Action::Redeal).unwrap();
            let dealt = piles(&game, Tableau).concat();
            assert_eq!([dealt, stock(&game)].concat(), gathered);
        }
    }
}

/// The cell that vanishes is the last of four, so their number cannot change. With
/// other rules of the player's own, Help still says that it vanishes.
#[test]
fn own_rules_keep_the_cell_that_vanishes() {
    let of = |rules: HouseRules| rules.apply("ephemeral-freecell");
    let fewer = HouseRules {
        cells: Some(3),
        ..HouseRules::default()
    };
    assert!(of(fewer).is_err());
    let single = HouseRules {
        together: Some(Together::One),
        ..HouseRules::default()
    };
    let moves = of(single).unwrap().metadata().rules.moves;
    assert!(
        moves.iter().any(|line| line.contains("cell is gone")),
        "{moves:?}"
    );
}

fn worth(game: &RuleGame) -> i64 {
    let id = game.spec().id.as_str();
    let mut worth = 20 * (count(game, Foundation) + count(game, Discard)) as i64;
    worth -= 2 * (count(game, Cell) + count(game, Stock)) as i64;
    if id == "thieves" {
        return -(count(game, Tableau) as i64);
    }
    for column in piles(game, Tableau) {
        for two in column.windows(2) {
            let (card, on) = (two[1], two[0]);
            worth += match id {
                _ if card.0 == JOKER || on.0 == JOKER => 0,
                "autumn-leaves" | "zodiac" => 6 * i64::from(in_suit(card, on)),
                _ if alternating(card, on) => 3,
                _ if card.0 > on.0 => -3,
                _ => -1,
            };
        }
    }
    let hidden = open(game, Tableau).concat();
    worth - 6 * hidden.iter().filter(|open| !**open).count() as i64
}

/// A deal that a search wins. It found none in Kings, Club and Zodiac.
const WINNABLE: [(&str, u64); 12] = [
    ("obstruction", 8),
    ("ephemeral-freecell", 4),
    ("antares", 8),
    ("wildcards", 44),
    ("thieves", 1),
    ("choice", 4),
    ("autumn-leaves", 629),
    ("wave", 1),
    ("yakutat-bay", 1),
    ("doublet-cell", 1),
    ("fifteen-rush", 1),
    ("quadrennial", 1),
];

#[test]
fn these_games_are_won_by_a_search() {
    for (id, seed) in WINNABLE {
        let won = first_win(start(id, seed), 900, 20, worth);
        let mut game = won.unwrap_or_else(|| panic!("no win in {id}"));
        // No board on the way to the win may be called lost.
        while game.undo() {
            let mut search = DeadEndSearch::new(&game);
            let verdict = (0..20).find_map(|_| search.step());
            assert_ne!(verdict, Some(Verdict::Dead), "{id}");
        }
    }
}
