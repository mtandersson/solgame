//! Rule-family queries over any spec with foundations: quick foundation moves,
//! conservative autoplay and the complete finish plan. They only read the
//! position and propose [`Action`]s; the caller applies them.

use super::{
    Action, ColourRule, DealRowWidth, DealStep, EmptyAccepts, Event, Game as _, GameSpec, Link,
    MaxRun, MoveRule, RankStep, Redeals, RuleGame, SuitRule, WinRule, ZoneId, ZoneRole,
};
use crate::{Card, Rank, Suit};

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

/// The place of `rank` in a home that starts at `base`, or `None` when homes
/// built this way cannot hold a whole suit.
fn home_position(step: RankStep, base: Rank, rank: Rank) -> Option<usize> {
    let advance = match step {
        RankStep::Ascending if base == Rank::Ace => 1,
        RankStep::Descending if base == Rank::King => 12,
        RankStep::AscendingWrap => 1,
        RankStep::DescendingWrap => 12,
        RankStep::Advance(by) => by.value(),
        _ => return None,
    };
    let (base, rank) = (base.value() - 1, rank.value() - 1);
    (0..13)
        .find(|&i| (base + i * advance) % 13 == rank)
        .map(usize::from)
}

/// Whether the rules allow judging a single foundation move on its own: suited
/// homes, one per suit and deck, that end up with every card, and nothing that
/// removes, collects or rearranges cards behind the player's back.
fn has_plain_homes(game: &RuleGame) -> bool {
    use ZoneRole::Foundation;
    let spec = game.spec();
    let homes = spec.zones.iter().filter(|zone| zone.role == Foundation);
    spec.win == WinRule::AllCardsIn(Foundation)
        && spec.run_suits.is_none()
        && spec.collect.is_none()
        && spec.pair.is_none()
        && spec.compaction.is_none()
        && spec.reach.is_none()
        && spec.clock.is_none()
        && homes.clone().count() == Suit::ALL.len() * usize::from(spec.decks)
        && homes.clone().all(|zone| {
            zone.onto_override.is_none()
                && zone.rank_groups.is_none()
                && zone.foundation_indicator.is_none()
                && zone.capacity.is_none_or(|most| most >= 13)
        })
        && spec
            .rules
            .iter()
            .filter(|rule| rule.to == Foundation)
            .all(|rule| rule.onto.suit == SuitRule::Same)
}

/// Whether taking the last card of `from` would change what the stock or a
/// reserve does next, which can be worse than leaving the card.
fn emptying_matters(game: &RuleGame, from: ZoneId) -> bool {
    let spec = game.spec();
    let role = spec.zones[from.index()].role;
    let holds_cards = |role: ZoneRole| {
        spec.zones_of(role)
            .into_iter()
            .any(|zone| !game.zone(zone).is_empty())
    };
    // An empty waste still feeds a refill while the stock can be turned to it.
    let feeds =
        |role| holds_cards(role) || (role == ZoneRole::Waste && holds_cards(ZoneRole::Stock));
    let refills = spec.refill.as_ref().is_some_and(|refill| {
        refill.to == role && (feeds(refill.from) || refill.fallback.is_some_and(feeds))
    });
    let steers_row = spec.deal_row.is_some_and(|row| {
        let by_vacancy = match row.width {
            DealRowWidth::OccupiedOnly => row.to == role,
            DealRowWidth::DivertFinalPartial { to } => to == role,
            DealRowWidth::Full | DealRowWidth::AllowFinalPartial => false,
        };
        (by_vacancy || (row.require_no_empty && row.to == role)) && holds_cards(ZoneRole::Stock)
    });
    game.zone(from).len() == 1 && (refills || steers_row)
}

/// Whether a gap must be filled before the stock can deal its next row. Any
/// loose card may be the one the player wants to put there.
fn gap_wants_a_card(game: &RuleGame) -> bool {
    let spec = game.spec();
    let is_empty = |zone: ZoneId| game.zone(zone).is_empty();
    spec.deal_row.is_some_and(|row| {
        row.require_no_empty
            && spec.zones_of(row.to).into_iter().any(is_empty)
            && !spec.zones_of(ZoneRole::Stock).into_iter().all(is_empty)
    })
}

