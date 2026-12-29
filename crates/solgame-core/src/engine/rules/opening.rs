//! Deterministic shuffle and initial distribution for a game specification.

use std::collections::VecDeque;

use super::super::model::{CardInstanceId, CardState};
use super::super::spec::{
    DealStep, EmptyAccepts, GameSpec, Link, RankStep, SentHome, SpecError, SuitRule, ZoneId,
    ZoneRole,
};
use crate::{Card, DealRng, Rank, Suit};

/// Deal open columns as in Nestor; all repair choices follow zone/card order.
/// The input deck is reversed (its top is at the end).
fn rank_distinct_columns(
    spec: &GameSpec,
    role: ZoneRole,
    height: u8,
    deck: &mut Vec<CardState>,
    zones: &mut [Vec<CardState>],
) -> Result<(), SpecError> {
    let ids = spec.zones_of(role);
    let fail = || SpecError(format!("{}: invalid rank-distinct deal state", spec.id));
    if ids.iter().any(|id| !zones[id.index()].is_empty()) {
        return Err(fail());
    }
    let mut queue: VecDeque<_> = deck.drain(..).rev().collect();
    for (column, &id) in ids.iter().enumerate() {
        let mut ranks = [false; 13];
        for _ in 0..height {
            let present = |card: CardState| ranks[usize::from(card.card.rank.value() - 1)];
            let mut selected = None;
            for _ in 0..queue.len() {
                let card = queue.pop_front().ok_or_else(fail)?;
                if !present(card) {
                    selected = Some(card);
                    break;
                }
                queue.push_back(card);
            }
            let mut card = if let Some(card) = selected {
                card
            } else {
                // Every queued card repeats a rank of this column. There are more full
                // columns than other cards of the front rank, so one of them lacks it.
                // That column has more ranks than this one so far, so at least one of
                // its cards has a rank absent here. Exchange just those two cards.
                let mut front = queue.pop_front().ok_or_else(fail)?;
                let prior = ids[..column]
                    .iter()
                    .find(|id| {
                        zones[id.index()]
                            .iter()
                            .all(|c| c.card.rank != front.card.rank)
                    })
                    .ok_or_else(fail)?;
                let replacement = zones[prior.index()]
                    .iter_mut()
                    .find(|card| !present(**card))
                    .ok_or_else(fail)?;
                front.face_up = true;
                std::mem::replace(replacement, front)
            };
            ranks[usize::from(card.card.rank.value() - 1)] = true;
            card.face_up = true;
            zones[id.index()].push(card);
        }
    }
    deck.extend(queue.into_iter().rev());
    Ok(())
}

/// Shuffle revision 1: suit-major deck(s), Fisher-Yates from the end with SplitMix64.
pub(super) fn shuffle(deck: &mut [CardState], seed: u64) {
    let mut rng = DealRng(seed);
    for i in (1..deck.len()).rev() {
        let j = rng.below((i + 1) as u64);
        deck.swap(i, j);
    }
}

fn extract_opening_card(
    spec: &GameSpec,
    deck: &mut Vec<CardState>,
    card: Card,
    face_up: bool,
) -> Result<CardState, SpecError> {
    let index = deck
        .iter()
        .rposition(|state| state.card == card)
        .ok_or_else(|| {
            SpecError(format!(
                "{}: requested opening card is no longer in the deck",
                spec.id
            ))
        })?;
    let mut state = deck.remove(index);
    state.face_up = face_up;
    Ok(state)
}

pub(super) fn missing(spec: &GameSpec, what: &str) -> SpecError {
    SpecError(format!("{}: the deal needs {what}", spec.id))
}

/// The first pile with this role, which the deal cannot do without.
pub(super) fn needed(spec: &GameSpec, role: ZoneRole) -> Result<ZoneId, SpecError> {
    spec.first_of(role)
        .ok_or_else(|| missing(spec, &format!("a pile of the kind {role:?}")))
}

fn next_card(spec: &GameSpec, deck: &mut Vec<CardState>) -> Result<CardState, SpecError> {
    deck.pop().ok_or_else(|| missing(spec, "more cards"))
}

