//! Rule-family queries over any spec with foundations: quick foundation moves,
//! conservative autoplay and the complete finish plan. They only read the
//! position and propose [`Action`]s; the caller applies them.

use super::{
    Action, ColourRule, Course, DealRowWidth, DealStep, EmptyAccepts, Game as _, GameSpec,
    HomeOrder, Link, MaxRun, MoveRule, PairMatch, RankStep, RefillRule, RuleGame, SingleRemoval,
    SpecialGroup, SuitRule, WinRule, ZoneId, ZoneRole, ZoneSpec,
};
use crate::{Card, Rank, Suit};

/// Move the top card of `from` to a foundation, if one accepts it.
pub fn foundation_action(game: &RuleGame, from: ZoneId) -> Option<Action> {
    let role = game.spec().zones.get(from.index())?.role;
    if matches!(role, ZoneRole::Foundation | ZoneRole::Stock) {
        return None;
    }
    // A joker has a place of its own instead.
    let joker = game
        .zone(from)
        .last()
        .is_some_and(|top| top.card.is_joker());
    let home = if joker {
        ZoneRole::Discard
    } else {
        ZoneRole::Foundation
    };
    game.spec()
        .zones_of(home)
        .into_iter()
        .map(|to| (Action::Move { from, count: 1, to }, to))
        .filter(|&(action, _)| game.can_apply(action))
        .min_by_key(|&(_, to)| std::cmp::Reverse(still_to_come(game, to)))
        .map(|(action, _)| action)
}

/// How many cards the home still wants after its next one. Of the homes that take a
/// card, the one with most to come needs it first: in Boudoir a Jack goes on its Ten
/// rather than on a place for a single Jack, and a Two goes on a bare Ace rather than
/// on a Three.
fn still_to_come(game: &RuleGame, home: ZoneId) -> usize {
    let capacity = game.spec().zones[home.index()].capacity;
    capacity
        .map_or(13, usize::from)
        .saturating_sub(game.zone(home).len() + 1)
}

/// Whether homes of any suit that are built alike start at different ranks and are
/// full before all ranks have been, as in S Patience. A card then fits several.
fn unlike_starts_compete(game: &RuleGame) -> bool {
    let homes: Vec<_> = game
        .spec()
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .filter_map(|home| {
            let zone = &game.spec().zones[home.index()];
            let onto = zone
                .onto_override
                .filter(|_| zone.capacity.is_some_and(|most| most < 13))?;
            let any = onto.suit == SuitRule::Any && onto.colour == ColourRule::Any;
            let start = start_of(game, home).filter(|_| any)?;
            Some((home_advance(onto.rank)?, start, usize::from(zone.capacity?)))
        })
        .collect();
    // Even and Odd is no such game: its two kinds of home never want the same rank.
    let both_take = |a: &(u8, Rank, usize), b: &(u8, Rank, usize)| {
        Rank::ALL.into_iter().any(|rank| {
            [a, b].into_iter().all(|&(advance, start, most)| {
                home_position(game.spec(), advance, start, rank).is_some_and(|place| place < most)
            })
        })
    };
    homes.iter().any(|a| {
        homes
            .iter()
            .any(|b| a.0 == b.0 && a.1 != b.1 && both_take(a, b))
    })
}

/// How far one card is from the next in a home, going round after the King, or
/// `None` when a home built this way leaves the player a choice of what to play.
fn home_advance(step: RankStep) -> Option<u8> {
    match step {
        RankStep::Ascending | RankStep::AscendingWrap | RankStep::AscendingShort => Some(1),
        RankStep::Descending | RankStep::DescendingWrap | RankStep::DescendingShort => Some(12),
        RankStep::DescendingByTwo | RankStep::DescendingByTwoWrap => Some(11),
        RankStep::Advance(by) => Some(by.value()),
        _ => None,
    }
}

/// The place of `rank` in a home that starts at `base`, counting the ranks the
/// deck has.
fn home_position(spec: &GameSpec, advance: u8, base: Rank, rank: Rank) -> Option<usize> {
    if !spec.left_out.is_empty() {
        let ranks: Vec<_> = spec.ranks().collect();
        let index = |rank| ranks.iter().position(|&kept| kept == rank);
        let (base, rank) = (index(base)?, index(rank)?);
        let step = if advance > 6 {
            ranks.len() - usize::from(13 - advance)
        } else {
            advance.into()
        };
        return (0..ranks.len()).find(|&i| (base + i * step) % ranks.len() == rank);
    }
    let (base, rank) = (base.value() - 1, rank.value() - 1);
    (0..13)
        .find(|&i| (base + i * advance) % 13 == rank)
        .map(usize::from)
}

/// Homes that all build one way: what a card must follow, and where that puts it.
struct Homes<'a> {
    game: &'a RuleGame,
    zones: Vec<ZoneId>,
    /// Suits that may take the same place in a home.
    suited: bool,
    advance: u8,
    base: Rank,
    /// Cards of one suit that find a place; a King may have a pile of its own.
    length: usize,
}

