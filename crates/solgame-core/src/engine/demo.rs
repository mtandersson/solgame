//! A deal that plays itself, to show how a game goes. The moves are those that
//! [`super::assist::hints`] suggests, so no game needs code of its own.
mod caption;
mod memory;

use std::{
    cmp::Reverse,
    collections::{hash_map::DefaultHasher, HashSet},
    hash::{Hash, Hasher},
    rc::Rc,
};

use super::{assist::hints, Action, Game, GameSpec, MaxRun, RankStep, RuleGame, WinRule, ZoneRole};
use crate::Rank;
pub use caption::caption;

/// One way to play the deal, up to some point.
#[derive(Clone)]
struct Line {
    game: RuleGame,
    last: Option<Rc<Step>>,
    len: usize,
    value: i32,
}

struct Step {
    action: Action,
    before: Option<Rc<Step>>,
}

impl Line {
    /// The better position first, and of two equals the one reached sooner.
    fn rank(&self) -> Reverse<i32> {
        Reverse(4 * self.value - self.len as i32)
    }

    fn then(&self, action: Action) -> Option<Self> {
        let mut game = self.game.clone();
        game.apply(action).ok()?;
        game.forget_history();
        Some(Self {
            value: value(&game),
            last: Some(Rc::new(Step {
                action,
                before: self.last.clone(),
            })),
            len: self.len + 1,
            game,
        })
    }
}

/// Looks for a good way to play a deal by following the hints from several
/// positions at once.
pub struct Search {
    front: Vec<Line>,
    /// Lines to go back to when those in front lead nowhere.
    left: Vec<Line>,
    /// Lines that have just dealt more cards. They wait until the others are done,
    /// because a deal covers what is in order.
    dealt: Vec<Line>,
    best: Line,
    seen: HashSet<u64>,
    /// How many lines are followed at once.
    width: usize,
    /// How many steps may pass without a better position.
    patience: usize,
    idle: usize,
    top: i32,
    steps: usize,
    done: bool,
}

impl Search {
    pub fn new(game: &RuleGame) -> Self {
        let mut game = game.clone();
        game.forget_history();
        if game.spec().is_memory() {
            return Self::with_line(memory::play(&game));
        }
        let decks = usize::from(game.spec().decks);
        let turned = game.spec().stock.is_some();
        let zones = game.view().zones;
        let loose = zones
            .iter()
            .filter(|zone| turned && matches!(zone.role, ZoneRole::Stock | ZoneRole::Waste))
            .map(|zone| zone.cards.len());
        let line = Line {
            value: value(&game),
            last: None,
            len: 0,
            game: game.clone(),
        };
        Self {
            patience: 12 + loose.sum::<usize>(),
            steps: 416 * decks,
            width: (16 / decks).max(2),
            seen: HashSet::from([position(&game)]),
            top: line.value,
            done: game.is_won(),
            best: line.clone(),
            front: vec![line],
            left: Vec::new(),
            dealt: Vec::new(),
            idle: 0,
        }
    }

    /// Nothing to look for: this is the way to play.
    fn with_line((actions, end): (Vec<Action>, RuleGame)) -> Self {
        let steps = actions.into_iter();
        let last = steps.fold(None, |before, action| {
            Some(Rc::new(Step { action, before }))
        });
        let len = std::iter::successors(last.as_ref(), |step| step.before.as_ref()).count();
        Self {
            front: Vec::new(),
            left: Vec::new(),
            dealt: Vec::new(),
            best: Line {
                value: value(&end),
                last,
                len,
                game: end,
            },
            seen: HashSet::new(),
            width: 0,
            patience: 0,
            idle: 0,
            top: 0,
            steps: 0,
            done: true,
        }
    }

