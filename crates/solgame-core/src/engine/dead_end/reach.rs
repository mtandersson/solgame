//! A quick proof that a deal is lost: some card can never get where it must go.
//!
//! It plays an easier game, in which a card that could once leave its place never
//! stands in the way again and still helps everywhere it could go. What cannot be
//! done there cannot be done in the real game either. Unseen cards count as
//! any of the cards nobody has seen, as soon as one of them could be turned up.

use super::super::rules::Seen;
use super::super::{
    Course, DealRowWidth, EmptyAccepts, GameSpec, Link, MaxRun, PairMatch, RuleGame, SingleRemoval,
    SuitRule, WinRule, ZoneId, ZoneRole, ZoneSpec,
};
use crate::{Card, Rank, Suit};

/// One card on the table, or one of the unseen cards, whose place nobody knows.
#[derive(Clone, Copy)]
struct Node {
    /// `None` for a place that holds an unseen card.
    card: Option<Card>,
    /// `None` for an unseen card.
    zone: Option<usize>,
    /// Whether it lies on the node before this one.
    on_other: bool,
    /// Whether the node after this one lies on it.
    covered: bool,
    face_up: bool,
    at_home: bool,
}

/// Kinds of cards, one bit for each.
type Kinds = u64;

fn kind(card: Card) -> usize {
    card.suit as usize * Rank::ALL.len() + usize::from(card.rank.value()) - 1
}

/// The aces.
const EVERY_SUIT: Kinds = 1 | 1 << 13 | 1 << 26 | 1 << 39;

/// For every kind of card, the kinds it goes with.
type Partners = [Kinds; 52];

/// The rules of a game as tables, since the search asks for them all the time.
pub(super) struct Tables {
    all: Vec<Partners>,
    /// For every move rule and target pile, what a card may be put on there.
    onto: Vec<Vec<usize>>,
    /// What can be removed together with a card.
    pair: Option<usize>,
}

impl Tables {
    pub(super) fn new(spec: &GameSpec) -> Self {
        fn table(goes_with: impl Fn(Card, Card) -> bool) -> Partners {
            let mut table = [0; 52];
            let cards = || {
                let ranks = |suit| Rank::ALL.map(|rank| Card { suit, rank });
                Suit::ALL.into_iter().flat_map(ranks)
            };
            for card in cards() {
                for other in cards().filter(|&other| goes_with(card, other)) {
                    table[kind(card)] |= 1 << kind(other);
                }
            }
            table
        }
        let mut links: Vec<Link> = Vec::new();
        let onto = spec.rules.iter().map(|rule| {
            let zones = spec.zones.iter().map(|zone| {
                let link = zone.onto_override.unwrap_or(rule.onto);
                links
                    .iter()
                    .position(|&known| known == link)
                    .unwrap_or_else(|| {
                        links.push(link);
                        links.len() - 1
                    })
            });
            zones.collect()
        });
        let onto = onto.collect();
        let mut all: Vec<_> = links
            .into_iter()
            .map(|link| table(|card, other| link.holds(card, other)))
            .collect();
        let pair = spec.pair.as_ref().map(|rule| {
            all.push(table(|card, other| rule.matching.holds(card, other)));
            all.len() - 1
        });
        Self { all, onto, pair }
    }
}

/// What the cards can do in the easier game.
pub(super) struct Reach<'a> {
    game: &'a RuleGame,
    spec: &'a GameSpec,
    tables: &'a Tables,
    /// The kinds that are loose, and those that can be the last card of each pile.
    loose_kinds: Kinds,
    open_kinds: Vec<Kinds>,
    /// The kinds that can still come home.
    coming_home: Kinds,
    /// The kinds that can be removed, and those of which two cards can.
    at_hand: Kinds,
    twice_at_hand: Kinds,
    /// The piles that every card can leave.
    can_empty: Vec<bool>,
    /// Whether a run with a card of each suit can still be completed.
    can_collect: [bool; 4],
    nodes: Vec<Node>,
    /// The first node of every pile and the number of its cards.
    piles: Vec<(usize, usize)>,
    /// It can leave its place.
    loose: Vec<bool>,
    /// It can get to a foundation.
    home: Vec<bool>,
    /// A card that has to stay where it is, to see what depends on it.
    held: Option<usize>,
    /// Homes give their cards back.
    homes_open: bool,
    /// The waste can be turned over again.
    waste_open: bool,
    any_unseen_open: bool,
}