/// A legal foundation move that takes nothing useful away from the player, at
/// any point of the deal. The card is no longer of use anywhere else:
///
/// - Every card that the rules could ever let lie on it is home already, so it
///   is not needed as a support. Where the rules let cards come back from the
///   homes, the player can still take this one back too.
/// - Every lower card of its suit is home, in all decks. The other copy of the
///   card can then go home just as freely, whichever goes first.
/// - Playing it does not change which cards the stock or a refill brings out
///   later. A waste card is left alone while several cards are
///   turned at a time and the waste can still be turned over, and every card
///   while a gap has to be filled before the next row.
///
/// In games that gather the piles and deal them again, such as Cruel, every card
/// that leaves changes the next redeal. The card still goes: the player expects
/// it to, and a search of 200 Cruel deals found none that this made unwinnable.
///
/// It may turn up the card below, as the same move does by hand. Games whose
/// homes work differently (see `has_plain_homes`) get no answer. Looks at
/// waste, cell, reserve and tableau tops, in that order.
pub fn safe_foundation_action(game: &RuleGame) -> Option<Action> {
    use ZoneRole::{Cell, Foundation, Reserve, Tableau, Waste};
    if game.is_won() || !has_plain_homes(game) || gap_wants_a_card(game) {
        return None;
    }
    let spec = game.spec();
    let homes = spec.zones_of(Foundation);
    // All homes start at one rank; until it is known, nothing is safe.
    let mut base = None;
    for &home in &homes {
        let rank = match game.zone(home).first() {
            Some(bottom) => bottom.card.rank,
            None => game.vacancy(home)?.rank?,
        };
        if base.replace(rank).is_some_and(|other| other != rank) {
            return None;
        }
    }
    let base = base?;
    let mut steps = spec
        .rules
        .iter()
        .filter(|rule| rule.to == Foundation)
        .map(|rule| rule.onto.rank);
    let step = steps.next()?;
    if steps.any(|other| other != step) {
        return None;
    }

    let decks = usize::from(spec.decks);
    let all_home = |card: Card| {
        homes
            .iter()
            .flat_map(|&home| game.zone(home))
            .filter(|placed| placed.card == card)
            .count()
            == decks
    };
    // Links that decide what may be put on a card outside the homes.
    let links: Vec<Link> = spec
        .rules
        .iter()
        .filter(|rule| {
            rule.to != Foundation
                && spec
                    .zones
                    .iter()
                    .any(|zone| zone.role == rule.to && zone.capacity != Some(1))
        })
        .map(|rule| rule.onto)
        .chain(
            spec.zones
                .iter()
                .filter(|zone| zone.role != Foundation)
                .filter_map(|zone| zone.onto_override),
        )
        .collect();
    let deck = || {
        Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
    };
    let turns_over = spec.stock.is_some_and(|stock| {
        stock.draw > 1
            && match stock.redeals {
                Redeals::Unlimited => true,
                Redeals::Limited(limit) => game.redeals_used() < limit,
            }
    });

    [Waste, Cell, Reserve, Tableau]
        .into_iter()
        .filter(|&role| !(role == Waste && turns_over))
        .flat_map(|role| spec.zones_of(role))
        .find_map(|from| {
            let card = game.zone(from).last().filter(|top| top.face_up)?.card;
            let place = home_position(step, base, card.rank)?;
            let lower = |other: &Card| {
                other.suit == card.suit
                    && home_position(step, base, other.rank).is_some_and(|i| i < place)
            };
            let settled = deck().filter(lower).all(all_home)
                && deck()
                    .filter(|&other| links.iter().any(|link| link.holds(other, card)))
                    .all(all_home);
            if !settled || emptying_matters(game, from) {
                return None;
            }
            homes
                .iter()
                .filter(|&&home| game.zone(home).len() == place)
                .map(|&to| Action::Move { from, count: 1, to })
                .find(|&action| game.can_apply(action))
        })
}

