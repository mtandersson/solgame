//! Which cards can be removed together or alone: pairs, singles and groups.

use super::super::model::GroupSlots;
use super::super::spec::{GroupRule, PairMatch, PairReach, SingleRemoval, StretchRule};
use super::{Action, IllegalMove, RuleGame, ZoneId, ZoneRole};
use crate::{Card, Rank};

mod memory;

impl PairMatch {
    /// Whether these two cards go together, wherever they lie.
    pub(in crate::engine) fn holds(self, a: Card, b: Card) -> bool {
        match self {
            Self::Never | Self::Group(_) | Self::Stretch(_) => false,
            Self::Sum(sum) => a.rank.value() + b.rank.value() == sum,
            Self::EitherSum(one, other) => {
                [one, other].contains(&(a.rank.value() + b.rank.value()))
            }
            Self::SumOrHighPair { sum, from } => {
                a.rank.value() + b.rank.value() == sum
                    || a.rank == b.rank && a.rank.value() >= from.value()
            }
            Self::ElevenOrCourt => match (a.rank, b.rank) {
                (Rank::Jack, Rank::Jack)
                | (Rank::Queen, Rank::King)
                | (Rank::King, Rank::Queen) => true,
                (a, b) => a.value() + b.value() == 11,
            },
            Self::EqualRank => a.rank == b.rank,
            Self::EqualUpTo(most) => a.rank == b.rank && a.rank.value() <= most.value(),
            Self::RankAndColour => a.rank == b.rank && a.suit.is_red() == b.suit.is_red(),
            Self::RankOtherColour => a.rank == b.rank && a.suit.is_red() != b.suit.is_red(),
            Self::SameCard => a == b,
            Self::Near => a.rank.value().abs_diff(b.rank.value()) <= 1,
            Self::Next { round } => {
                let apart = a.rank.value().abs_diff(b.rank.value());
                apart == 1 || round && apart == 12
            }
            Self::RankOrSuit => a.rank == b.rank || a.suit == b.suit,
            Self::SameSuit => a.suit == b.suit,
            Self::CourtInSuit => {
                let ranks = (a.rank.max(b.rank), a.rank.min(b.rank));
                a.suit == b.suit
                    && matches!(ranks, (Rank::King, Rank::Queen) | (Rank::Jack, Rank::Ace))
            }
            Self::SameSuitNonAce => a.suit == b.suit && a.rank != Rank::Ace && b.rank != Rank::Ace,
        }
    }
}