/// Whether the rules leave this method nothing to say.
fn is_beyond(game: &RuleGame) -> bool {
    let spec = game.spec();
    let redeals = spec.has_unlimited_redeal()
        || spec
            .manual_redeal_limit()
            .is_some_and(|limit| game.redeals_used() < limit);
    redeals
        || game.remaining_buried_draw()
        || spec.loose_reserves
        || spec.heads.is_some()
        || spec
            .zones
            .iter()
            .any(|zone| zone.manual_last_reveal && zone.role == ZoneRole::Tableau)
        || spec
            .deal_row
            .is_some_and(|row| row.width == DealRowWidth::UnderItsRank)
        || spec.jokers > 0
        || spec.reach.is_some()
        || spec.clock.is_some()
        || matches!(
            spec.course,
            Some(
                Course::Captures
                    | Course::Scatters
                    | Course::SetsAside
                    | Course::TopsUp
                    | Course::OpenCard
                    | Course::Exchanges
                    | Course::SetFirst
                    | Course::Totals
                    | Course::BothEnds
                    | Course::DiamondsHome
            )
        )
        || spec
            .rules
            .iter()
            .any(|rule| rule.max_run == MaxRun::WholePile)
        || matches!(
            spec.win,
            WinRule::PilesLeft { .. }
                | WinRule::SuitedGapRows(_)
                | WinRule::AllFaceUp
                | WinRule::FoursInColumns
                | WinRule::Gallery(_)
                | WinRule::InPlace
        )
}

/// `false` only if the deal is certainly lost.
pub(super) fn may_win(game: &RuleGame, seen: &Seen, tables: &Tables) -> bool {
    match Reach::of(game, seen, tables, None) {
        Some(reach) => reach.may_win(),
        None => true,
    }
}

impl<'a> Reach<'a> {
    /// `None` for games that this method cannot judge.
    pub(super) fn of(
        game: &'a RuleGame,
        seen: &Seen,
        tables: &'a Tables,
        held: Option<usize>,
    ) -> Option<Self> {
        if is_beyond(game) {
            return None;
        }
        let spec = game.spec();
        let mut nodes = Vec::with_capacity(2 * seen.len());
        let mut piles = Vec::with_capacity(spec.zones.len());
        let mut unseen = Vec::new();
        for (index, zone) in spec.zones.iter().enumerate() {
            let cards = game.zone(ZoneId(index as u16));
            piles.push((nodes.len(), cards.len()));
            for (place, state) in cards.iter().enumerate() {
                let known = seen[state.instance.0];
                if !known {
                    unseen.push(state.card);
                }
                nodes.push(Node {
                    card: known.then_some(state.card),
                    zone: Some(index),
                    on_other: place > 0,
                    covered: place + 1 < cards.len(),
                    face_up: state.face_up,
                    at_home: zone.role == ZoneRole::Foundation,
                });
            }
        }
        // In this order nothing tells where they came from.
        unseen.sort_unstable_by_key(|card| (card.rank, card.suit as u8));
        nodes.extend(unseen.into_iter().map(|card| Node {
            card: Some(card),
            zone: None,
            on_other: false,
            covered: false,
            face_up: true,
            at_home: false,
        }));
        let homes_open = spec
            .rules
            .iter()
            .any(|rule| rule.from == ZoneRole::Foundation);
        let redeal_left = |limit: Option<u8>| limit.is_none_or(|most| game.redeals_used() < most);
        let waste_open = spec
            .stock
            .is_some_and(|policy| redeal_left(policy.highest_redeal_limit()))
            || spec
                .deal_row
                .is_some_and(|row| redeal_left(Some(row.redeals)));
        let count = nodes.len();
        let mut reach = Self {
            game,
            spec,
            tables,
            loose_kinds: 0,
            open_kinds: vec![0; spec.zones.len()],
            coming_home: 0,
            at_hand: 0,
            twice_at_hand: 0,
            can_empty: vec![false; spec.zones.len()],
            can_collect: [false; 4],
            loose: vec![false; count],
            home: nodes.iter().map(|node| node.at_home).collect(),
            nodes,
            piles,
            held,
            homes_open,
            waste_open,
            any_unseen_open: false,
        };
        reach.spread();
        Some(reach)
    }