/// Trefoil's all-open, one-deck, irrevocable suited homes with finite shuffled fans.
pub fn supports_final_fan_home(spec: &GameSpec) -> bool {
    use ZoneRole::{Foundation, Stock, Tableau};
    let descending = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let ascending = Link {
        rank: RankStep::Ascending,
        ..descending
    };
    let unrestricted = Link {
        rank: RankStep::Any,
        suit: SuitRule::Any,
        ..descending
    };
    let move_to = |to, onto, empty| MoveRule {
        from: Tableau,
        to,
        max_run: MaxRun::One,
        run: unrestricted,
        onto,
        empty,
    };
    spec.decks == 1
        && spec.run_suits.is_none()
        && matches!(
            spec.deal.as_slice(),
            [
                DealStep::RankToSuitPiles {
                    role: Foundation,
                    rank: Rank::Ace
                },
                DealStep::ShuffledFans {
                    batch: 3,
                    redeals: 2,
                    one_buried_draw: false,
                },
            ]
        )
        && spec.rules.as_slice()
            == [
                move_to(Tableau, descending, EmptyAccepts::None),
                move_to(Foundation, ascending, EmptyAccepts::Rank(Rank::Ace)),
            ]
        && spec.stock.is_none()
        && spec.deal_row.is_none()
        && spec.collect.is_none()
        && spec.pair.is_none()
        && spec.compaction.is_none()
        && spec.refill.is_none()
        && spec.reach.is_none()
        && spec.clock.is_none()
        && !spec.flip_exposed
        && spec.win == WinRule::AllCardsIn(Foundation)
        && spec.zones.iter().all(|zone| {
            zone.blocked_by.is_empty()
                && match zone.role {
                    Tableau => zone.fixed_suit.is_none() && zone.capacity.is_none(),
                    Foundation => zone.fixed_suit.is_some() && zone.capacity == Some(13),
                    Stock => true, // An inert button for manual redeal, not a draw.
                    _ => false,
                }
        })
        && Suit::ALL.into_iter().all(|suit| {
            spec.zones
                .iter()
                .filter(|z| z.role == Foundation && z.fixed_suit == Some(suit))
                .count()
                == 1
        })
}

