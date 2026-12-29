//! Table rendering and hint overlays.

pub(crate) mod board;
pub(crate) mod pyramid;
pub(crate) mod spider;

use crate::{art, hint_cue, hint_paint};
use macroquad::prelude::Rect;
use solgame_app::{dial, generic_board::GenericBoard};
use solgame_core::engine::{Action as EngineAction, RuleGame, ZoneId, ZoneRole};

pub(crate) fn draw_hint(
    game: &RuleGame,
    layout: solgame_app::board::BoardLayout,
    waste: Option<Rect>,
    hint: EngineAction,
) {
    let rects = hint_rects(game, layout, waste, hint);
    // Clock's piles are turned; the mark follows the card, the arrow its box.
    let board = GenericBoard::new(game, layout);
    let angle = |index: usize| match hint {
        EngineAction::Move { from, to, .. } => {
            board.angle(if index + 1 == rects.len() { to } else { from })
        }
        _ => 0.,
    };
    let moves = matches!(
        hint,
        EngineAction::Move { .. } | EngineAction::CompoundMove { .. }
    );
    let marks: Vec<(Rect, f32)> = match rects.split_last() {
        // A run is marked as one stack.
        Some((&target, run)) if moves && run.len() > 1 && angle(0) == 0. => {
            let stack = run.iter().copied().reduce(|a, b| a.combine_with(b));
            stack.into_iter().chain([target]).map(|r| (r, 0.)).collect()
        }
        _ => (0..rects.len()).map(|i| (rects[i], angle(i))).collect(),
    };
    for (rect, angle) in marks {
        art::turned(rect, angle, || hint_paint::mark(rect));
    }
    let spots: Vec<Rect> = (0..rects.len())
        .map(|i| dial::bounds(rects[i], angle(i)))
        .collect();
    let indices = if moves {
        hint_cue::visible_indices(game, layout, waste)
    } else {
        Vec::new()
    };
    hint_cue::draw(
        moves || matches!(hint, EngineAction::ExtractBuried { .. }),
        matches!(hint, EngineAction::Pair(..)),
        &spots,
        &indices,
    );
}

/// The number of the hints that move the same cards, from one: they share it, a
/// colour and the mark on the cards.
fn numbers(hints: &[EngineAction]) -> Vec<usize> {
    let cards = |hint: EngineAction| match hint {
        EngineAction::Move { from, count, .. } => Some((from, usize::from(count), false)),
        EngineAction::ExtractBuried { from, index, .. } => Some((from, usize::from(index), true)),
        _ => None,
    };
    let mut seen = Vec::new();
    let number = |&hint: &EngineAction| {
        let cards = cards(hint);
        let known = seen.iter().position(|&s| cards.is_some() && s == cards);
        known.unwrap_or_else(|| {
            seen.push(cards);
            seen.len() - 1
        }) + 1
    };
    hints.iter().map(number).collect()
}

/// Whether two empty piles are the same to the player but for where they are.
fn alike(game: &RuleGame, a: ZoneId, b: ZoneId) -> bool {
    let spec = game.spec();
    let plain = |id: ZoneId| {
        let mut zone = spec.zones[id.index()].clone();
        zone.name.clear();
        zone.grid = (0, 0);
        zone
    };
    let free = |id| {
        let role = spec.zones[ZoneId::index(id)].role;
        matches!(role, ZoneRole::Cell | ZoneRole::Tableau) && game.zone(id).is_empty()
    };
    // A cell that locks a column is not like the next one, which locks another.
    let locks = |id: ZoneId| spec.zones.iter().any(|zone| zone.blocked_by.contains(&id));
    a == b
        || free(a)
            && free(b)
            && !locks(a)
            && !locks(b)
            && spec.hands.is_none()
            && spec.gap_grid().is_none()
            && spec.gallery().is_none()
            && spec.compaction.is_none()
            && plain(a) == plain(b)
}