impl<'a> Homes<'a> {
    /// `None` when a card can go to homes that are built in different ways, or
    /// when homes start at a rank nobody has chosen yet.
    fn read(game: &'a RuleGame) -> Option<Self> {
        let spec = game.spec();
        if spec.home_order.is_some() {
            return None;
        }
        let runs = spec
            .run_suits
            .as_ref()
            .map_or(Suit::ALL.len() * usize::from(spec.decks), Vec::len);
        let ordinary = |zone: &ZoneId| spec.zones[zone.index()].onto_override.is_none();
        let zones: Vec<_> = spec.zones_of(ZoneRole::Foundation);
        let grouped = zones.iter().try_fold(0, |sum, zone| {
            let copies = spec.zones[zone.index()].rank_groups?;
            Some(sum + usize::from(copies.get()))
        });
        if grouped == Some(runs) {
            return Some(Self {
                game,
                zones,
                suited: false,
                advance: 1,
                base: Rank::Ace,
                length: 13,
            });
        }

        let mut rules = spec
            .rules
            .iter()
            .filter(|rule| rule.to == ZoneRole::Foundation)
            .map(|rule| rule.onto);
        let onto = rules.next()?;
        if rules.any(|other| other != onto) {
            return None;
        }
        let suited = match onto.suit {
            SuitRule::Same => true,
            SuitRule::Any if onto.colour == ColourRule::Any => false,
            _ => return None,
        };
        let (zones, other): (Vec<_>, Vec<_>) = zones.into_iter().partition(ordinary);
        let mut length = 13;
        let mut base = None;
        for &home in &zones {
            let zone = &spec.zones[home.index()];
            if zone.rank_groups.is_some()
                || zone.ranks.is_some()
                || zone.foundation_indicator.is_some()
            {
                return None;
            }
            length = length.min(zone.capacity.map_or(13, usize::from));
            let rank = start_of(game, home)?;
            if base.replace(rank).is_some_and(|known| known != rank) {
                return None;
            }
        }
        let homes = Self {
            game,
            suited,
            advance: home_advance(onto.rank)?,
            base: base?,
            length,
            zones,
        };
        // A pile of its own may only take what the ordinary homes have no place for.
        let apart = other.iter().all(|&home| {
            let zone = &spec.zones[home.index()];
            zone.onto_override
                .is_some_and(|onto| onto.rank == RankStep::Equal)
                && start_of(game, home).is_some_and(|rank| {
                    homes
                        .position(Card {
                            rank,
                            suit: Suit::Clubs,
                        })
                        .is_none()
                })
        });
        (apart && homes.zones.len() == runs).then_some(homes)
    }

    fn position(&self, card: Card) -> Option<usize> {
        home_position(self.game.spec(), self.advance, self.base, card.rank)
            .filter(|&place| place < self.length)
    }

    /// Whether every card that can stand for `card` in a home is home, once the
    /// cards in `gone` are too. With more decks, one copy does not answer for
    /// the others.
    fn all_home(&self, card: Card, gone: &[Card]) -> bool {
        let stands_for =
            |other: Card| other.rank == card.rank && (!self.suited || other.suit == card.suit);
        let placed = self
            .zones
            .iter()
            .flat_map(|&home| self.game.zone(home))
            .filter(|placed| stands_for(placed.card))
            .count()
            + gone.iter().filter(|&&other| stands_for(other)).count();
        let spec = self.game.spec();
        let counts = |suit: &Suit| !self.suited || *suit == card.suit;
        placed
            >= match &spec.run_suits {
                Some(runs) => runs.iter().filter(|&suit| counts(suit)).count(),
                None => {
                    Suit::ALL.iter().filter(|&suit| counts(suit)).count() * usize::from(spec.decks)
                }
            }
    }

    /// Whether `card` is of no use outside the homes: whatever could lie on it
    /// is home, or would itself go home as soon as it is free and is of no use
    /// either. `gone` are the cards this already counts as home.
    fn is_spare(&self, card: Card, links: &[SupportLink], gone: &mut Vec<Card>) -> bool {
        gone.push(card);
        let spare = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
            .all(|other| {
                let mut holds = links.iter().filter(|link| link.onto.holds(other, card));
                let Some(first) = holds.next() else {
                    return true;
                };
                if self.all_home(other, gone) {
                    return true;
                }
                // A card that can bring loose cards along may not be free itself.
                let buried = first.takes_any_group || holds.any(|link| link.takes_any_group);
                let Some(place) = self.position(other) else {
                    return false;
                };
                let ready = place == 0
                    || Suit::ALL
                        .into_iter()
                        .flat_map(|suit| Rank::ALL.map(|rank| Card { suit, rank }))
                        .filter(|below| {
                            self.position(*below) == Some(place - 1)
                                && (!self.suited || below.suit == other.suit)
                        })
                        .all(|below| self.all_home(below, gone));
                ready && !buried && self.is_spare(other, links, gone)
            });
        gone.pop();
        spare
    }
}

