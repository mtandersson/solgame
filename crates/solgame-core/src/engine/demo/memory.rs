//! Plays a memory game like someone who forgets nothing and never peeks.

use super::{Action, Game, RuleGame};
use crate::engine::ZoneId;
use crate::Card;

/// The turns from here to the end, and the finished game.
pub(super) fn play(game: &RuleGame) -> (Vec<Action>, RuleGame) {
    let mut game = game.clone();
    let mut seen: Vec<(ZoneId, Card)> = game.turned_up();
    let mut turns = Vec::new();
    while let Some(zone) = next(&game, &seen) {
        let card = game.zone(zone)[0].card;
        let action = Action::TurnUp(zone);
        if game.apply(action).is_err() {
            break;
        }
        turns.push(action);
        if !seen.contains(&(zone, card)) {
            seen.push((zone, card));
        }
        seen.retain(|&(zone, _)| !game.zone(zone).is_empty());
    }
    (turns, game)
}

fn next(game: &RuleGame, seen: &[(ZoneId, Card)]) -> Option<ZoneId> {
    let hidden: Vec<ZoneId> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::TurnUp(zone) => Some(zone),
            _ => None,
        })
        .collect();
    let partner = |zone: ZoneId, card: Card| {
        seen.iter()
            .find(|&&(other, known)| other != zone && game.is_pair(card, known))
            .map(|&(other, _)| other)
    };
    let known = if let [(zone, card)] = game.turned_up()[..] {
        partner(zone, card)
    } else {
        // Two open cards can be the start of a pair as soon as they are turned down.
        seen.iter()
            .filter(|(zone, _)| hidden.contains(zone))
            .find(|&&(zone, card)| partner(zone, card).is_some())
            .map(|&(zone, _)| zone)
    };
    let new = |zone: &&ZoneId| !seen.iter().any(|(other, _)| other == *zone);
    known.or_else(|| hidden.iter().find(new).or(hidden.first()).copied())
}
