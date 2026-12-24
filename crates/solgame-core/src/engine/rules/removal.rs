//! Which cards can be removed together or alone: pairs, singles and groups.

use super::super::model::GroupSlots;
use super::super::spec::{GroupRule, PairMatch, PairReach, SingleRemoval};
use super::{Action, IllegalMove, RuleGame, ZoneId, ZoneRole};
use crate::{Card, Rank};

mod memory;

impl PairMatch {
    /// Whether these two cards go together, wherever they lie.
    pub(in crate::engine) fn holds(self, a: Card, b: Card) -> bool {
        match self {
            Self::Never | Self::Group(_) => false,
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
            Self::RankAndColour => a.rank == b.rank && a.suit.is_red() == b.suit.is_red(),
            Self::RankOtherColour => a.rank == b.rank && a.suit.is_red() != b.suit.is_red(),
            Self::SameCard => a == b,
            Self::Near => a.rank.value().abs_diff(b.rank.value()) <= 1,
            Self::Next { round } => {
                let apart = a.rank.value().abs_diff(b.rank.value());
                apart == 1 || round && apart == 12
            }
            Self::SameSuit => a.suit == b.suit,
            Self::SameSuitNonAce => a.suit == b.suit && a.rank != Rank::Ace && b.rank != Rank::Ace,
        }
    }
}

impl RuleGame {
    pub(super) fn check_remove(&self, zones: &[ZoneId]) -> Result<(), IllegalMove> {
        let rule = self.spec.pair.as_ref().ok_or(IllegalMove::NoRule)?;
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
                let matches = rule.matching.holds(a, b);
                let reaches = match rule.reach {
                    PairReach::Any => true,
                    // Turning the second card already removes the pair.
                    PairReach::FromMemory => return Err(IllegalMove::NoRule),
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
