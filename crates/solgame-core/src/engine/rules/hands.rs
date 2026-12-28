//! Games in which rows of cards earn points as hands.

use super::super::hands::{cribbage_points, HandPoints, PokerHand};
use super::super::spec::Course;
use super::super::spec::HandRule;
use super::{Action, CardState, Event, Events, Game as _, IllegalMove, RuleGame, ZoneId, ZoneRole};
use crate::{Card, Rank};

/// Cards of a finished round: the crib, the hand and the starter.
const ROUND: usize = 9;

/// One row or column of the table that earns points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hand {
    pub zones: Vec<ZoneId>,
    /// Whether the cards lie below each other.
    pub upright: bool,
    pub points: u32,
    /// What the hand is called where that says more than its points.
    pub name: Option<&'static str>,
}

fn heels(starter: Option<Card>) -> u32 {
    2 * u32::from(starter.is_some_and(|card| card.rank == Rank::Jack))
}

impl RuleGame {
    fn open_cards(&self, zones: &[ZoneId]) -> Vec<Card> {
        let cards = zones.iter().filter_map(|&zone| self.zone(zone).last());
        cards.filter(|card| card.face_up).map(|c| c.card).collect()
    }

    /// The card that belongs to every cribbage hand, once all the others have a place.
    pub fn starter(&self) -> Option<Card> {
        let rule = self.spec.hands?;
        let full = rule.rounds.is_some()
            || self
                .piles_of(ZoneRole::Tableau)
                .all(|pile| !pile.is_empty());
        let waste = self.spec.first_of(ZoneRole::Waste)?;
        let counts = rule.points == HandPoints::Cribbage && full;
        let card = self.zone(waste).last().filter(|_| counts)?;
        Some(card.card)
    }

    /// Every row and column that earns points, with what it is worth now.
    pub fn hands(&self) -> Vec<Hand> {
        let Some(rule) = self.spec.hands else {
            return Vec::new();
        };
        let table = self.spec.zones_of(ZoneRole::Tableau);
        let starter = self.starter();
        let mut lines = Vec::new();
        if rule.rounds.is_some() {
            if starter.is_none() {
                return Vec::new();
            }
            lines.push((self.spec.zones_of(ZoneRole::Cell), false));
            lines.push((table, false));
        } else {
            let size = usize::from(rule.size);
            lines.extend(table.chunks(size).map(|row| (row.to_vec(), false)));
            if rule.columns {
                lines.extend((0..size).map(|column| {
                    let cards = table.iter().skip(column).step_by(size);
                    (cards.copied().collect(), true)
                }));
            }
        }
        lines
            .into_iter()
            .map(|(zones, upright)| {
                let cards = self.open_cards(&zones);
                let poker = PokerHand::of(&cards);
                let points = match rule.points {
                    HandPoints::Poker => poker.points(),
                    HandPoints::PatHands => poker.is_pat().into(),
                    HandPoints::Cribbage => cribbage_points(&cards, starter),
                };
                Hand {
                    zones,
                    upright,
                    points,
                    name: (rule.points == HandPoints::PatHands).then(|| poker.name()),
                }
            })
            .collect()
    }

    /// The points of all hands, also those of earlier rounds.
    pub fn hand_points(&self) -> u32 {
        let done = self.piles_of(ZoneRole::Discard).flatten();
        let done: Vec<_> = done.map(|state| state.card).collect();
        let (rounds, _) = done.as_chunks::<ROUND>();
        let earlier = rounds.iter().map(|round| {
            let starter = Some(round[8]);
            cribbage_points(&round[..4], starter)
                + cribbage_points(&round[4..8], starter)
                + heels(starter)
        });
        let now = self.hands().into_iter().map(|hand| hand.points);
        earlier.chain(now).sum::<u32>() + heels(self.starter())
    }

    /// Whether every card that can be placed has its place.
    pub(super) fn hands_are_full(&self) -> bool {
        match self.spec.hands.and_then(|rule| rule.rounds) {
            Some(rounds) => self.rounds_played() == rounds.into(),
            None => self
                .piles_of(ZoneRole::Tableau)
                .all(|pile| !pile.is_empty()),
        }
    }

    fn rounds_played(&self) -> usize {
        self.cards_in(ZoneRole::Discard) / ROUND + usize::from(self.starter().is_some())
    }

    /// The number of rounds that can still be dealt, in games played in rounds.
    pub fn rounds_left(&self) -> Option<usize> {
        let rounds = usize::from(self.spec.hands?.rounds?);
        let dealt = self.cards_in(ZoneRole::Discard) / ROUND + 1;
        Some(rounds.saturating_sub(dealt))
    }

    /// Whether a card put on this place changes places with the one that lies there.
    pub(super) fn swaps(&self, from: ZoneId, to: ZoneId) -> bool {
        let place = |zone| self.role(zone) == Some(ZoneRole::Tableau);
        (self.spec.hands.is_some_and(|rule| rule.swaps) || self.follows_course(Course::Exchanges))
            && place(from)
            && place(to)
            && !self.zone(to).is_empty()
    }

    /// Send the `lower` cards of `to` back to where the upper ones came from.
    pub(super) fn finish_swap(
        &mut self,
        from: ZoneId,
        to: ZoneId,
        lower: usize,
        events: &mut Events,
    ) {
        let cards: Vec<_> = self.state.zones[to.index()].drain(..lower).collect();
        self.state.zones[from.index()].extend(cards);
        events.push(Event::CardsMoved {
            from: to,
            to: from,
            count: lower as u8,
        });
    }