/// Safe exposed single after the final shuffled fan redeal. A rank-r card can
/// only support the same suit's r−1 on the tableau. A legal ascending home
/// already holds that unique card (or r is an Ace), and homes never return
/// cards. Moving r home early cannot obstruct a remaining move: remove its
/// own future moves from a solution, leaving all other cards with the same
/// remaining supports. Empty fans cannot be reused, and no move can refill,
/// reveal or reshuffle any pile. Before the last redeal the same move would
/// change shuffle input, so it is not safe without a complete finish proof.
pub fn final_fan_home_action(game: &RuleGame) -> Option<Action> {
    let spec = game.spec();
    if !supports_final_fan_home(spec)
        || Some(game.redeals_used()) != spec.manual_redeal_limit()
        || game.view().zones.iter().any(|zone| {
            (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
                || zone.cards.iter().any(|card| !card.face_up)
        })
    {
        return None;
    }
    spec.zones_of(ZoneRole::Tableau)
        .into_iter()
        .find_map(|from| foundation_action(game, from))
}

/// A complete foundation-only finish, never a partial hint. Refused while any
/// stock remains or any card is face down. Only direct foundation moves
/// from the tableau, waste, cells or reserve are considered.
pub fn finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    if game.is_won() {
        return None;
    }
    let blocked = spec.zones.iter().enumerate().any(|(i, z)| {
        let cards = game.zone(ZoneId(i as u16));
        (z.role == ZoneRole::Stock && !cards.is_empty()) || cards.iter().any(|c| !c.face_up)
    });
    if blocked {
        return None;
    }
    let mut sim = game.clone();
    let mut plan = Vec::new();
    let sources: Vec<ZoneId> = [
        ZoneRole::Tableau,
        ZoneRole::Waste,
        ZoneRole::Cell,
        ZoneRole::Reserve,
    ]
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
        let action = sim.legal_actions().into_iter().find(|a| {
            matches!(
                a,
                Action::Pair(..) | Action::Remove(_) | Action::RemoveGroup(_)
            )
        })?;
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

/// A complete single-target finish for a fully visible, stockless tableau.
/// Follow the first legal single-card transfer to the sole waste in engine
/// order. Never draw, rearrange, search other choices, or return a partial line.
pub fn target_finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    let board_role = |role| matches!(role, ZoneRole::Tableau | ZoneRole::Pyramid);
    if game.is_won()
        || !matches!(spec.win, WinRule::ZonesEmpty(role) if board_role(role))
        || spec.first_of(ZoneRole::Foundation).is_some()
        || spec.rules.is_empty()
        || !spec.rules.iter().all(|rule| {
            board_role(rule.from) && rule.to == ZoneRole::Waste && rule.max_run == MaxRun::One
        })
        || spec.refill.is_some()
        || spec.collect.is_some()
        || spec.pair.is_some()
        || spec.compaction.is_some()
        || spec.deal_row.is_some()
        || spec.clock.is_some()
    {
        return None;
    }
    let [target] = spec.zones_of(ZoneRole::Waste)[..] else {
        return None;
    };
    let view = game.view();
    if view.zones.iter().any(|zone| {
        (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
            || zone.cards.iter().any(|card| !card.face_up)
    }) {
        return None;
    }
    let remaining: usize = view
        .zones
        .iter()
        .filter(|zone| board_role(zone.role))
        .map(|zone| zone.cards.len())
        .sum();

    let mut sim = game.clone();
    let mut plan = Vec::new();
    for _ in 0..remaining {
        let action = sim.legal_actions().into_iter().find(|action| {
            matches!(
                *action,
                Action::Move { from, to, count: 1 }
                    if to == target && board_role(spec.zones[from.index()].role)
            )
        })?;
        let Action::Move { from, .. } = action else {
            return None;
        };
        let source_len = sim.zone(from).len();
        let target_len = sim.zone(target).len();
        sim.apply(action).ok()?;
        if sim.zone(from).len() + 1 != source_len || sim.zone(target).len() != target_len + 1 {
            return None;
        }
        plan.push(action);
        if sim.is_won() {
            return Some(plan);
        }
    }
    None
}

/// A complete collection-only finish for visible, stockless suited-run games.
/// At each step take the first legal shift that immediately completes a run.
/// Non-progressing candidates are undone on the probe; never follow them or
/// backtrack from a chosen action. Return nothing unless the entire line wins.
pub fn collection_finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    let collect = spec.collect.as_ref()?;
    if game.is_won()
        || collect.from != ZoneRole::Tableau
        || collect.to != ZoneRole::Foundation
        || collect.len != 13
        || collect.link.rank != RankStep::Descending
        || collect.link.suit != SuitRule::Same
        || collect.link.colour == ColourRule::Alternating
        || spec.win != WinRule::AllCardsIn(ZoneRole::Foundation)
        || spec.rules.is_empty()
        || !spec
            .rules
            .iter()
            .all(|rule| rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau)
        || spec.pair.is_some()
        || spec.refill.is_some()
        || spec.compaction.is_some()
        || spec.clock.is_some()
    {
        return None;
    }

    if game.view().zones.iter().any(|zone| {
        (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
            || zone.cards.iter().any(|card| !card.face_up)
    }) {
        return None;
    }
    let tableau = spec.zones_of(ZoneRole::Tableau);
    let completed = spec.zones_of(ZoneRole::Foundation);
    let count = |state: &RuleGame, zones: &[ZoneId]| {
        zones
            .iter()
            .map(|&zone| state.zone(zone).len())
            .sum::<usize>()
    };

    let mut sim = game.clone();
    let mut plan = Vec::new();
    for _ in 0..count(&sim, &tableau) / usize::from(collect.len) {
        let before_tableau = count(&sim, &tableau);
        let before_completed = count(&sim, &completed);
        let mut next = None;
        for action in sim.legal_actions() {
            if !matches!(
                action,
                Action::Move { from, to, .. }
                    if tableau.contains(&from) && tableau.contains(&to)
            ) {
                continue;
            }
            let events = sim.apply(action).ok()?;
            let swept: usize = events
                .iter()
                .filter_map(|event| match *event {
                    Event::RunCompleted { from, to, count }
                        if count == collect.len
                            && tableau.contains(&from)
                            && completed.contains(&to) =>
                    {
                        Some(usize::from(count))
                    }
                    _ => None,
                })
                .sum();
            if swept > 0
                && count(&sim, &tableau).checked_add(swept) == Some(before_tableau)
                && before_completed.checked_add(swept) == Some(count(&sim, &completed))
            {
                next = Some(action);
                break;
            }
            if !sim.undo() {
                return None;
            }
        }
        plan.push(next?);
        if sim.is_won() {
            return Some(plan);
        }
    }
    None
}

/// Whether a spec uses stockless, leftward whole-pile merges to win.
/// This is a rule-shape check, not a statement that a given board is solvable.
pub fn supports_pile_merge_finish(spec: &GameSpec) -> bool {
    spec.win == WinRule::OnePile(ZoneRole::Tableau)
        && spec
            .zones
            .iter()
            .all(|zone| matches!(zone.role, ZoneRole::Tableau | ZoneRole::Stock))
        && spec
            .reach
            .as_ref()
            .is_some_and(|reach| reach.role == ZoneRole::Tableau && !reach.offsets.is_empty())
        && !spec.rules.is_empty()
        && spec.rules.iter().all(|rule| {
            rule.from == ZoneRole::Tableau
                && rule.to == ZoneRole::Tableau
                && rule.max_run == MaxRun::WholePile
                && rule.empty == EmptyAccepts::None
        })
        && spec.stock.is_none()
        && spec.pair.is_none()
        && spec.refill.is_none()
        && spec.collect.is_none()
        && spec.compaction.is_none()
        && spec.deal_row.is_none()
        && spec.clock.is_none()
}

/// Prove a complete visible finish by always taking the first legal leftward
/// merge. Each accepted action must remove an occupied pile and conserve every
/// card. Never draw, rearrange, or return a losing prefix.
pub fn pile_merge_finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    if game.is_won()
        || !supports_pile_merge_finish(spec)
        || game.view().zones.iter().any(|zone| {
            (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
                || zone.cards.iter().any(|card| !card.face_up)
        })
    {
        return None;
    }
    let reach = spec.reach.as_ref()?;
    let mut offsets = reach.offsets.clone();
    // Match engine order (ascending source then destination) without
    // enumerating every possible partial suffix or empty destination.
    offsets.sort_unstable_by(|a, b| b.cmp(a));
    let mut occupied = spec.zones_of(ZoneRole::Tableau);
    occupied.retain(|&zone| !game.zone(zone).is_empty());
    let mut sim = game.clone();
    let mut plan = Vec::new();
    for _ in 1..occupied.len() {
        let (source, action) = occupied.iter().enumerate().find_map(|(i, &from)| {
            let count = u8::try_from(sim.zone(from).len()).ok()?;
            offsets.iter().find_map(|&offset| {
                let to = *occupied.get(i.checked_sub(usize::from(offset))?)?;
                let action = Action::Move { from, to, count };
                sim.can_apply(action).then_some((i, action))
            })
        })?;
        let Action::Move { from, to, count } = action else {
            return None;
        };
        let merged_len = sim.zone(to).len() + usize::from(count);
        sim.apply(action).ok()?;
        // Everything stays on the tableau, with exactly one source emptied.
        if !sim.zone(from).is_empty() || sim.zone(to).len() != merged_len {
            return None;
        }
        occupied.remove(source);
        plan.push(action);
        if sim.is_won() {
            return Some(plan);
        }
    }
    None
}

/// Prove a complete visible gap-grid finish using only monotone placements.
/// Each move must extend a left-anchored suited prefix without taking a card
/// from any existing prefix. Never redeal or return an unfinished line.
pub fn gap_finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    if game.is_won()
        || game.spec().gap_redeals().is_none()
        || game.view().zones.iter().any(|zone| {
            (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
                || zone.cards.iter().any(|card| !card.face_up)
        })
    {
        return None;
    }
    // The suited-grid rule validates four rows of thirteen slots, with
    // twelve protected cards per completed row and a trailing gap.
    let mut sim = game.clone();
    let mut previous: [usize; 4] = std::array::from_fn(|row| sim.gap_prefix(row));
    let mut plan = Vec::new();
    for _ in previous.iter().sum::<usize>()..48 {
        let action = sim.legal_actions().into_iter().find(|action| {
            matches!(
                *action,
                Action::Move { from, to, count: 1 }
                    if from.index() < 52 && to.index() < 52
                        && from.index() % 13 >= previous[from.index() / 13]
                        && to.index() % 13 == previous[to.index() / 13]
                        && to.index() % 13 < 12
            )
        })?;
        sim.apply(action).ok()?;
        let next: [usize; 4] = std::array::from_fn(|row| sim.gap_prefix(row));
        if next == previous || next.iter().zip(previous).any(|(&n, p)| n < p) {
            return None;
        }
        plan.push(action);
        if sim.is_won() {
            return Some(plan);
        }
        previous = next;
    }
    None
}

/// An automatic action that will expose exactly one card while playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcedReveal {
    Clock(Action),
    Refill(Action),
}