/// What may be put on a card outside the homes.
struct SupportLink {
    onto: Link,
    /// The moved card may have cards on it in any order, as in Yukon.
    takes_any_group: bool,
}

fn support_links(spec: &GameSpec) -> Vec<SupportLink> {
    // Only jokers go to their place, so it supports no other card.
    let holds_cards = |role: ZoneRole| {
        role != ZoneRole::Foundation && (role != ZoneRole::Discard || spec.jokers == 0)
    };
    let from_rules = spec
        .rules
        .iter()
        .filter(|rule| {
            holds_cards(rule.to)
                && spec
                    .zones
                    .iter()
                    .any(|zone| zone.role == rule.to && zone.capacity != Some(1))
        })
        .map(|rule| SupportLink {
            onto: rule.onto,
            takes_any_group: rule.max_run != MaxRun::One && rule.run.rank == RankStep::Any,
        });
    let from_zones = spec
        .zones
        .iter()
        .filter(|zone| holds_cards(zone.role))
        .filter_map(|zone| zone.onto_override)
        .map(|onto| SupportLink {
            onto,
            takes_any_group: false,
        });
    from_rules
        .chain(from_zones)
        // Where any card may lie on any other, no single card is needed for it.
        .filter(|link| {
            !matches!(
                link.onto,
                Link {
                    rank: RankStep::Any,
                    colour: ColourRule::Any,
                    suit: SuitRule::Any,
                }
            )
        })
        .collect()
}

/// Whether homes can be judged one card at a time: the deal is won by filling
/// them, and nothing removes or rearranges cards behind the player's back.
fn wins_by_homes(spec: &GameSpec) -> bool {
    let filled = match spec.win {
        WinRule::AllCardsIn(role) | WinRule::CountIn { role, .. } => role == ZoneRole::Foundation,
        _ => false,
    };
    filled
        && spec.collect.is_none()
        && spec.pair.is_none()
        && spec.compaction.is_none()
        && spec.reach.is_none()
        && spec.clock.is_none()
}

/// The rank a home starts at, unless the player is still to choose it.
fn start_of(game: &RuleGame, home: ZoneId) -> Option<Rank> {
    match game.zone(home).first() {
        Some(bottom) => Some(bottom.card.rank),
        None => game.vacancy(home)?.rank,
    }
}

/// How many cards of `rank` are not in a home.
fn ranks_out(game: &RuleGame, rank: Rank) -> usize {
    let spec = game.spec();
    let zones = spec.zones.iter().enumerate();
    zones
        .filter(|(_, zone)| zone.role != ZoneRole::Foundation)
        .flat_map(|(index, _)| game.zone(ZoneId(index as u16)))
        .filter(|state| state.card.rank == rank)
        .count()
}

/// Whether `card` would be the first or second in the home `to`, or one of the
/// first two ranks where a home takes several of each. Homes that count in steps
/// of different sizes, as in Calculation, leave a choice even then.
fn starts_a_home(game: &RuleGame, card: Card, to: ZoneId) -> bool {
    let spec = game.spec();
    let shared = spec
        .rules
        .iter()
        .find(|rule| rule.to == ZoneRole::Foundation)
        .map(|rule| rule.onto.rank);
    // The size of the steps of a home that can ever take the card.
    let size = |home: ZoneId| -> Option<Option<u8>> {
        let zone = &spec.zones[home.index()];
        if zone.fixed_suit.is_some_and(|suit| suit != card.suit) {
            return None;
        }
        if zone.rank_groups.is_some() {
            return Some(Some(1));
        }
        if zone.ranks.is_some() {
            return Some(None);
        }
        let rank = zone.onto_override.map_or(shared, |link| Some(link.rank))?;
        let base = start_of(game, home)?;
        let advance = match rank {
            RankStep::Equal => return (base == card.rank).then_some(None),
            _ => match home_advance(rank) {
                Some(advance) => advance,
                None => return Some(None),
            },
        };
        let place = home_position(spec, advance, base, card.rank)?;
        (place < zone.capacity.map_or(13, usize::from)).then_some(Some(advance.min(13 - advance)))
    };
    let Some(first) = size(to).flatten() else {
        return false;
    };
    // Which suit starts at which rank is up to the player.
    let picks_suit = spec.zones[to.index()]
        .empty_override
        .is_some_and(|empty| matches!(empty, EmptyAccepts::RankInNewSuit(_)))
        && game.zone(to).is_empty();
    let one_way = spec
        .zones_of(ZoneRole::Foundation)
        .into_iter()
        .filter_map(size)
        .all(|other| other == Some(first));
    let copies = spec.zones[to.index()]
        .rank_groups
        .map_or(1, |copies| usize::from(copies.get()));
    // With only one home, cards of the same rank compete for the next place.
    let shared_home = copies == 1
        && spec.zones_of(ZoneRole::Foundation).len() == 1
        && spec.zones[to.index()].fixed_suit.is_none()
        && !game.zone(to).is_empty();
    one_way
        && !picks_suit
        && !shared_home
        && start_of(game, to).is_some()
        && game.zone(to).len() < 2 * copies
        && !holds_later_card(game, card, to)
}