    /// Let every card go as soon as one that it waits for can.
    fn spread(&mut self) {
        loop {
            let mut changed = false;
            self.sum_up();
            for i in 0..self.nodes.len() {
                if !self.home[i] && self.goes_home(i) {
                    self.home[i] = true;
                    self.coming_home |= self.bit(i);
                    changed = true;
                }
                if !self.loose[i] && self.held != Some(i) && self.leaves(i) {
                    changed = true;
                    self.loose[i] = true;
                    self.loose_kinds |= self.bit(i);
                    // What lies on it left before it, or goes along.
                    let mut above = i;
                    while self.nodes[above].covered {
                        above += 1;
                        if self.held != Some(above) {
                            self.loose[above] = true;
                            self.loose_kinds |= self.bit(above);
                        }
                    }
                }
            }
            // Enough is known once a win is in reach.
            if !changed || (self.held.is_none() && self.may_win()) {
                return;
            }
        }
    }

    /// Note what the cards can do together, as far as it is known now.
    fn sum_up(&mut self) {
        for zone in 0..self.piles.len() {
            let (first, count) = self.piles[zone];
            self.can_empty[zone] = (first..first + count).all(|i| self.loose[i]);
        }
        self.any_unseen_open = (0..self.nodes.len()).any(|i| {
            let node = self.nodes[i];
            node.card.is_none() && self.is_open(i)
        });
        let mut of_suit = [0u16; 4];
        self.open_kinds.fill(0);
        for i in 0..self.nodes.len() {
            let node = self.nodes[i];
            let Some(card) = node.card else { continue };
            let bit = 1 << kind(card);
            if self.loose[i] {
                self.loose_kinds |= bit;
            }
            // A card can also go from one home to another.
            if self.home[i] && (!node.at_home || self.homes_open) {
                self.coming_home |= bit;
            }
            if self.is_at_hand(i) {
                if let Some(zone) = node.zone {
                    self.open_kinds[zone] |= bit;
                }
            }
            if !node.at_home && self.spec.collect.is_some() && self.can_lift(i) {
                of_suit[card.suit as usize] |= 1 << card.rank.value();
            }
        }
        if self.spec.course == Some(Course::BuildsOnCovered) {
            // Cards go on the last card of a pile even while others lie across it.
            for (zone, &(first, count)) in self.piles.iter().enumerate() {
                if count > 0 && self.spec.zones[zone].role == ZoneRole::Tableau {
                    self.open_kinds[zone] |= self.bit(first + count - 1);
                }
            }
        }
        if self.tables.pair.is_some() {
            (self.at_hand, self.twice_at_hand) = (0, 0);
            for i in 0..self.nodes.len() {
                let card = self.nodes[i].card;
                if let Some(card) = card.filter(|_| !self.is_gone(i) && self.is_at_hand(i)) {
                    let bit = 1 << kind(card);
                    self.twice_at_hand |= self.at_hand & bit;
                    self.at_hand |= bit;
                }
            }
        }
        if let Some(rule) = self.spec.collect {
            let any_suit = of_suit.iter().fold(0, |all, ranks| all | ranks);
            // Not worked out for runs of another length.
            let whole = usize::from(rule.len) == Rank::ALL.len();
            self.can_collect = of_suit.map(|ranks| {
                let ranks = match rule.link.suit {
                    SuitRule::Same => ranks,
                    _ => any_suit,
                };
                !whole || ranks.count_ones() == 13
            });
        }
    }

    /// The kind of the card, or nothing for an unseen one.
    fn bit(&self, i: usize) -> Kinds {
        self.nodes[i].card.map_or(0, |card| 1 << kind(card))
    }

    fn role(&self, i: usize) -> Option<ZoneRole> {
        self.nodes[i].zone.map(|zone| self.spec.zones[zone].role)
    }

    pub(super) fn card(&self, i: usize) -> Option<Card> {
        self.nodes[i].card
    }

    /// Whether the card has been removed or brought home already.
    pub(super) fn is_gone(&self, i: usize) -> bool {
        matches!(self.role(i), Some(ZoneRole::Discard | ZoneRole::Foundation))
    }

    /// Whether the card, by its place in all piles taken together, can go away.
    #[cfg(test)]
    pub(super) fn is_loose(&self, i: usize) -> bool {
        self.loose[i]
    }