/// Resolve only an involuntary reveal, never choose between legal board moves.
/// Clock never leaves a choice, so Auto may always take its turn. Call this for
/// other games only when the separate reveal preference is on.
pub fn forced_reveal_action(game: &RuleGame) -> Option<ForcedReveal> {
    let spec = game.spec();
    if spec.clock.is_some() {
        return game.clock_turn().map(ForcedReveal::Clock);
    }

    // A one-card tableau source can leave exactly one vacancy, refilled from
    // stock by the existing rule. Do not fetch the identity of that card.
    let refill = spec.refill?;
    if refill.from != ZoneRole::Stock
        || refill.to != ZoneRole::Tableau
        || spec.win != WinRule::ZonesEmpty(ZoneRole::Stock)
        || spec.rules.is_empty()
        || !spec.rules.iter().all(|rule| {
            rule.from == ZoneRole::Tableau
                && rule.to == ZoneRole::Tableau
                && rule.max_run == MaxRun::One
                && rule.empty == EmptyAccepts::None
        })
        || spec.stock.is_some()
        || spec.deal_row.is_some()
        || spec.collect.is_some()
        || spec.pair.is_some()
        || spec.compaction.is_some()
        || spec.flip_exposed
    {
        return None;
    }
    let [stock] = spec.zones_of(ZoneRole::Stock)[..] else {
        return None;
    };
    if game.zone(stock).is_empty()
        || game.view().zones.iter().any(|zone| match zone.role {
            ZoneRole::Stock => false, // Never inspect the stock cards.
            ZoneRole::Tableau => {
                zone.cards.is_empty() || zone.cards.iter().any(|card| !card.face_up)
            }
            _ => true,
        })
    {
        return None;
    }
    match game.legal_actions().as_slice() {
        [action @ Action::Move { from, count: 1, .. }] if game.zone(*from).len() == 1 => {
            Some(ForcedReveal::Refill(*action))
        }
        _ => None,
    }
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
            Action::CompoundMove { .. } => continue, // Manual shortcut, not a hint.
            Action::ExtractBuried { .. } => 12,
            Action::Pair(..) | Action::RemoveGroup(_) => 95,
            Action::Remove(_) => 90,
            Action::DealRow | Action::Fill | Action::Redeal => 15,
            Action::Draw => 5,
            Action::TurnLastReserve(_) => 20,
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