    pub(super) fn deal_open(&mut self, to: ZoneId, face_up: bool, events: &mut Events) {
        let stock = self.spec.first_of(ZoneRole::Stock).expect("validated");
        let card = self.state.zones[stock.index()].pop().expect("enough cards");
        self.state.zones[to.index()].push(CardState { face_up, ..card });
        events.push(Event::CardsMoved {
            from: stock,
            to,
            count: 1,
        });
    }

    /// Once the crib is full it is turned up and the starter is dealt.
    pub(super) fn turn_crib(&mut self, events: &mut Events) {
        let crib = self.spec.zones_of(ZoneRole::Cell);
        let ready = self.spec.hands.is_some_and(|rule| rule.rounds.is_some())
            && self.starter().is_none()
            && crib.iter().all(|&zone| !self.zone(zone).is_empty());
        if !ready {
            return;
        }
        for zone in crib {
            let card = &mut self.state.zones[zone.index()][0];
            if !card.face_up {
                card.face_up = true;
                events.push(Event::CardFlipped {
                    zone,
                    index: 0,
                    face_up: true,
                });
            }
        }
        let starter = self.spec.first_of(ZoneRole::Waste).expect("validated");
        self.deal_open(starter, true, events);
    }

    pub(super) fn check_round(&self) -> Result<(), IllegalMove> {
        match self.rounds_left() {
            _ if self.starter().is_none() => Err(IllegalMove::NotPlayable),
            Some(1..) => Ok(()),
            _ => Err(IllegalMove::Empty),
        }
    }

    /// Put the finished round away and deal the next one: two hidden cards to the
    /// crib and an open hand.
    pub(super) fn deal_round(&mut self, events: &mut Events) {
        let zones_of = |role| self.spec.zones_of(role);
        let (crib, hand) = (zones_of(ZoneRole::Cell), zones_of(ZoneRole::Tableau));
        let to = zones_of(ZoneRole::Discard)[0];
        for from in [&crib, &hand, &zones_of(ZoneRole::Waste)]
            .into_iter()
            .flatten()
        {
            if let Some(card) = self.state.zones[from.index()].pop() {
                self.state.zones[to.index()].push(card);
                let from = *from;
                events.push(Event::CardsMoved { from, to, count: 1 });
            }
        }
        for &zone in crib.iter().take(2) {
            self.deal_open(zone, false, events);
        }
        for zone in hand {
            self.deal_open(zone, true, events);
        }
    }

    /// How good the table is for the player, from what lies open.
    fn prospect(&self, rule: HandRule) -> i64 {
        let hands = self.hands().into_iter().map(|hand| {
            let cards = self.open_cards(&hand.zones);
            let poker = i64::from(PokerHand::of(&cards).points());
            let whole = cards.len() == hand.zones.len();
            match rule.points {
                HandPoints::Cribbage => 4 * i64::from(hand.points),
                HandPoints::PatHands => 4 * poker.min(15),
                HandPoints::Poker if whole => 4 * poker,
                HandPoints::Poker => {
                    let suited = cards.iter().all(|card| card.suit == cards[0].suit);
                    4 * poker
                        + if suited {
                            (cards.len() * cards.len()) as i64
                        } else {
                            0
                        }
                }
            }
        });
        hands.sum()
    }

    /// What the hand and the crib are worth without the starter if `gone` go to
    /// the crib.
    fn split(&self, gone: &[Card]) -> u32 {
        let mut kept = self.open_cards(&self.spec.zones_of(ZoneRole::Tableau));
        kept.retain(|card| !gone.contains(card));
        cribbage_points(&kept, None) + cribbage_points(gone, None)
    }

    /// Good moves in a game of hands, the best one first.
    pub(in crate::engine) fn hand_hints(&self) -> Vec<Action> {
        const SHOWN: usize = 8;
        let Some(rule) = self.spec.hands else {
            return Vec::new();
        };
        let in_crib = self.open_cards(&self.spec.zones_of(ZoneRole::Cell));
        let hand = self.open_cards(&self.spec.zones_of(ZoneRole::Tableau));
        let mut scored: Vec<_> = self
            .legal_actions()
            .into_iter()
            .filter(|action| match action {
                Action::Move { from, to, .. } => !self.swaps(*from, *to) || from.0 < to.0,
                _ => true,
            })
            .map(|action| {
                let worth = match action {
                    Action::Move { from, .. } if rule.rounds.is_some() => {
                        let card = self.zone(from)[0].card;
                        let gone = [in_crib.as_slice(), &[card]].concat();
                        let others = hand.iter().filter(|&&other| other != card);
                        let best = if in_crib.is_empty() {
                            others.map(|&other| self.split(&[card, other])).max()
                        } else {
                            Some(self.split(&gone))
                        };
                        best.unwrap_or(0).into()
                    }
                    Action::Move { .. } => {
                        let mut next = self.clone();
                        next.apply(action).expect("a legal move");
                        next.prospect(rule)
                    }
                    _ => 0,
                };
                (worth, action)
            })
            .collect();
        scored.sort_by_key(|&(worth, _)| std::cmp::Reverse(worth));
        scored.truncate(SHOWN);
        scored.into_iter().map(|(_, action)| action).collect()
    }
}