    pub(super) fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the pile can be used: nothing lies across it any more.
    fn is_uncovered(&self, zone: usize) -> bool {
        if self.spec.zones[zone].stays_open && !self.game.is_covered(ZoneId(zone as u16)) {
            return true;
        }
        let covers = self.spec.zones[zone].blocked_by.iter();
        let all = covers.len();
        let stays = covers.filter(|blocker| !self.can_empty[blocker.index()]);
        if self.spec.zones[zone].freed_by_any {
            return stays.count() < all.max(1);
        }
        // The last pile on top may go down onto this one.
        stays.count() <= usize::from(self.spec.drops_down)
    }

    /// Whether the card can lie on top of its pile, for others to use.
    pub(super) fn is_open(&self, i: usize) -> bool {
        let node = self.nodes[i];
        let Some(zone) = node.zone else {
            return self.any_unseen_open;
        };
        match self.spec.zones[zone].role {
            ZoneRole::Stock => true,
            ZoneRole::Waste if self.waste_open => true,
            ZoneRole::Foundation if self.homes_open => true,
            _ => self.is_uncovered(zone) && (!node.covered || self.loose[i + 1]),
        }
    }

    /// Open where it lies, or already somewhere else.
    pub(super) fn is_at_hand(&self, i: usize) -> bool {
        self.is_open(i) || self.loose[i]
    }

    /// Whether the card can be picked up, alone or with the run that lies on it.
    fn can_lift(&self, i: usize) -> bool {
        if self.is_at_hand(i) {
            return true;
        }
        let node = self.nodes[i];
        let (Some(zone), Some(card), true) = (node.zone, node.card, node.covered) else {
            return false;
        };
        let Some(next) = self.nodes[i + 1].card else {
            return false;
        };
        let spec = &self.spec.zones[zone];
        let from_here = self
            .spec
            .rules
            .iter()
            .filter(|rule| rule.from == spec.role && moves_runs(rule.max_run))
            .map(|rule| spec.run_override.unwrap_or(rule.run));
        let collected = self
            .spec
            .collect
            .filter(|rule| rule.from == spec.role)
            .map(|rule| rule.link);
        let linked = from_here
            .chain(collected)
            .any(|link: Link| link.holds(next, card));
        node.face_up && linked && self.is_uncovered(zone) && self.can_lift(i + 1)
    }

    /// Whether a rule could take the card away from where it lies.
    fn leaves(&self, i: usize) -> bool {
        let node = self.nodes[i];
        let Some(role) = self.role(i) else {
            return self.any_unseen_open;
        };
        if role == ZoneRole::Stock || (role == ZoneRole::Foundation && self.homes_open) {
            return true;
        }
        if node.at_home {
            return false;
        }
        let Some(card) = node.card else {
            return self.is_open(i);
        };
        if !self.can_lift(i) {
            return false;
        }
        let supplies = self
            .spec
            .refill
            .is_some_and(|rule| rule.from == role || rule.fallback == Some(role))
            || node.zone.is_some_and(|zone| {
                let source =
                    |other: &ZoneSpec| other.refilled_by.iter().any(|from| from.index() == zone);
                self.spec.zones.iter().any(source)
            })
            // The next row drops it onto a column.
            || role == ZoneRole::Reserve
                && self.spec.first_of(ZoneRole::Stock).is_some_and(|stock| {
                    let row = self.spec.deal_row.map(|row| row.width);
                    matches!(row, Some(DealRowWidth::DropsOnto(_)))
                        && !self.game.zone(stock).is_empty()
                });
        self.home[i]
            || (role == ZoneRole::Waste && self.waste_open)
            || (supplies && self.is_open(i))
            || self.is_removed(i, card)
            || self.can_collect[card.suit as usize]
            || self.lands(i, card, role)
    }

    /// Whether the card finds a place outside the foundations.
    fn lands(&self, i: usize, card: Card, role: ZoneRole) -> bool {
        let rules = self.spec.rules.iter().enumerate();
        rules
            .filter(|(_, rule)| rule.from == role && rule.to != ZoneRole::Foundation)
            .any(|(number, rule)| {
                let zones = self.spec.zones.iter().enumerate();
                zones
                    .filter(|(index, zone)| {
                        zone.role == rule.to && Some(*index) != self.nodes[i].zone
                    })
                    .any(|(index, zone)| {
                        let accepts = zone.empty_override.unwrap_or(rule.empty);
                        let onto = &self.tables.all[self.tables.onto[number][index]];
                        let last = self.loose_kinds | self.open_kinds[index];
                        self.can_empty[index] && self.may_start(zone, accepts, card)
                            || zone.capacity != Some(1)
                                && zone.fixed_suit.is_none_or(|suit| suit == card.suit)
                                && onto[kind(card)] & last != 0
                    })
            })
    }

