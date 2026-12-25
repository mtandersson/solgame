//! Whether a deal can still be won, judged only by what the player can know.
//!
//! The player knows the open cards, the cards that were open earlier, and which
//! cards must therefore still be hidden, but not where those are. A deal is
//! [`Verdict::Dead`] only if no order of the unseen cards leads to a win from here.
//!
//! Two methods work together. [`reach`] proves cheaply that some card can never
//! leave its place. [`DeadEndSearch`] plays every line, and lets an unseen card turn
//! out to be each card it could be. If all lines end without a win, the deal is
//! lost. Neither ever reads an unseen card: a verdict tells nothing about them.

mod pairs;
mod reach;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

use super::rules::Seen;
use super::{
    Action, Course, EmptyAccepts, Game as _, GameSpec, PairReach, RuleGame, WinRule, ZoneRole,
};

/// Positions looked at before the search gives up.
const MOST_POSITIONS: usize = 15_000;
/// Boards kept for later before the search gives up.
const MOST_WAITING: usize = 8_000;
/// Ways one move can turn out before the search gives up.
const MOST_OUTCOMES: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// No order of the unseen cards leads to a win from here.
    Dead,
    /// At least one line, with the unseen cards in some order, wins.
    Open,
    /// Too much to look through.
    Unknown,
}

/// A board of the search, and what the player has seen on the way to it.
struct Position {
    game: RuleGame,
    seen: Seen,
    /// What has not been played from here yet, the next one last.
    actions: Vec<Action>,
}

/// A search for a win that can be spread over many frames.
pub struct DeadEndSearch {
    waiting: Vec<Position>,
    /// What the last move led to, not looked at yet.
    outcomes: Vec<(RuleGame, Seen)>,
    /// The boards that were met, as [`Table::key`] writes them.
    met: HashSet<Box<[u8]>>,
    table: Table,
    rules: reach::Tables,
    /// The proof about pairs, until it has been worked out.
    pairs: Option<pairs::Pairs>,
    verdict: Option<Verdict>,
}

impl DeadEndSearch {
    pub fn new(game: &RuleGame) -> Self {
        let mut search = Self {
            waiting: Vec::new(),
            outcomes: Vec::new(),
            met: HashSet::new(),
            table: Table::new(game.spec()),
            rules: reach::Tables::new(game.spec()),
            pairs: None,
            verdict: None,
        };
        search.verdict = if game.is_won() {
            Some(Verdict::Open)
        } else if !is_judged(game.spec()) || shuffles_again(game) {
            Some(Verdict::Unknown)
        } else {
            let seen = game.seen_cards();
            if !reach::may_win(game, &seen, &search.rules) {
                Some(Verdict::Dead)
            } else {
                search.pairs = pairs::Pairs::new(game, &seen, &search.rules);
                search.add(game.proof_position(), seen);
                None
            }
        };
        search
    }

    /// The verdict on this board at once, however long it takes.
    pub fn judge(game: &RuleGame) -> Verdict {
        let mut search = Self::new(game);
        loop {
            if let Some(verdict) = search.step() {
                return verdict;
            }
        }
    }

    /// Do a little more of the search. `None` while there is more to do.
    pub fn step(&mut self) -> Option<Verdict> {
        if self.verdict.is_none() {
            self.verdict = self.advance();
            if self.verdict.is_some() {
                self.waiting = Vec::new();
                self.outcomes = Vec::new();
                self.met = HashSet::new();
            }
        }
        self.verdict
    }

    fn advance(&mut self) -> Option<Verdict> {
        if let Some(pairs) = &mut self.pairs {
            let may_win = pairs.step(&self.rules)?;
            self.pairs = None;
            return (!may_win).then_some(Verdict::Dead);
        }
        if let Some((game, seen)) = self.outcomes.pop() {
            if game.is_won() {
                return Some(Verdict::Open);
            }
            self.add(game, seen);
            let too_much = self.met.len() > MOST_POSITIONS || self.waiting.len() > MOST_WAITING;
            return too_much.then_some(Verdict::Unknown);
        }
        let Some(position) = self.waiting.last_mut() else {
            return Some(Verdict::Dead);
        };
        let Some(action) = position.actions.pop() else {
            self.waiting.pop();
            return None;
        };
        let all = turn_out(&position.game, &position.seen, action, &mut self.outcomes);
        (!all).then_some(Verdict::Unknown)
    }