    /// Follow every line one move further.
    pub fn step(&mut self) {
        if self.done {
            return;
        }
        let mut next = Vec::new();
        for line in &self.front {
            for action in hints(&line.game) {
                let Some(line) = line.then(action) else {
                    continue;
                };
                if !self.seen.insert(position(&line.game)) {
                    continue;
                }
                if line.game.is_won() {
                    self.best = line;
                    self.done = true;
                    return;
                }
                if matches!(action, Action::DealRow | Action::Redeal | Action::Fill) {
                    self.dealt.push(line);
                } else {
                    next.push(line);
                }
            }
        }
        next.sort_by_key(Line::rank);
        self.left.extend(next.split_off(next.len().min(self.width)));
        for lines in [&mut self.left, &mut self.dealt] {
            lines.sort_by_key(Line::rank);
            lines.truncate(8 * self.width);
        }
        self.idle += 1;
        if let Some(line) = next.first().filter(|line| line.value > self.top) {
            (self.top, self.idle) = (line.value, 0);
        }
        if next.is_empty() || self.idle > self.patience {
            let from = if self.dealt.is_empty() {
                &mut self.left
            } else {
                &mut self.dealt
            };
            next = from.drain(..from.len().min(self.width)).collect();
            if let Some(line) = next.first() {
                (self.top, self.idle) = (line.value, 0);
            }
        }
        if let Some(line) = next.first().filter(|line| line.rank() < self.best.rank()) {
            self.best = line.clone();
        }
        self.steps -= 1;
        self.done = next.is_empty() || self.steps == 0;
        self.front = next;
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn is_won(&self) -> bool {
        self.best.game.is_won()
    }

    /// Whether this deal shows more of the game than `other`.
    pub fn beats(&self, other: &Self) -> bool {
        (self.is_won(), self.best.value) > (other.is_won(), other.best.value)
    }

    /// The best way found so far, from the start of the deal.
    pub fn moves(&self) -> Vec<Action> {
        let steps = std::iter::successors(self.best.last.as_ref(), |step| step.before.as_ref());
        let mut moves: Vec<_> = steps.map(|step| step.action).collect();
        moves.reverse();
        moves
    }
}

fn position(game: &RuleGame) -> u64 {
    let mut hasher = DefaultHasher::new();
    for zone in &game.view().zones {
        zone.cards.len().hash(&mut hasher);
        for card in zone.cards {
            (card.card.suit as u8, card.card.rank.value(), card.face_up).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// How promising a position looks, by what is the same in every game: cards home
/// or gone, open cards, cards in order, empty piles and free cards that
/// go home early.
fn value(game: &RuleGame) -> i32 {
    let spec = game.spec();
    if spec.hands.is_some() {
        return 4 * game.hand_points() as i32;
    }
    let built = spec
        .rules
        .iter()
        .any(|rule| rule.to == ZoneRole::Foundation);
    let down = homes_go_down(spec);
    let cleared = |role| match spec.win {
        WinRule::ZonesEmpty(goal) => role == goal || role == ZoneRole::Pyramid,
        _ => false,
    };
    let mut total = 2 * in_order(game) as i32;
    if spec.gap_redeals().is_some() {
        total += (0..4)
            .map(|row| 4 * game.gap_prefix(row) as i32)
            .sum::<i32>();
    }
    for zone in game.view().zones {
        let cards = zone.cards.len() as i32;
        if cleared(zone.role) {
            total -= 6 * cards;
        }
        total += match zone.role {
            ZoneRole::Foundation | ZoneRole::Discard => 6 * cards,
            ZoneRole::Tableau | ZoneRole::Pyramid if cards == 0 => 4,
            ZoneRole::Cell => -2 * cards,
            ZoneRole::Stock | ZoneRole::Waste => 0,
            _ => {
                let open = zone.cards.iter().filter(|card| card.face_up);
                let mut first = u8::MAX;
                let mut worth = 0;
                for card in open {
                    let rank = card.card.rank.value();
                    let turn = if down {
                        Rank::King.value() - rank
                    } else {
                        rank
                    };
                    // A card on top of one that goes home earlier delays that one.
                    worth += if built && first < turn { 1 } else { 3 };
                    first = first.min(turn);
                }
                worth
            }
        };
    }
    total
}

/// Whether every foundation starts high and is built down.
fn homes_go_down(spec: &GameSpec) -> bool {
    let home = ZoneRole::Foundation;
    let mut zones = spec.zones.iter();
    let mut rules = spec.rules.iter().filter(|rule| rule.to == home);
    zones.all(|zone| zone.role != home || zone.onto_override.is_none())
        && rules.all(|rule| rule.onto.rank == RankStep::Descending)
}

/// How many cards in the columns lie on one that they can move together with.
fn in_order(game: &RuleGame) -> usize {
    let spec = game.spec();
    let tableau = ZoneRole::Tableau;
    let between = spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (tableau, tableau));
    let link = spec.collect.map(|rule| rule.link).or_else(|| {
        between.map(|rule| match rule.max_run {
            MaxRun::One => rule.onto,
            _ => rule.run,
        })
    });
    let Some(link) = link else { return 0 };
    let piles = spec.zones_of(tableau).into_iter();
    piles
        .flat_map(|zone| {
            let link = spec.zones[zone.index()].run_override.unwrap_or(link);
            game.zone(zone).windows(2).map(move |pair| (link, pair))
        })
        .filter(|(link, pair)| pair[0].face_up && link.holds(pair[1].card, pair[0].card))
        .count()
}

#[cfg(test)]
mod tests;