/// The hints to draw together: of several empty piles that are alike each card gets
/// one arrow, shared out so that they do not all end in the same place.
fn worth_drawing(
    game: &RuleGame,
    board: &GenericBoard,
    hints: &[EngineAction],
) -> Vec<EngineAction> {
    let mut chosen: Vec<EngineAction> = Vec::new();
    for &hint in hints {
        let EngineAction::Move { from, count, to } = hint else {
            chosen.push(hint);
            continue;
        };
        let same = |other: &EngineAction| match *other {
            EngineAction::Move {
                from: f,
                count: c,
                to: t,
            } if (f, c) == (from, count) && alike(game, t, to) => Some(t),
            _ => None,
        };
        if chosen.iter().any(|other| same(other).is_some()) {
            continue;
        }
        let used = |pile: ZoneId| {
            let ends = |other: &&EngineAction| matches!(other, EngineAction::Move { to, .. } if *to == pile);
            chosen.iter().filter(ends).count()
        };
        let x = |pile| board.slot(pile).map_or(0., |r| r.center().x);
        let far = |pile| (x(pile) - x(from)).abs() as u32;
        let best = hints
            .iter()
            .filter_map(same)
            .min_by_key(|&pile| (used(pile), far(pile)))
            .unwrap_or(to);
        chosen.push(EngineAction::Move {
            from,
            count,
            to: best,
        });
    }
    chosen
}

/// Every hint at once. The cards of each have a number and a colour of their own,
/// which the arrows from them carry too. False when there were more groups of cards
/// than there is room for; the best ones are drawn.
pub(crate) fn draw_all_hints(
    game: &RuleGame,
    layout: solgame_app::board::BoardLayout,
    waste: Option<Rect>,
    hints: &[EngineAction],
) -> bool {
    let board = GenericBoard::new(game, layout);
    let indices = hint_cue::visible_indices(game, layout, waste);
    let hints = &worth_drawing(game, &board, hints);
    let numbers = numbers(hints);
    let goal = |hint: EngineAction| match hint {
        EngineAction::Move { to, .. } | EngineAction::ExtractBuried { to, .. } => Some(to),
        _ => None,
    };
    let mut arrows = Vec::new();
    let mut badges = Vec::new();
    let mut marked = Vec::new();
    let mut all_fit = true;
    for (i, (&hint, &number)) in hints.iter().zip(&numbers).enumerate() {
        let mut spots = hint_rects(game, layout, waste, hint);
        let Some(to) = goal(hint) else {
            let places: Option<Vec<_>> = spots
                .iter()
                .map(|&card| hint_cue::badge_on(card, &badges))
                .collect();
            let Some(places) = places else {
                all_fit = false;
                continue;
            };
            badges.extend(places.into_iter().map(|at| (at, number)));
            for card in spots {
                if !marked.contains(&card) {
                    marked.push(card);
                    hint_paint::mark(card);
                }
            }
            continue;
        };
        let Some(target) = spots.pop() else {
            continue;
        };
        let (EngineAction::Move { from, .. } | EngineAction::ExtractBuried { from, .. }) = hint
        else {
            continue;
        };
        if let Some(run) = spots.iter().copied().reduce(|a, b| a.combine_with(b)) {
            if numbers.iter().position(|&n| n == number) == Some(i) {
                art::turned(run, board.angle(from), || {
                    hint_paint::mark_numbered(run, number);
                });
            }
        }
        // Arrows to one pile end side by side.
        let same = |other: &&EngineAction| goal(**other) == Some(to);
        let place = hints[..i].iter().filter(same).count();
        let all = hints.iter().filter(same).count();
        let share = (place + 1) as f32 / (all + 1) as f32 - 0.5;
        let mut target = dial::bounds(target, board.angle(to));
        target.x += target.w * share;
        let mut spots: Vec<Rect> = spots
            .iter()
            .map(|&r| dial::bounds(r, board.angle(from)))
            .collect();
        spots.push(target);
        let points = hint_cue::way(&spots, &indices);
        let (Some(&tail), Some(tip)) = (points.first(), hint_cue::before_tip(&points, place))
        else {
            continue;
        };
        arrows.push((points, number));
        for at in [tail, tip] {
            if !badges.contains(&(at, number)) {
                badges.push((at, number));
            }
        }
    }
    // The best hints are first in the list and lie on top.
    for (points, number) in arrows.iter().rev() {
        hint_paint::arrow_numbered(points, *number);
    }
    for &(at, number) in badges.iter().rev() {
        hint_paint::badge(at, number);
    }
    all_fit
}