    /// Whether `card` may be the first one of an empty pile. Yes when unsure.
    fn may_start(&self, zone: &ZoneSpec, accepts: EmptyAccepts, card: Card) -> bool {
        let suit = zone.fixed_suit.is_none_or(|suit| suit == card.suit);
        suit && match accepts {
            EmptyAccepts::Rank(rank)
            | EmptyAccepts::RankInNewColour(rank)
            | EmptyAccepts::RankInNewSuit(rank) => card.rank == rank,
            EmptyAccepts::Card(first) => card == first,
            EmptyAccepts::EitherRank(rank, other) => card.rank == rank || card.rank == other,
            EmptyAccepts::InitialFoundationBase => {
                self.game.initial_foundation_base() == Some(card.rank)
            }
            EmptyAccepts::AllBut(ranks) => !ranks.contains(&card.rank),
            EmptyAccepts::None => false,
            EmptyAccepts::Any
            | EmptyAccepts::LastRankOf(_)
            | EmptyAccepts::RankFirst(_)
            | EmptyAccepts::AnyAfter(_)
            | EmptyAccepts::RankUntil(..)
            | EmptyAccepts::BaseUntilFull
            | EmptyAccepts::RunWithMates(_)
            | EmptyAccepts::FoundationBase
            | EmptyAccepts::SharedFoundationBase
            | EmptyAccepts::AfterInitialBase
            | EmptyAccepts::BelowFoundationBase => true,
        }
    }

    fn goes_home(&self, i: usize) -> bool {
        let Some(card) = self.nodes[i].card else {
            return false;
        };
        let (mut to_homes, mut runs) = (Vec::new(), false);
        for (number, rule) in self.spec.rules.iter().enumerate() {
            if rule.to == ZoneRole::Foundation && rule.from != ZoneRole::Foundation {
                to_homes.push((number, rule));
                runs |= moves_runs(rule.max_run);
            }
        }
        let is_home = |role| role == ZoneRole::Foundation;
        // Dealt or collected there, whatever lies there already.
        let sent = self.spec.deal_row.is_some_and(|row| is_home(row.to))
            || self.spec.refill.is_some_and(|rule| is_home(rule.to));
        if sent && self.role(i) != Some(ZoneRole::Tableau) {
            return true;
        }
        if self.can_lift(i)
            && (self.spec.collect.is_some_and(|rule| is_home(rule.to))
                && self.can_collect[card.suit as usize]
                || self.spec.pair.as_ref().is_some_and(|rule| is_home(rule.to))
                    && self.is_removed(i, card))
        {
            return true;
        }
        if to_homes.is_empty() || !(self.is_at_hand(i) || (runs && self.can_lift(i))) {
            return false;
        }
        if runs {
            return true;
        }
        let homes = self.spec.zones.iter().enumerate();
        homes
            .filter(|(_, zone)| is_home(zone.role))
            .any(|(index, zone)| {
                if zone.runs_only || zone.fixed_suit.is_some_and(|suit| suit != card.suit) {
                    return false;
                }
                if zone.foundation_indicator.is_some() {
                    return true;
                }
                let (first, count) = self.piles[index];
                // Only the last card of a home still waits for its next one.
                let waiting = if self.homes_open { count } else { count.min(1) };
                let there = (first + count - waiting..first + count)
                    .filter_map(|j| self.nodes[j].card)
                    .fold(0, |all, card| all | 1 << kind(card));
                to_homes.iter().any(|&(number, rule)| {
                    let (starts, before) = if zone.rank_groups.is_some() {
                        let ace = card.rank == Rank::Ace;
                        let same_rank = EVERY_SUIT << (card.rank.value() - 1);
                        let lower: Kinds = if ace { 0 } else { same_rank >> 1 };
                        (ace, same_rank | lower)
                    } else if let Some(ranks) = zone.ranks {
                        let before = ranks.windows(2).filter(|two| two[1] == card.rank);
                        let suit = card.suit;
                        let before = before.map(|two| 1 << kind(Card { rank: two[0], suit }));
                        (card.rank == ranks[0], before.fold(0, |all, one| all | one))
                    } else {
                        let accepts = zone.empty_override.unwrap_or(rule.empty);
                        let onto = self.tables.onto[number][index];
                        (
                            self.may_start(zone, accepts, card),
                            self.tables.all[onto][kind(card)],
                        )
                    };
                    (count == 0 || self.homes_open) && starts
                        || before & (there | self.coming_home) != 0
                })
            })
    }