    /// Keep a board to be played on, unless it was met before or is lost.
    fn add(&mut self, game: RuleGame, seen: Seen) {
        if self.met.insert(self.table.key(&game, &seen))
            && reach::may_win(&game, &seen, &self.rules)
        {
            let actions = actions_to_try(&game);
            self.waiting.push(Position {
                game,
                seen,
                actions,
            });
        }
    }
}

/// Everything the rules allow, the most promising last.
fn actions_to_try(game: &RuleGame) -> Vec<Action> {
    let mut actions = game.legal_actions();
    // This redeal is only offered as a last resort, but is allowed earlier.
    if !actions.contains(&Action::Redeal) && game.can_apply(Action::Redeal) {
        actions.push(Action::Redeal);
    }
    // Cards that go home win soonest.
    actions.sort_by_key(|action| match action {
        Action::Move { to, .. } => game.spec().zones[to.index()].role == ZoneRole::Foundation,
        Action::Remove(_) | Action::Pair(..) | Action::RemoveGroup(_) => true,
        _ => false,
    });
    actions
}

/// Every way `action` can turn out, one for each set of cards it may turn up.
/// `false` when there are too many.
fn turn_out(
    game: &RuleGame,
    seen: &Seen,
    action: Action,
    outcomes: &mut Vec<(RuleGame, Seen)>,
) -> bool {
    let mut after = game.clone();
    if after.apply(action).is_err() {
        return true;
    }
    after.forget_history();
    let Some(&turned) = after.newly_seen(seen).first() else {
        outcomes.push((after, seen.clone()));
        return outcomes.len() <= MOST_OUTCOMES;
    };
    // It may be any unseen card. Which one can decide what happens next, for example
    // whether a run is complete, so the move is played again for each of them.
    let mut seen_now = seen.clone();
    seen_now[turned] = true;
    let mut tried = Vec::new();
    let unseen: Vec<_> = game
        .spec()
        .zones
        .iter()
        .enumerate()
        .flat_map(|(i, _)| game.zone(super::ZoneId(i as u16)))
        .filter(|card| !seen[card.instance.0])
        .map(|card| (card.instance.0, card.card))
        .collect();
    for (instance, card) in unseen {
        if tried.contains(&card) {
            continue;
        }
        tried.push(card);
        let mut guess = game.clone();
        guess.trade_places(turned, instance);
        if !turn_out(&guess, &seen_now, action, outcomes) {
            return false;
        }
    }
    true
}

/// Whether the rules let the player see where the next cards come from. In a memory
/// game nothing may be said about closed cards, and Clock plays itself.
fn is_judged(spec: &GameSpec) -> bool {
    !spec.is_memory()
        && spec.clock.is_none()
        && spec.hands.is_none()
        // There is always another shuffle, or another call.
        && !matches!(spec.course, Some(Course::ForcedCard | Course::Calls))
}

/// Whether a shuffle can still change everything.
fn shuffles_again(game: &RuleGame) -> bool {
    let spec = game.spec();
    spec.redeals_shuffle()
        && spec
            .manual_redeal_limit()
            .is_some_and(|limit| game.redeals_used() < limit)
}

/// Which piles of a game are alike, so that boards that differ only in their order
/// count as one.
struct Table {
    alike: Vec<Vec<usize>>,
    counts_redeals: bool,
}