/// Rectangles that show a hint: the cards to move and the pile they go to.
pub(crate) fn hint_rects(
    game: &RuleGame,
    layout: solgame_app::board::BoardLayout,
    waste: Option<Rect>,
    hint: EngineAction,
) -> Vec<Rect> {
    let board = GenericBoard::new(game, layout);
    let top = |zone: ZoneId| {
        if Some(zone) == game.spec().first_of(ZoneRole::Waste) && waste.is_some() {
            return waste;
        }
        board
            .card_rects(game, zone)
            .last()
            .copied()
            .or_else(|| board.slot(zone))
    };
    let stock = || game.spec().first_of(ZoneRole::Stock).and_then(top);
    match hint {
        EngineAction::Move { from, count, to } | EngineAction::CompoundMove { from, count, to } => {
            if count == 1 {
                return top(from).into_iter().chain(top(to)).collect();
            }
            let spots = board.card_rects(game, from);
            let at = spots.len().saturating_sub(usize::from(count));
            let source = if spots.is_empty() {
                board.slot(from).into_iter().collect()
            } else {
                spots[at..].to_vec()
            };
            source.into_iter().chain(top(to)).collect()
        }
        EngineAction::ExtractBuried { from, index, to } => {
            let source = board
                .card_rects(game, from)
                .get(usize::from(index))
                .copied();
            source.into_iter().chain(top(to)).collect()
        }
        EngineAction::Draw | EngineAction::DealRow | EngineAction::Fill | EngineAction::Redeal => {
            stock().into_iter().collect()
        }
        EngineAction::Remove(z) | EngineAction::TurnLastReserve(z) | EngineAction::TurnUp(z) => {
            top(z).into_iter().collect()
        }
        EngineAction::Pair(..) => {
            let zones = game.removed_by(hint);
            zones.into_iter().filter_map(top).collect()
        }
        EngineAction::RemoveGroup(group) => group
            .as_slice()
            .iter()
            .filter_map(|&zone| top(zone))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ways_for_the_same_cards_share_a_number() {
        let (a, b, c) = (ZoneId(1), ZoneId(2), ZoneId(3));
        let go = |from, count, to| EngineAction::Move { from, count, to };
        let hints = [go(a, 1, b), go(b, 1, c), go(a, 1, c), go(a, 2, c)];
        assert_eq!(numbers(&hints), [1, 2, 1, 3]);
        let pairs = [EngineAction::Pair(a, b), EngineAction::Pair(a, c)];
        assert_eq!(numbers(&pairs), [1, 2]);
    }

    #[test]
    fn empty_places_that_differ_all_keep_their_arrow() {
        use solgame_core::engine::{assist, registry};
        let mut checked = 0;
        for entry in registry::entries() {
            let game = entry.start(5).unwrap();
            // Scoring squares, and cells that each lock another column.
            if game.spec().hands.is_some() || game.spec().id.as_str() == "flipper" {
                let hints = assist::hints(&game);
                let drawn = worth_drawing(&game, &GenericBoard::for_game(&game), &hints);
                assert_eq!(drawn, hints, "{}", game.spec().id);
                checked += 1;
            }
        }
        assert!(checked > 1);
    }

    #[test]
    fn each_card_gets_one_arrow_to_free_cells_that_are_alike() {
        use solgame_core::engine::{assist, freecell::FREECELL, registry};
        let game = registry::lookup_str(FREECELL).unwrap().start(5).unwrap();
        let hints = assist::hints(&game);
        let drawn = worth_drawing(&game, &GenericBoard::for_game(&game), &hints);
        let to_cells = |actions: &[EngineAction]| {
            let mut ends: Vec<_> = actions
                .iter()
                .filter_map(|action| match *action {
                    EngineAction::Move { from, to, .. }
                        if game.spec().zones[to.index()].role == ZoneRole::Cell =>
                    {
                        Some((to, from))
                    }
                    _ => None,
                })
                .collect();
            ends.sort();
            ends
        };
        let (all, few) = (to_cells(&hints), to_cells(&drawn));
        assert_eq!((all.len(), few.len()), (32, 8));
        for cell in game.spec().zones_of(ZoneRole::Cell) {
            assert_eq!(few.iter().filter(|(to, _)| *to == cell).count(), 2);
        }
        // Everything else is still there.
        assert_eq!(hints.len() - all.len(), drawn.len() - few.len());
    }
}
