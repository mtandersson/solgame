//! Rule-family queries over any spec with foundations: quick foundation moves,
//! conservative autoplay and the complete finish plan. They only read the
//! position and propose [`Action`]s; the caller applies them.

use super::{Action, EmptyAccepts, Game as _, RankStep, RuleGame, SuitRule, ZoneId, ZoneRole};
use crate::{Rank, Suit};

/// Cards of this suit already on foundations.
fn home(game: &RuleGame, suit: Suit) -> usize {
    game.spec()
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .flat_map(|f| game.zone(f))
        .filter(|c| c.card.suit == suit)
        .count()
}

/// Move the top card of `from` to a foundation, if one accepts it.
pub fn foundation_action(game: &RuleGame, from: ZoneId) -> Option<Action> {
    let role = game.spec().zones.get(from.index())?.role;
    if matches!(role, ZoneRole::Foundation | ZoneRole::Stock) {
        return None;
    }
    game.spec()
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .map(|to| Action::Move { from, count: 1, to })
        .find(|&a| game.can_apply(a))
}

/// A legal foundation move whose opposite-colour cards one rank lower are already
/// home, so the card can never be needed on the tableau. Looks at waste, cell and
/// tableau tops, in that order.
pub fn safe_foundation_action(game: &RuleGame) -> Option<Action> {
    let spec = game.spec();
    // One-stack wrapping targets, Two-start wrapping piles and ascending mixed-suit
    // foundations do not satisfy the ordinary Ace-first safety bound.
    if spec.rules.iter().any(|rule| {
        rule.to == ZoneRole::Foundation
            && (rule.onto.rank == RankStep::AdjacentWrap
                || (rule.onto.rank == RankStep::AscendingWrap
                    && rule.empty == EmptyAccepts::Rank(Rank::Two))
                || (rule.onto.rank == RankStep::Ascending && rule.onto.suit == SuitRule::Any))
    }) {
        return None;
    }
    [ZoneRole::Waste, ZoneRole::Cell, ZoneRole::Tableau]
        .into_iter()
        .flat_map(|role| spec.zones_of(role))
        .filter_map(|from| foundation_action(game, from))
        .find(|&action| {
            let Action::Move { from, .. } = action else {
                return false;
            };
            let card = game.zone(from).last().expect("legal move has a card").card;
            // Suit foundations hold ranks 1..=n, so the card is rank n + 1.
            let needed = usize::from(card.rank.value()) - 1;
            Suit::ALL
                .into_iter()
                .filter(|s| s.is_red() != card.suit.is_red())
                .all(|s| home(game, s) >= needed)
        })
}

/// A complete foundation-only finish, never a partial hint. Refused while any
/// stock remains or any tableau card is face down; no draw, reveal or tableau
/// transfer is used.
pub fn finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    if game.is_won() {
        return None;
    }
    let blocked = spec.zones.iter().enumerate().any(|(i, z)| {
        let cards = game.zone(ZoneId(i as u16));
        match z.role {
            ZoneRole::Stock => !cards.is_empty(),
            ZoneRole::Tableau => cards.iter().any(|c| !c.face_up),
            _ => false,
        }
    });
    if blocked {
        return None;
    }
    let mut sim = game.clone();
    let mut plan = Vec::new();
    let sources: Vec<ZoneId> = [ZoneRole::Tableau, ZoneRole::Waste, ZoneRole::Cell]
        .into_iter()
        .flat_map(|role| spec.zones_of(role))
        .collect();
    let total: usize = (0..spec.zones.len())
        .map(|i| sim.zone(ZoneId(i as u16)).len())
        .sum();
    for _ in 0..total {
        let action = sources
            .iter()
            .find_map(|&from| foundation_action(&sim, from))?;
        sim.apply(action).ok()?;
        plan.push(action);
        if sim.is_won() {
            return Some(plan);
        }
    }
    None
}

/// A complete removal-only finish for a fully visible, foundation-less
/// position. Follow the first legal removal in engine order; never search
/// alternatives or return a partial line. Each step must grow the discard.
pub fn removal_finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    let rule = spec.pair.as_ref()?;
    if game.is_won()
        || rule.to != ZoneRole::Discard
        || spec.first_of(ZoneRole::Foundation).is_some()
    {
        return None;
    }
    let discard = spec.first_of(ZoneRole::Discard)?;
    let mut remaining = 0;
    for (index, zone) in spec.zones.iter().enumerate() {
        let id = ZoneId(index as u16);
        let cards = game.zone(id);
        if (zone.role == ZoneRole::Stock && !cards.is_empty())
            || cards.iter().any(|card| !card.face_up)
        {
            return None;
        }
        if id != discard {
            remaining += cards.len();
        }
    }

    let mut sim = game.clone();
    let mut plan = Vec::new();
    for _ in 0..remaining {
        let action = sim
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::Pair(..) | Action::Remove(_)))?;
        let discarded = sim.zone(discard).len();
        sim.apply(action).ok()?;
        if sim.zone(discard).len() <= discarded {
            return None;
        }
        plan.push(action);
        if sim.is_won() {
            return Some(plan);
        }
    }
    None
}

/// Legal actions that make progress, best first, for a Hint command. Foundation
/// moves and removals lead, then moves that turn up a face-down card, empty a pile,
/// or play from the waste or a cell, then other tableau moves, free-cell parking
/// (unless it reveals a card), a row deal and finally the stock draw. A move that only shifts a whole pile onto
/// an equivalent empty one, or taking a card back off a foundation, is never suggested. Equal
/// scores keep the engine's action order, so the list is deterministic. Never
/// changes the position.
pub fn hints(game: &RuleGame) -> Vec<Action> {
    let spec = game.spec();
    let role = |z: ZoneId| spec.zones[z.index()].role;
    let mut scored: Vec<(u8, Action)> = Vec::new();
    for action in game.legal_actions() {
        let score = match action {
            Action::Pair(..) => 95,
            Action::Remove(_) => 90,
            Action::DealRow | Action::Fill | Action::Redeal => 15,
            Action::Draw => 5,
            Action::Move { from, count, to } => {
                let pile = game.zone(from);
                let count = usize::from(count);
                let empties = count == pile.len();
                let reveals = pile.len() > count && !pile[pile.len() - count - 1].face_up;
                if role(from) == ZoneRole::Foundation {
                    continue;
                }
                // Moving to a gap changes its neighbours, even between single-card slots.
                if empties
                    && game.zone(to).is_empty()
                    && role(from) == role(to)
                    && spec.gap_redeals().is_none()
                {
                    continue;
                }
                match role(to) {
                    ZoneRole::Foundation => 100,
                    _ if reveals => 70,
                    ZoneRole::Cell => 10,
                    ZoneRole::Waste => 60,
                    _ if empties && role(from) == ZoneRole::Tableau => 50,
                    _ if matches!(role(from), ZoneRole::Waste | ZoneRole::Cell) => 40,
                    _ => 30,
                }
            }
        };
        scored.push((score, action));
    }
    scored.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
    scored.into_iter().map(|(_, action)| action).collect()
}