    /// Whether the card can be removed, alone or with others.
    fn is_removed(&self, i: usize, card: Card) -> bool {
        let Some(rule) = &self.spec.pair else {
            return false;
        };
        if !self.is_at_hand(i) {
            return false;
        }
        let another = |kinds: Kinds| {
            let own = 1 << kind(card);
            kinds & (self.at_hand & !own | self.twice_at_hand & own) != 0
        };
        let alone = match rule.single {
            SingleRemoval::Never => false,
            SingleRemoval::Enclosed => true,
            SingleRemoval::Rank(rank) => card.rank == rank,
            SingleRemoval::From(rank) => card.rank.value() >= rank.value(),
            SingleRemoval::Dominated { ace_high } => {
                let suit = card.suit as usize * 13;
                let whole_suit: Kinds = 0x1fff << suit;
                let ace: Kinds = 1 << suit;
                let higher = whole_suit & !((2 << kind(card)) - 1);
                another(match (ace_high, card.rank) {
                    (true, Rank::Ace) => 0,
                    (true, _) => higher | ace,
                    (false, _) => higher,
                })
            }
        };
        alone
            || matches!(rule.matching, PairMatch::Group(_) | PairMatch::Stretch(_))
            || self
                .tables
                .pair
                .is_some_and(|pair| another(self.tables.all[pair][kind(card)]))
    }

    /// Whether the card can get to a pile of the role that wins the game.
    fn arrives(&self, i: usize, role: ZoneRole) -> bool {
        if role == ZoneRole::Foundation {
            return self.home[i];
        }
        if self.role(i) == Some(role) {
            return true;
        }
        let only_removed = self.spec.pair.as_ref().is_some_and(|rule| rule.to == role)
            && !self.spec.rules.iter().any(|rule| rule.to == role);
        match self.nodes[i].card {
            Some(card) if only_removed => self.is_removed(i, card),
            _ => self.loose[i],
        }
    }

    fn may_win(&self) -> bool {
        let mut known = (0..self.nodes.len()).filter(|&i| self.nodes[i].card.is_some());
        match self.spec.win {
            WinRule::AllCardsIn(role) => known.all(|i| self.arrives(i, role)),
            WinRule::CountIn { role, count } => {
                known.filter(|&i| self.arrives(i, role)).count() >= usize::from(count)
            }
            WinRule::ZonesEmpty(role) => self
                .spec
                .zones
                .iter()
                .enumerate()
                .all(|(index, zone)| zone.role != role || self.can_empty[index]),
            // Every card ends on the one before it, or first in a pile if it starts a run.
            WinRule::SortedColumns(link) => (0..self.nodes.len()).all(|i| {
                let node = self.nodes[i];
                let below = node.on_other.then(|| self.nodes[i - 1].card);
                self.loose[i]
                    || self.role(i) == Some(ZoneRole::Tableau)
                        && node.card.is_some_and(|card| match below {
                            None => card.rank == link.first_of_run(),
                            Some(other) => other.is_none_or(|other| link.holds(card, other)),
                        })
            }),
            _ => true,
        }
    }

    /// Whether the deal cannot be won while this card stays where it is.
    pub(super) fn must_leave(&self, i: usize) -> bool {
        let node = self.nodes[i];
        match self.spec.win {
            WinRule::AllCardsIn(role) => node.card.is_some() && self.role(i) != Some(role),
            WinRule::ZonesEmpty(role) => self.role(i) == Some(role),
            _ => false,
        }
    }
}

fn moves_runs(max: MaxRun) -> bool {
    !matches!(
        max,
        MaxRun::One | MaxRun::OneWithEmptyBuffers | MaxRun::OneWithZoneBuffers
    )
}