impl Table {
    fn new(spec: &GameSpec) -> Self {
        let order_matters = spec.gather.is_some()
            || spec.course.is_some()
            || spec.rotations.is_some()
            || spec.heads.is_some()
            || spec.wakes_reserves
            || spec.open_pack_row()
            || spec.has_manual_redeal()
            || spec.gap_grid().is_some()
            || matches!(spec.win, WinRule::ColoursApart(_))
            || spec.reach.is_some()
            || spec.clock.is_some()
            || spec.compaction.is_some()
            || spec
                .pair
                .as_ref()
                .is_some_and(|rule| rule.reach != PairReach::Any);
        let mut alike: Vec<Vec<usize>> = Vec::new();
        for (index, zone) in spec.zones.iter().enumerate() {
            let covers = |other: &super::ZoneSpec| {
                other
                    .blocked_by
                    .iter()
                    .any(|blocker| blocker.index() == index)
            };
            let first_home_leads = zone.role == ZoneRole::Foundation
                && (spec.home_order.is_some()
                    || spec
                        .rules
                        .iter()
                        .any(|rule| rule.empty == EmptyAccepts::FoundationBase));
            let refilled = spec.refill.is_some_and(|rule| {
                [Some(rule.to), Some(rule.from), rule.fallback].contains(&Some(zone.role))
            });
            let feeds = |other: &super::ZoneSpec| {
                other
                    .refilled_by
                    .iter()
                    .any(|source| source.index() == index)
            };
            let named = |other: &super::ZoneSpec| {
                let is_this = |zone: super::ZoneId| zone.index() == index;
                other.opens_after.is_some_and(is_this)
                    || other.starts_over.is_some_and(|over| is_this(over.column))
                    || other
                        .closed_to
                        .as_ref()
                        .is_some_and(|closed| closed.piles.iter().copied().any(is_this))
            };
            let own_place = order_matters
                || spec.zones.iter().any(named)
                || first_home_leads
                || refilled
                || !zone.refilled_by.is_empty()
                || spec.zones.iter().any(feeds)
                || !zone.blocked_by.is_empty()
                || zone.foundation_indicator.is_some()
                || spec.zones.iter().any(covers)
                || matches!(zone.role, ZoneRole::Stock | ZoneRole::Waste);
            let same = alike.iter_mut().find(|group| {
                let mut other = spec.zones[group[0]].clone();
                other.name.clone_from(&zone.name);
                other.grid = zone.grid;
                !own_place && other == *zone
            });
            match same {
                Some(group) => group.push(index),
                None => alike.push(vec![index]),
            }
        }
        Self {
            alike,
            // An unlimited count would make every pass look new.
            counts_redeals: spec
                .stock
                .is_none_or(|policy| policy.redeal_limit().is_some())
                && !spec.has_unlimited_redeal(),
        }
    }

    /// The board as the player knows it. Equal keys can be played on alike.
    fn key(&self, game: &RuleGame, seen: &Seen) -> Box<[u8]> {
        const UNSEEN: u8 = 0xff;
        const END: u8 = 0xfe;
        let spec = game.spec();
        let zone = |index: usize| game.zone(super::ZoneId(index as u16));
        // A row from the stock goes to the piles in their order.
        let row_to_come = spec.deal_row.is_some_and(|row| {
            game.redeals_used() < row.redeals
                || spec
                    .zones_of(ZoneRole::Stock)
                    .iter()
                    .any(|&stock| !game.zone(stock).is_empty())
        });
        let mut key = Vec::with_capacity(seen.len() + spec.zones.len() + 5);
        key.push(if self.counts_redeals {
            game.redeals_used()
        } else {
            0
        });
        key.push(game.remaining_buried_draw().into());
        key.extend(game.flags());
        let last = game.last_side_played().or(game.open_pack());
        key.push(last.map_or(0, |zone| zone.0 as u8 + 1));
        for group in &self.alike {
            let mut piles: Vec<Vec<u8>> = group
                .iter()
                .map(|&index| {
                    let cards = zone(index).iter().map(|card| {
                        if !seen[card.instance.0] {
                            return UNSEEN;
                        }
                        let rank = card.card.rank.value().min(14);
                        rank | (card.card.suit as u8) << 4 | u8::from(!card.face_up) << 6
                    });
                    let mut pile: Vec<u8> = cards.collect();
                    // Nobody needs to know in which order cards were removed.
                    if spec.zones[index].role == ZoneRole::Discard {
                        pile.sort_unstable();
                    }
                    pile
                })
                .collect();
            if !row_to_come {
                piles.sort_unstable();
            }
            for pile in piles {
                key.extend(pile);
                key.push(END);
            }
        }
        key.into()
    }
}