/// Whether a card that comes later in the home `to` could still be laid on
/// `card`, such as a Queen on the first King, where `to` goes down and other homes
/// go up. Where all homes go one way the player expects their first cards to go.
fn holds_later_card(game: &RuleGame, card: Card, to: ZoneId) -> bool {
    let spec = game.spec();
    let home = &spec.zones[to.index()];
    let shared = spec
        .rules
        .iter()
        .find(|rule| rule.to == ZoneRole::Foundation)
        .map(|rule| rule.onto.rank);
    let advance = |zone: &ZoneSpec| {
        zone.onto_override
            .map(|link| link.rank)
            .or(shared)
            .and_then(home_advance)
    };
    let goes_up = |zone: &ZoneSpec| {
        zone.role == ZoneRole::Foundation && advance(zone).is_some_and(|step| step <= 6)
    };
    let Some(advance) = advance(home).filter(|&step| step > 6) else {
        return false;
    };
    if !spec.zones.iter().any(goes_up) {
        return false;
    }
    let Some(base) = start_of(game, to).filter(|_| home.rank_groups.is_none()) else {
        return false;
    };
    let place = home_position(spec, advance, base, card.rank);
    let links = support_links(spec);
    let mut out = spec
        .zones
        .iter()
        .enumerate()
        .filter(|(_, zone)| zone.role != ZoneRole::Foundation)
        .flat_map(|(index, _)| game.zone(ZoneId(index as u16)));
    out.any(|other| {
        home_position(spec, advance, base, other.card.rank) > place
            && links.iter().any(|link| link.onto.holds(other.card, card))
    })
}

/// Whether the waste turns up the next card of the stock by itself, as in Fly. That
/// card is the same wherever the last one goes, unless the stock also deals rows.
fn waste_fills_itself(spec: &GameSpec) -> bool {
    spec.deal_row.is_none()
        && spec
            .refill
            .is_some_and(|refill| refill == RefillRule::one(ZoneRole::Stock, ZoneRole::Waste))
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
        refill.to == role
            && !(role == ZoneRole::Waste && waste_fills_itself(spec))
            && (feeds(refill.from) || refill.fallback.is_some_and(feeds))
    }) || spec.zones[from.index()]
        .refilled_by
        .iter()
        .any(|&source| !game.zone(source).is_empty());
    let steers_row = spec.deal_row.is_some_and(|row| {
        let by_vacancy = match row.width {
            DealRowWidth::OccupiedOnly => row.to == role,
            DealRowWidth::DivertFinalPartial { to } => to == role,
            DealRowWidth::Full
            | DealRowWidth::FirstOnly
            | DealRowWidth::OneFewerEachPass
            | DealRowWidth::LastRowTo(_)
            | DealRowWidth::DropsOnto(_)
            | DealRowWidth::RankSentHome(_)
            | DealRowWidth::NextAtRank(_)
            | DealRowWidth::UnderItsRank
            | DealRowWidth::EmptyFirst
            | DealRowWidth::AllowFinalPartial
            | DealRowWidth::GapsThenRow(_)
            | DealRowWidth::BetweenReserves
            | DealRowWidth::LastOneOpen
            | DealRowWidth::SkipKingRuns(_) => false,
        };
        (by_vacancy || (row.require_no_empty && row.to == role)) && holds_cards(ZoneRole::Stock)
    });
    game.zone(from).len() == 1 && (refills || steers_row)
}

/// Whether taking the last card of `from` would bring in fewer cards than an empty
/// column can get, because the waste holds too few. Waiting gives the player more.
fn refills_short(game: &RuleGame, from: ZoneId) -> bool {
    let spec = game.spec();
    let left = |zone| game.zone(zone).len();
    spec.refill.is_some_and(|refill| {
        refill.from == ZoneRole::Waste
            && refill.to == spec.zones[from.index()].role
            && left(from) == 1
            && spec
                .first_of(refill.from)
                .is_some_and(|waste| (1..usize::from(refill.count)).contains(&left(waste)))
    })
}