impl RuleGame {
    pub(super) fn check_remove(&self, zones: &[ZoneId]) -> Result<(), IllegalMove> {
        let rule = self.spec.pair.as_ref().ok_or(IllegalMove::NoRule)?;
        if self.spec.removes_when_full && !self.state.clearing {
            return Err(IllegalMove::NotPlayable);
        }
        let mut cards = Vec::new();
        for &z in zones {
            let role = self.role(z).ok_or(IllegalMove::UnknownZone)?;
            if !rule.from.contains(&role) {
                return Err(IllegalMove::NoRule);
            }
            if !self.zone(z).last().is_some_and(|card| card.face_up) {
                return Err(IllegalMove::NotPlayable);
            }
            cards.push(self.playable_top(z).ok_or(IllegalMove::NotPlayable)?);
        }
        let ok = match cards[..] {
            [a] => match rule.single {
                SingleRemoval::Never => false,
                SingleRemoval::Rank(rank) => a.rank == rank,
                SingleRemoval::From(rank) => a.rank.value() >= rank.value(),
                SingleRemoval::Enclosed => self.is_enclosed(zones[0], zones[0]),
                SingleRemoval::Dominated { ace_high } => {
                    let source = zones[0];
                    let rank = |card: Card| {
                        if ace_high && card.rank == Rank::Ace {
                            14
                        } else {
                            card.rank.value()
                        }
                    };
                    self.zone(source).last().is_some_and(|card| card.face_up)
                        && self.spec.zones.iter().enumerate().any(|(i, zone)| {
                            let other = ZoneId(i as u16);
                            other != source
                                && rule.from.contains(&zone.role)
                                && self.zone(other).last().is_some_and(|card| card.face_up)
                                && self
                                    .playable_top(other)
                                    .is_some_and(|b| a.suit == b.suit && rank(a) < rank(b))
                        })
                }
            },
            [a, b] => {
                if zones[0] == zones[1] {
                    return Err(IllegalMove::SameZone);
                }
                let matches = match rule.matching {
                    PairMatch::Stretch(stretch) => self.may_leave(stretch, zones[0], zones[1]),
                    matching => matching.holds(a, b),
                };
                let reaches = match rule.reach {
                    PairReach::Any => true,
                    // Turning the second card already removes the pair.
                    PairReach::FromMemory => return Err(IllegalMove::NoRule),
                    PairReach::InRow => true,
                    PairReach::Apart(places) => {
                        let apart = zones[0].index().abs_diff(zones[1].index());
                        places.iter().any(|&place| usize::from(place) == apart)
                    }
                    PairReach::RowOrColumn => {
                        let (ax, ay) = self.spec.zones[zones[0].index()].grid;
                        let (bx, by) = self.spec.zones[zones[1].index()].grid;
                        ax == bx || ay == by
                    }
                    PairReach::Neighbors { diagonal } => {
                        let (ax, ay) = self.spec.zones[zones[0].index()].grid;
                        let (bx, by) = self.spec.zones[zones[1].index()].grid;
                        let (dx, dy) = (ax.abs_diff(bx), ay.abs_diff(by));
                        if diagonal {
                            dx <= 1 && dy <= 1 && (dx != 0 || dy != 0)
                        } else {
                            (dx == 1 && dy == 0) || (dx == 0 && dy == 1)
                        }
                    }
                };
                matches && reaches
            }
            _ => false,
        };
        if ok {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    /// The open card at this place of a row that closes up.
    fn card_in_row(&self, place: usize) -> Option<Card> {
        let zone = ZoneId(u16::try_from(place).ok()?);
        (self.role(zone) == Some(ZoneRole::Tableau))
            .then(|| self.playable_top(zone))
            .flatten()
    }

    /// Whether the cards beside this stretch have the same rank or suit.
    fn is_enclosed(&self, a: ZoneId, b: ZoneId) -> bool {
        let (first, last) = (a.index().min(b.index()), a.index().max(b.index()));
        let before = first.checked_sub(1).and_then(|at| self.card_in_row(at));
        before
            .zip(self.card_in_row(last + 1))
            .is_some_and(|(one, other)| PairMatch::RankOrSuit.holds(one, other))
    }

    fn may_leave(&self, rule: StretchRule, a: ZoneId, b: ZoneId) -> bool {
        let len = usize::from(a.0.abs_diff(b.0)) + 1;
        match rule {
            StretchRule::Enclosed => len == 2 && self.is_enclosed(a, b),
            StretchRule::Total {
                unit,
                times,
                most,
                court_as_ten,
            } => {
                let worth = |zone: ZoneId| {
                    let value = self.card_in_row(zone.index())?.rank.value();
                    Some(u32::from(if court_as_ten { value.min(10) } else { value }))
                };
                let unit = u32::from(unit);
                len <= usize::from(most)
                    && self
                        .stretch(a, b)
                        .into_iter()
                        .map(worth)
                        .sum::<Option<u32>>()
                        .is_some_and(|sum| sum % unit == 0 && sum / unit <= times.into())
            }
        }
    }

    /// Every place of the row from the one to the other.
    fn stretch(&self, a: ZoneId, b: ZoneId) -> Vec<ZoneId> {
        (a.0.min(b.0)..=a.0.max(b.0)).map(ZoneId).collect()
    }

    /// The piles from which this removal takes a card.
    pub fn removed_by(&self, action: Action) -> Vec<ZoneId> {
        let stretches = self
            .spec
            .pair
            .as_ref()
            .is_some_and(|rule| matches!(rule.matching, PairMatch::Stretch(_)));
        match action {
            Action::Remove(zone) => vec![zone],
            Action::Pair(a, b) if stretches => self.stretch(a, b),
            Action::Pair(a, b) => vec![a, b],
            Action::RemoveGroup(group) => group.as_slice().to_vec(),
            _ => Vec::new(),
        }
    }

    /// The group picker may only consult the current visible slot.
    pub fn can_pick_group(&self, zone: ZoneId) -> bool {
        self.spec.group_rule().is_some() && self.group_card(zone).is_some()
    }

    fn group_card(&self, zone: ZoneId) -> Option<Card> {
        if self.role(zone) != Some(ZoneRole::Tableau)
            || !self.zone(zone).last().is_some_and(|card| card.face_up)
        {
            return None;
        }
        self.playable_top(zone)
    }

    pub(super) fn check_group(&self, slots: GroupSlots) -> Result<(), IllegalMove> {
        let rule = self.spec.group_rule().ok_or(IllegalMove::NoRule)?;
        let cards: Option<Vec<_>> = slots
            .as_slice()
            .iter()
            .map(|&zone| self.group_card(zone))
            .collect();
        if rule.accepts(&cards.ok_or(IllegalMove::NotPlayable)?) {
            Ok(())
        } else {
            Err(IllegalMove::DoesNotFit)
        }
    }

    pub(super) fn group_actions(&self, rule: GroupRule, out: &mut Vec<Action>) {
        fn visit(
            rule: GroupRule,
            visible: &[(ZoneId, Card)],
            zones: &mut Vec<ZoneId>,
            cards: &mut Vec<Card>,
            out: &mut Vec<Action>,
        ) {
            if rule.accepts(cards) {
                out.push(Action::RemoveGroup(
                    GroupSlots::new(zones).expect("ordered legal group"),
                ));
            }
            if rule.can_extend(cards) {
                for (i, &(zone, card)) in visible.iter().enumerate() {
                    zones.push(zone);
                    cards.push(card);
                    visit(rule, &visible[i + 1..], zones, cards, out);
                    cards.pop();
                    zones.pop();
                }
            }
        }
        let visible: Vec<_> = self
            .spec
            .zones_of(ZoneRole::Tableau)
            .into_iter()
            .filter_map(|zone| Some((zone, self.group_card(zone)?)))
            .collect();
        visit(rule, &visible, &mut Vec::new(), &mut Vec::new(), out);
    }
}