fn deal_open_tails(
    spec: &GameSpec,
    role: ZoneRole,
    columns: &[(u8, u8)],
    deck: &mut Vec<CardState>,
    zones: &mut [Vec<CardState>],
) -> Result<(), SpecError> {
    let ids = spec.zones_of(role);
    if columns.len() != ids.len()
        || columns.iter().map(|&(h, _)| usize::from(h)).sum::<usize>() > deck.len()
    {
        return Err(SpecError(format!(
            "{}: deal heights do not fit remaining deck or target zones",
            spec.id
        )));
    }
    for row in 0..columns.iter().map(|&(h, _)| h).max().unwrap_or(0) {
        for (id, &(height, open)) in ids.iter().zip(columns) {
            if row < height {
                zones[id.index()].push(CardState {
                    face_up: height - row <= open,
                    ..next_card(spec, deck)?
                });
            }
        }
    }
    Ok(())
}

pub(super) fn deal(spec: &GameSpec, seed: u64) -> Result<Vec<Vec<CardState>>, SpecError> {
    let run_suits: Vec<Suit> = spec
        .run_suits
        .clone()
        .unwrap_or_else(|| (0..spec.decks).flat_map(|_| Suit::ALL).collect());
    let mut deck: Vec<_> = run_suits
        .into_iter()
        .flat_map(|suit| spec.ranks().map(move |rank| Card { suit, rank }))
        .chain((0..spec.jokers).map(|n| Card {
            suit: [Suit::Hearts, Suit::Spades][usize::from(n % 2)],
            rank: Rank::Joker,
        }))
        .enumerate()
        .map(|(index, card)| CardState {
            instance: CardInstanceId(index),
            card,
            face_up: false,
        })
        .collect();
    shuffle(&mut deck, seed);
    let mut zones: Vec<Vec<CardState>> = vec![Vec::new(); spec.zones.len()];
    for step in &spec.deal {
        match step {
            DealStep::Staircase(role) | DealStep::OpenStaircase(role) => {
                let open = matches!(step, DealStep::OpenStaircase(_));
                let ids = spec.zones_of(*role);
                let n = ids.len();
                if n.checked_mul(n + 1)
                    .is_none_or(|twice| twice / 2 > deck.len())
                {
                    return Err(SpecError(format!(
                        "{}: not enough cards for staircase deal",
                        spec.id
                    )));
                }
                for row in 0..ids.len() {
                    for (col, id) in ids.iter().enumerate().skip(row) {
                        zones[id.index()].push(CardState {
                            face_up: open || row == col,
                            ..next_card(spec, &mut deck)?
                        });
                    }
                }
            }
            DealStep::OneEach { role, face_up } => {
                for id in spec.zones_of(*role) {
                    zones[id.index()].push(CardState {
                        face_up: *face_up,
                        ..next_card(spec, &mut deck)?
                    });
                }
            }
            DealStep::Slots { role, vacant } => {
                for id in spec.zones_of(*role) {
                    if Some(spec.zones[id.index()].grid.0) != *vacant {
                        let card = deck.pop();
                        zones[id.index()].extend(card.map(|card| CardState {
                            face_up: true,
                            ..card
                        }));
                    }
                }
            }
            DealStep::BatchEach {
                role,
                count,
                face_up,
            } => {
                let ids = spec.zones_of(*role);
                if ids.len() * usize::from(*count) > deck.len() {
                    return Err(SpecError(format!(
                        "{}: not enough cards for deal batch",
                        spec.id
                    )));
                }
                for id in ids {
                    for _ in 0..*count {
                        zones[id.index()].push(CardState {
                            face_up: *face_up,
                            ..next_card(spec, &mut deck)?
                        });
                    }
                }
            }
            DealStep::OneEachWithRank { role, ranks } => {
                let ids = spec.zones_of(*role);
                let wanted = |state: &CardState| ranks.contains(&state.card.rank);
                let Some(first) = deck.len().checked_sub(ids.len()) else {
                    return Err(SpecError(format!("{}: too few cards", spec.id)));
                };
                if !deck[first..].iter().any(wanted) {
                    let Some(next) = deck[..first].iter().rposition(wanted) else {
                        return Err(SpecError(format!("{}: no card of these ranks", spec.id)));
                    };
                    let top = deck.len() - 1;
                    deck.swap(next, top);
                }
                for id in ids {
                    let card = next_card(spec, &mut deck)?;
                    zones[id.index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
            }
            DealStep::PileWithRankHome {
                role,
                count,
                rank,
                home,
            } => {
                let pile = needed(spec, *role)?.index();
                let mut homes = spec
                    .zones_of(*home)
                    .into_iter()
                    .filter(|zone| zones[zone.index()].is_empty())
                    .collect::<Vec<_>>()
                    .into_iter();
                let mut left = *count;
                let mut sent = false;
                while left > 0 {
                    let Some(card) = deck.pop() else {
                        return Err(SpecError(format!("{}: too few cards", spec.id)));
                    };
                    let to = if card.card.rank == *rank {
                        homes.next().map(|zone| zone.index())
                    } else {
                        None
                    };
                    sent |= to.is_some();
                    left -= u8::from(to.is_none());
                    zones[to.unwrap_or(pile)].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
                let next = deck.iter().rposition(|card| card.card.rank == *rank);
                if let (false, Some(home), Some(next)) = (sent, homes.next(), next) {
                    let card = deck.remove(next);
                    zones[home.index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
            }
            DealStep::RowsSendingHome { role, rows, sent } => {
                let columns = spec.zones_of(*role);
                let homes = spec.zones_of(ZoneRole::Foundation);
                let up = Link {
                    rank: RankStep::Ascending,
                    suit: SuitRule::Same,
                    ..Link::ANY
                };
                let home_for = |zones: &[Vec<CardState>], card: Card, from: ZoneId| {
                    homes.iter().copied().find(|&home| {
                        let place = &spec.zones[home.index()];
                        let suit = place.fixed_suit;
                        let closed = place.closed_to.as_ref();
                        let first = match place.empty_override {
                            Some(EmptyAccepts::Rank(rank)) => rank,
                            _ => Rank::Ace,
                        };
                        !closed.is_some_and(|closed| closed.piles.contains(&from))
                            && match zones[home.index()].last() {
                                Some(top) => {
                                    place.onto_override.unwrap_or(up).holds(card, top.card)
                                }
                                None => {
                                    card.rank == first && suit.is_none_or(|suit| suit == card.suit)
                                }
                            }
                    })
                };
                for _ in 0..*rows {
                    if deck.is_empty() {
                        return Err(SpecError(format!("{}: too few cards", spec.id)));
                    }
                    for &column in &columns {
                        // The last row may be short.
                        let Some(mut card) = deck.pop() else { break };
                        card.face_up = true;
                        let home = home_for(&zones, card.card, column)
                            .filter(|_| *sent == SentHome::WhileDealt);
                        zones[home.unwrap_or(column).index()].push(card);
                    }
                    // A card that goes home can let one further back follow it.
                    while let Some((column, home)) = columns.iter().find_map(|&column| {
                        let card = zones[column.index()].last()?.card;
                        Some((column, home_for(&zones, card, column)?))
                    }) {
                        if *sent == SentHome::WhileDealt {
                            break;
                        }
                        let card = zones[column.index()].pop();
                        zones[home.index()].extend(card);
                        if *sent == SentHome::AfterRow {
                            continue;
                        }
                        if let Some(mut card) = deck.pop() {
                            card.face_up = true;
                            zones[column.index()].push(card);
                        }
                    }
                }
            }
            DealStep::RestByRank { role, first } => {
                let piles = spec.zones_of(*role);
                while let Some(card) = deck.pop() {
                    let at = card.card.rank.value() - first.value();
                    zones[piles[usize::from(at)].index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
            }
            DealStep::RankOverOthers { role, rank, others } => {
                let mut pile = Vec::new();
                for of_rank in [false, true] {
                    let most = if of_rank {
                        deck.len()
                    } else {
                        usize::from(*others)
                    };
                    for _ in 0..most {
                        let wanted = |state: &CardState| (state.card.rank == *rank) == of_rank;
                        let Some(index) = deck.iter().rposition(wanted) else {
                            break;
                        };
                        pile.push(deck.remove(index));
                    }
                }
                let zone = spec.zones_of(*role).pop();
                let zone = zone.ok_or_else(|| missing(spec, "a pile"))?;
                zones[zone.index()] = pile;
            }
            DealStep::RowsWithoutRank { role, rows, rank } => {
                let homes = spec.zones_of(ZoneRole::Foundation);
                for _ in 0..*rows {
                    for column in spec.zones_of(*role) {
                        while let Some(mut card) = deck.pop() {
                            card.face_up = true;
                            let starts = card.card.rank == *rank;
                            let home = homes.iter().find(|home| zones[home.index()].is_empty());
                            let home = home.filter(|_| starts);
                            zones[home.unwrap_or(&column).index()].push(card);
                            if home.is_none() {
                                break;
                            }
                        }
                    }
                }
            }
            DealStep::PackByPack => {
                let pack = 4 * spec.ranks().count();
                deck.sort_by_key(|card| std::cmp::Reverse(card.instance.0 / pack));
            }
            DealStep::PilesWithoutRank { role, size, rank } => {
                let homes = spec.zones_of(ZoneRole::Foundation);
                for column in spec.zones_of(*role) {
                    for _ in 0..*size {
                        let Some(mut card) = deck.pop() else { break };
                        card.face_up = true;
                        let own_home = homes.iter().find(|home| {
                            card.card.rank == *rank
                                && spec.zones[home.index()].fixed_suit == Some(card.card.suit)
                        });
                        zones[own_home.unwrap_or(&column).index()].push(card);
                    }
                }
            }
            DealStep::ShuffledFans { batch, .. } | DealStep::OrderedFans { batch, .. } => {
                let fans = spec.zones_of(ZoneRole::Tableau);
                if deck.len() > fans.len() * usize::from(*batch)
                    || fans.iter().any(|fan| !zones[fan.index()].is_empty())
                {
                    return Err(SpecError(format!("{}: fans cannot fit the deal", spec.id)));
                }
                for id in fans {
                    for _ in 0..*batch {
                        let Some(mut card) = deck.pop() else {
                            break;
                        };
                        card.face_up = true;
                        zones[id.index()].push(card);
                    }
                }
            }
            DealStep::RankDistinctColumns { role, height } => {
                rank_distinct_columns(spec, *role, *height, &mut deck, &mut zones)?;
            }
            DealStep::Heights {
                role,
                heights,
                face_up_tail,
            } => {
                let columns: Vec<_> = heights.iter().map(|&h| (h, *face_up_tail)).collect();
                deal_open_tails(spec, *role, &columns, &mut deck, &mut zones)?;
            }
            DealStep::OpenTails { role, columns } => {
                deal_open_tails(spec, *role, columns, &mut deck, &mut zones)?;
            }
            DealStep::RoundRobin { role, face_up } => {
                let ids = spec.zones_of(*role);
                for (i, card) in deck.drain(..).rev().enumerate() {
                    zones[ids[i % ids.len()].index()].push(CardState {
                        face_up: *face_up,
                        ..card
                    });
                }
            }
            DealStep::RoundRobinWithFoundationPromotions { role } => {
                let ids = spec.zones_of(*role);
                let homes = spec.zones_of(ZoneRole::Foundation);
                for (i, card) in deck.drain(..).rev().enumerate() {
                    let home = homes.iter().copied().find(|&id| {
                        spec.zones[id.index()].fixed_suit == Some(card.card.suit)
                            && zones[id.index()].last().is_some_and(|top| {
                                top.card.rank.value() + 1 == card.card.rank.value()
                            })
                    });
                    // Every card uses its scheduled column seat, even when it goes home instead.
                    let to = home.unwrap_or(ids[i % ids.len()]);
                    zones[to.index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
            }
            DealStep::SpecificCard {
                role,
                card,
                face_up,
            } => {
                let id = spec
                    .zones_of(*role)
                    .into_iter()
                    .find(|id| zones[id.index()].is_empty())
                    .map_or_else(|| needed(spec, *role), Ok)?;
                let state = extract_opening_card(spec, &mut deck, *card, *face_up)?;
                zones[id.index()].push(state);
            }
            DealStep::CardToDeckEnd { card, first } => {
                let state = extract_opening_card(spec, &mut deck, *card, false)?;
                let at = if *first { deck.len() } else { 0 };
                deck.insert(at, state);
            }
            DealStep::FirstOfEachSuit { role } => {
                for (id, suit) in spec
                    .zones_of(*role)
                    .into_iter()
                    .zip(Suit::ALL.into_iter().cycle())
                {
                    let index = deck
                        .iter()
                        .rposition(|state| state.card.suit == suit)
                        .ok_or_else(|| {
                            SpecError(format!("{}: a suit is no longer in the deck", spec.id))
                        })?;
                    let mut state = deck.remove(index);
                    state.face_up = true;
                    zones[id.index()].push(state);
                }
            }
            DealStep::RanksToPiles { role, ranks } => {
                for (id, rank) in spec.zones_of(*role).into_iter().zip(ranks) {
                    let index = deck
                        .iter()
                        .rposition(|state| state.card.rank == *rank)
                        .ok_or_else(|| {
                            SpecError(format!(
                                "{}: requested opening rank is no longer in the deck",
                                spec.id
                            ))
                        })?;
                    let mut state = deck.remove(index);
                    state.face_up = true;
                    zones[id.index()].push(state);
                }
            }
            DealStep::RankToSuitPiles { role, rank } => {
                for zone in spec.zones_of(*role) {
                    let suit = spec.zones[zone.index()]
                        .fixed_suit
                        .ok_or_else(|| missing(spec, "a suit for every pile"))?;
                    let state =
                        extract_opening_card(spec, &mut deck, Card { suit, rank: *rank }, true)?;
                    zones[zone.index()].push(state);
                }
            }
            DealStep::LastCardToSuitPile { role } | DealStep::FirstCardToSuitPile { role } => {
                if matches!(step, DealStep::LastCardToSuitPile { .. }) && deck.len() != 1 {
                    return Err(SpecError(format!(
                        "{}: last-card opening needs exactly one undealt card",
                        spec.id
                    )));
                }
                let mut card = deck.pop().ok_or_else(|| {
                    SpecError(format!(
                        "{}: single-card opening needs an undealt card",
                        spec.id
                    ))
                })?;
                let target = spec
                    .zones_of(*role)
                    .into_iter()
                    .find(|id| spec.zones[id.index()].fixed_suit == Some(card.card.suit))
                    .ok_or_else(|| missing(spec, "a pile for the suit"))?;
                card.face_up = true;
                zones[target.index()].push(card);
            }
            DealStep::MatesOfNextCardToSuitPiles { role } => {
                let next = deck.last().map(|state| state.card).ok_or_else(|| {
                    SpecError(format!("{}: no next card to match in rank", spec.id))
                })?;
                for zone in spec.zones_of(*role) {
                    let suit = spec.zones[zone.index()]
                        .fixed_suit
                        .ok_or_else(|| missing(spec, "a suit for every pile"))?;
                    if suit != next.suit {
                        let state =
                            extract_opening_card(spec, &mut deck, Card { suit, ..next }, true)?;
                        zones[zone.index()].push(state);
                    }
                }
            }
            DealStep::RankToUnsuitedPiles { role, rank } => {
                for (zone, suit) in spec
                    .zones_of(*role)
                    .into_iter()
                    .zip(Suit::ALL.into_iter().cycle())
                {
                    let state =
                        extract_opening_card(spec, &mut deck, Card { suit, rank: *rank }, true)?;
                    zones[zone.index()].push(state);
                }
            }
            DealStep::OpenBySuit { role } => {
                let targets = spec.zones_of(*role);
                if deck.len() != 52 || targets.iter().any(|id| !zones[id.index()].is_empty()) {
                    return Err(SpecError(format!(
                        "{}: open suit partition needs a full undealt deck and empty zones",
                        spec.id
                    )));
                }
                while let Some(mut card) = deck.pop() {
                    let mut suits = Suit::ALL.iter().zip(&targets);
                    let (_, target) = suits
                        .find(|(&suit, _)| suit == card.card.suit)
                        .ok_or_else(|| missing(spec, "a pile for every suit"))?;
                    card.face_up = true;
                    zones[target.index()].push(card);
                }
            }
            DealStep::RankToColourPiles { role, rank } => {
                for (id, red) in spec.zones_of(*role).into_iter().zip([true, false]) {
                    let at = deck
                        .iter()
                        .rposition(|c| c.card.rank == *rank && c.card.suit.is_red() == red)
                        .ok_or_else(|| {
                            SpecError(format!(
                                "{}: missing opening card of required colour",
                                spec.id
                            ))
                        })?;
                    let mut card = deck.remove(at);
                    card.face_up = true;
                    zones[id.index()].push(card);
                }
            }
            DealStep::SwapMiddleOfRank { role, rank, with } => {
                let supply = needed(spec, *with)?.index();
                for id in spec.zones_of(*role) {
                    let at: Vec<_> = (0..zones[id.index()].len())
                        .filter(|&at| zones[id.index()][at].card.rank == *rank)
                        .collect();
                    for &middle in at.iter().skip(1).rev().skip(1).rev() {
                        let Some(other) = zones[supply].iter().rposition(|c| c.card.rank != *rank)
                        else {
                            break;
                        };
                        let spare = zones[supply][other].card;
                        zones[supply][other].card = zones[id.index()][middle].card;
                        zones[id.index()][middle].card = spare;
                    }
                }
            }
            DealStep::StableRankFirst { role, rank } => {
                for id in spec.zones_of(*role) {
                    zones[id.index()].sort_by_key(|card| card.card.rank != *rank);
                }
            }
            DealStep::PilesByRank { role, rank, homes } => {
                let piles = spec.zones_of(*role);
                let to_homes = spec.zones_of(ZoneRole::Foundation);
                let of_rank = |state: &CardState| state.card.rank == *rank;
                if let Some(index) = deck.iter().position(of_rank) {
                    let card = deck.remove(index);
                    deck.insert(if homes.is_some() { deck.len() } else { 0 }, card);
                }
                let mut begun = 0;
                while let Some(card) = deck.pop() {
                    let open = CardState {
                        face_up: true,
                        ..card
                    };
                    let (to, ends) = match homes {
                        None => (piles[begun], of_rank(&card)),
                        Some(_) if of_rank(&card) => {
                            begun += 1;
                            (to_homes[begun - 1], false)
                        }
                        Some(most) => {
                            let fits = |home: &&ZoneId| {
                                let top = zones[home.index()].last();
                                card.card.rank <= *most
                                    && top.is_some_and(|top| {
                                        top.card.rank.value() + 1 == card.card.rank.value()
                                    })
                            };
                            let home = to_homes.iter().find(fits);
                            (home.copied().unwrap_or(piles[begun - 1]), false)
                        }
                    };
                    zones[to.index()].push(open);
                    begun += usize::from(ends);
                }
            }
            DealStep::PilesFromRank {
                role,
                rank,
                home,
                first,
            } => {
                if let Some(index) = deck.iter().rposition(|c| *first && c.card.rank == *rank) {
                    let card = deck.remove(index);
                    deck.push(card);
                }
                let no_pile = || missing(spec, "a pile for every card of the rank");
                let mut piles = spec.zones_of(*role).into_iter().peekable();
                let to_homes = spec.zones_of(ZoneRole::Foundation);
                while let Some(card) = deck.pop() {
                    let pile = *piles.peek().ok_or_else(no_pile)?;
                    let to = if *home == Some(card.card.rank) {
                        let suit = card.card.suit;
                        let takes = |&&home: &&ZoneId| {
                            let fixed = spec.zones[home.index()].fixed_suit;
                            zones[home.index()].is_empty() && fixed.is_none_or(|own| own == suit)
                        };
                        let free = to_homes.iter().find(takes);
                        *free.ok_or_else(|| missing(spec, "a foundation for every such card"))?
                    } else if card.card.rank == *rank && !zones[pile.index()].is_empty() {
                        piles.next();
                        *piles.peek().ok_or_else(no_pile)?
                    } else {
                        pile
                    };
                    zones[to.index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                }
            }
            DealStep::PacksByRank { role } => {
                let packs = spec.zones_of(*role);
                let stock = needed(spec, ZoneRole::Stock)?.index();
                for at in (0..packs.len()).cycle() {
                    let Some(card) = deck.pop() else { break };
                    zones[packs[at].index()].push(CardState {
                        face_up: true,
                        ..card
                    });
                    let rank = usize::from(card.card.rank.value());
                    let more = usize::from(rank == at + 1)
                        + 2 * usize::from(rank == 1)
                        + usize::from(rank > 10)
                        + 2 * usize::from(at + 1 == packs.len());
                    let kept = deck.len() - more.min(deck.len());
                    zones[stock].extend(deck.drain(kept..).rev());
                }
            }
            DealStep::Rest { role, face_up } => {
                let id = needed(spec, *role)?;
                zones[id.index()].extend(deck.drain(..).map(|card| CardState {
                    face_up: *face_up,
                    ..card
                }));
            }
        }
    }
    Ok(zones)
}