/// Whether taking the last open card of `from` would scatter the hidden ones below it.
/// The player chooses when that happens.
fn scatters(game: &RuleGame, from: ZoneId) -> bool {
    game.spec().course == Some(Course::Scatters)
        && game
            .zone(from)
            .iter()
            .rev()
            .nth(1)
            .is_some_and(|below| !below.face_up)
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
/// any point of the deal.
///
/// The first and second card of a home always go: nobody plans with a card that
/// has nothing left to wait for. A later card goes when all of this holds:
///
/// - Whatever the rules could ever let lie on it is home, or would go home by
///   itself once it is free. So the card is not needed as a support. Where the
///   rules let cards come back from the homes, the player can still take this
///   one back too.
/// - Playing it does not change which cards the stock or a refill brings out
///   later. A waste card is left alone while several cards are turned at a time
///   and the waste can still be turned over.
///
/// Where homes of any suit were started by the deal, as in Stalactites, equal
/// cards compete for few places. There only the last card of a rank goes. The same
/// holds where homes of any suit start at different ranks, as in S Patience.
///
/// Where several homes take the card, it goes to the one with most cards still to come.
///
/// No card goes while a gap has to be filled before the next row.
///
/// In games that gather the piles and deal them again, such as Cruel, every card
/// that leaves changes the next redeal. The card still goes: the player expects
/// it to, and a search of 200 Cruel deals found none that this made unwinnable.
///
/// It may turn up the card below, as the same move does by hand. Looks at waste,
/// cell, reserve and tableau tops, in that order, but at the waste last where it
/// fills itself.
pub fn safe_foundation_action(game: &RuleGame) -> Option<Action> {
    use ZoneRole::{Cell, Foundation, Reserve, Tableau, Waste};
    let spec = game.spec();
    if spec.gallery().is_some() {
        return ace_to_set_aside(game);
    }
    if spec.course == Some(Course::DiamondsHome) {
        // The first diamond is a choice. The others can go nowhere else.
        let home = spec.first_of(Foundation)?;
        let mut actions = game.legal_actions().into_iter();
        return actions
            .find(|action| matches!(action, Action::Move { to, .. } if *to == home))
            .filter(|_| !game.zone(home).is_empty());
    }
    if game.is_won() || !wins_by_homes(spec) || gap_wants_a_card(game) {
        return None;
    }
    let mut home_rules = spec.rules.iter().filter(|rule| rule.to == Foundation);
    if home_rules.all(|rule| {
        rule.max_run == MaxRun::One && rule.onto == Link::ANY && rule.empty == EmptyAccepts::Any
    }) {
        // Any order will do, and what lies on such a card would only bury it.
        let mut actions = game.legal_actions().into_iter();
        return actions.find(|action| matches!(action, Action::Move { .. }));
    }
    let targets = spec.zones_of(Foundation);
    let homes = Homes::read(game);
    let links = support_links(spec);
    let competing = spec.rules.iter().any(|rule| {
        rule.to == Foundation
            && rule.onto.suit == SuitRule::Any
            && rule.onto.colour == ColourRule::Any
            && rule.empty == EmptyAccepts::None
    }) || unlike_starts_compete(game);
    let turns_over = spec.stock.is_some_and(|stock| {
        stock.draw > 1
            && game
                .redeal_limit()
                .is_none_or(|limit| game.redeals_used() < limit)
    });

    // Where equal cards fit the same home, one that lies on others goes first. A
    // waste that turns up its next card by itself can wait for that.
    let sources = if waste_fills_itself(spec) {
        [Cell, Reserve, Tableau, Waste]
    } else {
        [Waste, Cell, Reserve, Tableau]
    };
    sources
        .into_iter()
        .flat_map(|role| {
            spec.zones_of(role)
                .into_iter()
                .map(move |zone| (role, zone))
        })
        .find_map(|(role, from)| {
            let card = game.zone(from).last().filter(|top| top.face_up)?.card;
            if competing && ranks_out(game, card.rank) > 1 {
                return None;
            }
            let plays: Vec<_> = targets
                .iter()
                .map(|&to| (Action::Move { from, count: 1, to }, to))
                .filter(|&(action, _)| game.can_apply(action))
                .collect();
            let best = *plays
                .iter()
                .min_by_key(|&&(_, to)| std::cmp::Reverse(still_to_come(game, to)))?;
            if refills_short(game, from) || scatters(game, from) {
                return None;
            }
            if let Some(&early) = plays.iter().find(|&&(_, to)| {
                starts_a_home(game, card, to)
                    || (game.zone(to).len() < 2 && follows_set_order(game, to))
            }) {
                let choice = if holds_later_card(game, card, best.1) {
                    early
                } else {
                    best
                };
                return Some(choice.0);
            }
            let safe = !(role == Waste && turns_over)
                && !emptying_matters(game, from)
                && (follows_set_order(game, best.1)
                    || homes
                        .as_ref()
                        .is_some_and(|homes| homes.is_spare(card, &links, &mut Vec::new())));
            safe.then_some(best.0)
        })
}

/// An Ace in the way of a [`super::Gallery`]. Where a gap keeps the stock from dealing,
/// the player chooses when the Aces among the pictures leave.
fn ace_to_set_aside(game: &RuleGame) -> Option<Action> {
    let spec = game.spec();
    let gaps_block = spec.deal_row.is_some_and(|row| row.require_no_empty)
        && spec
            .first_of(ZoneRole::Stock)
            .is_some_and(|stock| !game.zone(stock).is_empty());
    let sources = [ZoneRole::Waste, ZoneRole::Reserve, ZoneRole::Tableau];
    sources
        .into_iter()
        .filter(|&role| role != ZoneRole::Tableau || !gaps_block)
        .flat_map(|role| spec.zones_of(role))
        .find_map(|from| foundation_action(game, from))
}

/// Whether the order in which the home `to` gets its cards is settled for the next
/// one, in a game without building where only the foundations matter.
fn follows_set_order(game: &RuleGame, to: ZoneId) -> bool {
    let next = game.zone(to).len();
    let rules = &game.spec().rules;
    let one_line = |rule: &MoveRule| rule.onto.rank == RankStep::AscendingSuitAfterSuit;
    if rules.iter().any(one_line) {
        // Every other card has to wait for this one.
        return true;
    }
    match game.spec().home_order {
        // A card there never stands in the way, and may let others follow. Its first
        // card is different: an earlier home waits for less, so which suit gets it
        // is the player's choice until one suit is left.
        Some(HomeOrder::AsBefore) => {
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            next > 0 || homes.iter().filter(|&&h| game.zone(h).is_empty()).count() == 1
        }
        Some(HomeOrder::AllAlike | HomeOrder::SuitsAlike) => {
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            homes.iter().any(|&home| game.zone(home).len() > next)
        }
        // Only its two neighbours in suit could lie on the card in a column. One is
        // home already, and the other can follow at once.
        Some(HomeOrder::OneWay) => {
            let homes = game.spec().zones_of(ZoneRole::Foundation);
            homes.iter().any(|&home| game.zone(home).len() > 1)
        }
        // A new home needs a card that no other home waits for, so each card counts.
        Some(HomeOrder::ColumnByColumn | HomeOrder::LeftToRight) | None => false,
    }
}

/// Remove a card that is only ever removed alone, such as a King in Pyramid.
///
/// Where the cards close up afterwards, as in Neighbour, taking it changes which
/// cards touch, so the player chooses when. Where a full table is needed before cards
/// can leave (Camelot), each card taken is one more place to fill. On one of several wastes that can still
/// be turned over, it decides which waste every later card comes to.
pub fn safe_single_removal(game: &RuleGame) -> Option<Action> {
    if game.spec().compaction.is_some() || game.spec().removes_when_full {
        return None;
    }
    let pair = game.spec().pair.as_ref()?;
    let (SingleRemoval::Rank(rank) | SingleRemoval::From(rank)) = pair.single else {
        return None;
    };
    // Every other rank is at least one, so a full sum leaves nothing to add.
    let alone = match pair.matching {
        PairMatch::Sum(total) => total <= rank.value(),
        // In Eighteens the Twos to Tens are exactly enough for the court cards,
        // so an Ace in a group would leave some of them behind.
        PairMatch::Group(rule) if rule.with_court => rank == Rank::Ace && rule.total == 18,
        PairMatch::Group(rule) => {
            rule.total == rank.value()
                && matches!(rule.special, SpecialGroup::OneOfEach(ranks) if !ranks.contains(&rank))
        }
        _ => false,
    };
    if game.is_won() || !alone {
        return None;
    }
    let deals_again = game
        .spec()
        .deal_row
        .is_some_and(|row| game.redeals_used() < row.redeals);
    pair.from
        .iter()
        .filter(|&&role| !(role == ZoneRole::Waste && deals_again))
        .flat_map(|&role| game.spec().zones_of(role))
        .map(Action::Remove)
        .find(|&action| game.can_apply(action))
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

/// The whole way to a win, by the planner that fits the goal of the game.
pub fn proven_finish(game: &RuleGame) -> Option<Vec<Action>> {
    let spec = game.spec();
    if spec.first_of(ZoneRole::Foundation).is_some() {
        finish_plan(game).or_else(|| collection_finish_plan(game))
    } else if spec.pair.is_some() {
        removal_finish_plan(game)
    } else {
        target_finish_plan(game)
            .or_else(|| collection_finish_plan(game))
            .or_else(|| pile_merge_finish_plan(game))
            .or_else(|| gap_finish_plan(game))
    }
}

fn jokers_in_play(game: &RuleGame) -> bool {
    let view = game.view();
    let mut zones = view.zones.iter();
    zones.any(|zone| {
        zone.role != ZoneRole::Discard && zone.cards.iter().any(|state| state.card.is_joker())
    })
}

/// A complete finish for visible, stockless games that sweep finished runs away
/// or are won when every column holds one.
/// Each step joins cards that belong together in a run and parts none, starting
/// with a step that finishes a run when there is one. Never backtracks: returns
/// nothing unless the entire line wins.
pub fn collection_finish_plan(game: &RuleGame) -> Option<Vec<Action>> {
    use ZoneRole::{Cell, Foundation, Reserve, Tableau};
    let spec = game.spec();
    // A sweep must take whole suits, or all cards of a rank, home and leave nothing else to do there.
    let (link, len) = match (&spec.win, &spec.collect) {
        // Where an Ace follows a King, a column holds both decks of a suit.
        (WinRule::SortedColumns(link), None) if link.rank == RankStep::AscendingWrap => (link, 26),
        (WinRule::SortedColumns(link), None) => (link, 13),
        (WinRule::AllCardsIn(Foundation), Some(collect))
            if collect.from == Tableau
                && collect.to == Foundation
                && collect.link.rank != RankStep::DescendingByTwoAcesApart
                && spec.refill.is_none() =>
        {
            (&collect.link, collect.len)
        }
        // Once no joker is left on the table, the rest is the ordinary game.
        (WinRule::CountIn { .. }, Some(collect)) if spec.jokers > 0 && !jokers_in_play(game) => {
            (&collect.link, collect.len)
        }
        _ => return None,
    };
    if game.is_won()
        || !matches!(
            (len, link.rank),
            (
                13,
                RankStep::Descending | RankStep::DescendingWrap | RankStep::Ascending
            ) | (26, RankStep::AscendingWrap)
                | (4, RankStep::Equal)
        )
        || spec
            .rules
            .iter()
            .any(|rule| rule.to == Foundation || rule.from == Foundation)
        || spec.pair.is_some()
        || spec.compaction.is_some()
        || spec.clock.is_some()
        || game.view().zones.iter().any(|zone| {
            (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
                || zone.cards.iter().any(|card| !card.face_up)
        })
    {
        return None;
    }
    let (tableau, completed) = (spec.zones_of(Tableau), spec.zones_of(Foundation));
    let done = |state: &RuleGame| -> usize {
        let cards: usize = completed.iter().map(|&zone| state.zone(zone).len()).sum();
        cards / usize::from(len)
    };
    let sorted = matches!(spec.win, WinRule::SortedColumns(_));
    let joined = |state: &RuleGame| -> usize {
        // A finished column stands on the first card of its run, so putting one there counts
        // too. Where a column holds both decks, only one of the two first cards ends below.
        let mut starts: Vec<_> = tableau
            .iter()
            .filter(|_| sorted)
            .filter_map(|&zone| state.zone(zone).first())
            .map(|state| state.card)
            .filter(|card| card.rank == link.first_of_run())
            .collect();
        if len == 26 {
            starts.sort_unstable_by_key(|card| card.suit as u8);
            starts.dedup();
        }
        let within: usize = tableau
            .iter()
            .flat_map(|&zone| state.zone(zone).windows(2))
            .filter(|pair| link.holds(pair[1].card, pair[0].card))
            .count();
        within + starts.len() + done(state) * usize::from(len - 1)
    };

    let mut sim = game.clone();
    let mut plan = Vec::new();
    // Every step joins at least two cards, so there cannot be more steps than cards.
    for _ in 0..usize::from(spec.decks) * 52 {
        let (before, finished) = (joined(&sim), done(&sim));
        let mut next = None;
        for action in sim.legal_actions() {
            let Action::Move { from, to, .. } = action else {
                continue;
            };
            let source = spec.zones[from.index()].role;
            if !matches!(source, Tableau | Cell | Reserve) || !tableau.contains(&to) {
                continue;
            }
            sim.apply(action).ok()?;
            let (joins, finishes) = (joined(&sim) > before, done(&sim) > finished);
            if !sim.undo() {
                return None;
            }
            if finishes {
                next = Some(action);
                break;
            }
            if joins && next.is_none() {
                next = Some(action);
            }
        }
        let next = next?;
        sim.apply(next).ok()?;
        plan.push(next);
        if sim.is_won() {
            return Some(plan);
        }
    }
    None
}

/// Whether a spec uses stockless, leftward whole-pile merges to win.
/// This is a rule-shape check, not a statement that a given board is solvable.
pub fn supports_pile_merge_finish(spec: &GameSpec) -> bool {
    matches!(
        spec.win,
        WinRule::PilesLeft {
            role: ZoneRole::Tableau,
            ..
        }
    ) && spec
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
        || game.spec().gap_grid().is_none()
        || game.view().zones.iter().any(|zone| {
            (zone.role == ZoneRole::Stock && !zone.cards.is_empty())
                || zone.cards.iter().any(|card| !card.face_up)
        })
    {
        return None;
    }
    let mut sim = game.clone();
    let mut previous = sim.gap_runs();
    let mut plan = Vec::new();
    while !sim.is_won() {
        // Every step makes one of the runs longer and none shorter.
        let (action, next) = sim.legal_actions().into_iter().find_map(|action| {
            sim.apply(action).ok()?;
            let next = sim.gap_runs();
            sim.undo();
            let kept = next.iter().zip(&previous).all(|(n, p)| n >= p);
            (kept && next != previous).then_some((action, next))
        })?;
        sim.apply(action).ok()?;
        plan.push(action);
        previous = next;
    }
    Some(plan)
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

/// What a move between the piles of a [`super::Gallery`] and its reserves is worth. The
/// cards that are in place already never move.
fn gallery_score(game: &RuleGame, from: ZoneId, count: usize, to: ZoneId) -> Option<u8> {
    let role = |zone: ZoneId| game.spec().zones[zone.index()].role;
    let whole = count == game.zone(from).len();
    match (role(from), role(to)) {
        (_, ZoneRole::Foundation) => Some(100),
        (_, ZoneRole::Tableau) if game.zone(to).is_empty() || game.is_settled(to) => Some(60),
        (ZoneRole::Tableau, ZoneRole::Tableau) => whole.then_some(50),
        (_, ZoneRole::Tableau) => Some(40),
        (ZoneRole::Tableau, _) => Some(20),
        _ => (!whole).then_some(4),
    }
}

/// Legal actions that make progress, best first, for a Hint command. Foundation
/// moves and removals lead, then moves that turn up a face-down card, empty a pile,
/// or play from the waste or a cell, then other tableau moves, free-cell parking
/// (unless it reveals a card), a row deal and finally the stock draw. A move that only shifts a whole pile onto
/// an equivalent empty one, or taking a card back off a foundation, is never suggested. A card
/// that fits several homes is shown at the one with most cards still to come. Otherwise equal
/// scores keep the engine's action order, so the list is deterministic. Never
/// changes the position.
pub fn hints(game: &RuleGame) -> Vec<Action> {
    let spec = game.spec();
    if spec.hands.is_some() {
        return game.hand_hints();
    }
    let role = |z: ZoneId| spec.zones[z.index()].role;
    let mut scored: Vec<(u8, Action)> = Vec::new();
    for action in game.legal_actions() {
        let score = match action {
            Action::CompoundMove { .. } => continue, // Manual shortcut, not a hint.
            Action::ExtractBuried { from, to, .. } if from == to => {
                // The only raise: first for a card that can go home, then to another pile.
                let mut raised = game.clone();
                let applied = raised.apply(action).is_ok();
                let goes_to = |wanted: ZoneRole| {
                    spec.zones_of(wanted)
                        .into_iter()
                        .any(|to| applied && raised.can_apply(Action::Move { from, count: 1, to }))
                };
                if goes_to(ZoneRole::Foundation) {
                    12
                } else if goes_to(ZoneRole::Tableau) {
                    11
                } else {
                    1
                }
            }
            Action::ExtractBuried { .. } if spec.plays_buried_freely() => 88,
            Action::ExtractBuried { .. } => 12,
            Action::Pair(..) | Action::RemoveGroup(_) => 95,
            Action::Remove(_) => 90,
            // One of a few redeals that stay available: look for a move first.
            Action::Redeal if spec.gather.is_some() || spec.rotations.is_some() => 3,
            Action::DealRow | Action::Fill | Action::Redeal => 15,
            // Finding the cards is the whole game.
            Action::TurnUp(_) => continue,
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
                    && spec.gap_grid().is_none()
                    && !(spec.gallery().is_some() && role(to) == ZoneRole::Tableau)
                {
                    continue;
                }
                if spec.gallery().is_some() {
                    if let Some(score) = gallery_score(game, from, count, to) {
                        scored.push((score, action));
                    }
                    continue;
                }
                match role(to) {
                    // It can always go later, and until then it can help.
                    ZoneRole::Discard if pile[pile.len() - 1].card.is_joker() => 4,
                    ZoneRole::Foundation => 100,
                    _ if reveals => 70,
                    // A joker fits nearly everywhere, so moving it about gains nothing.
                    _ if pile[pile.len() - count].card.is_joker()
                        && role(from) == ZoneRole::Tableau
                        && !empties =>
                    {
                        3
                    }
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
    // Of the homes for one card, point at the one that Auto and the quick move choose.
    let home_for = |action: Action| match action {
        Action::Move { from, to, .. } if role(to) == ZoneRole::Foundation => Some((from, to)),
        _ => None,
    };
    let same_card = |a: &(u8, Action), b: &(u8, Action)| {
        home_for(a.1).is_some_and(|(from, _)| home_for(b.1).is_some_and(|(f, _)| f == from))
    };
    for choices in scored.chunk_by_mut(same_card) {
        choices.sort_by_key(|&(_, action)| {
            home_for(action).map(|(_, to)| std::cmp::Reverse(still_to_come(game, to)))
        });
    }
    scored.into_iter().map(|(_, action)| action).collect()
}
