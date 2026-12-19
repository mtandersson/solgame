//! Rule-family queries over any spec with foundations: quick foundation moves,
//! conservative autoplay and the complete finish plan. They only read the
//! position and propose [`Action`]s; the caller applies them.

use super::{Action, Game as _, RuleGame, ZoneId, ZoneRole};
use crate::Suit;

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
