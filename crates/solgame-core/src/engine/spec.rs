//! Declarative rule specs: the closed vocabulary the generic engine interprets.
//!
//! A [`GameSpec`] is plain data. Adding a game means building a new spec (and
//! fixtures); adding a predicate means extending the enums here with tests.

mod group_matching;

use std::fmt;

use super::hands::HandPoints;
use crate::{Card, Rank, Suit};

/// Stable string identity of a game, e.g. `klondike-draw3`. Never an enum discriminant.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GameId(String);

impl GameId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Everything needed to reproduce a deal: game, revisions that affect behaviour, seed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DealId {
    pub game: GameId,
    pub rules_revision: u16,
    pub shuffle_revision: u8,
    pub seed: u64,
}

/// Index of a zone within its spec. Zone order is fixed by the spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ZoneId(pub u16);

impl ZoneId {
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZoneRole {
    Stock,
    Waste,
    Tableau,
    Foundation,
    Reserve,
    Cell,
    Discard,
    Pyramid,
}

/// How a renderer should draw the zone's cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Pile,
    FanDown,
    FanRight,
    Row,
}

/// One marked card determines the next starting rank and caps its own home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoundationIndicator {
    pub source: ZoneId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneSpec {
    pub name: String,
    pub role: ZoneRole,
    pub layout: Layout,
    /// Position hint on a (column, row) grid; the renderer decides the metrics.
    pub grid: (u8, u8),
    /// If set, only cards of this suit may be placed here (fixed-suit foundations).
    pub fixed_suit: Option<Suit>,
    /// A target-specific rule for an unoccupied pile.
    pub empty_override: Option<EmptyAccepts>,
    /// A target-specific link for an occupied pile.
    pub onto_override: Option<Link>,
    /// Which cards of this pile move together, in place of the rule for its role.
    pub run_override: Option<Link>,
    /// A foundation takes this many copies of each rank, starting at Ace.
    pub rank_groups: Option<std::num::NonZeroU8>,
    /// The rank of every card that this foundation takes, in order and all in suit.
    pub ranks: Option<&'static [Rank]>,
    /// A column built up or down goes on the same way for as long as two of its cards lie.
    pub one_way: bool,
    pub foundation_indicator: Option<FoundationIndicator>,
    /// The player turns up a face-down card: the last one of a reserve, or any that
    /// comes to the end of a column. Until then every card may lie on that one.
    pub manual_last_reveal: bool,
    /// Most cards the zone can hold (a free cell holds one).
    pub capacity: Option<u8>,
    /// Zones that cover this one: its cards are playable only once all of them are empty.
    pub blocked_by: Vec<ZoneId>,
    /// One empty zone among `blocked_by` is enough to free this one.
    pub freed_by_any: bool,
    /// Once a card has left this full zone, `blocked_by` no longer matters.
    pub stays_open: bool,
    /// Its cards are locked until this many cards are on the foundations.
    pub leaves_after: Option<u8>,
    /// A pocket: a cell that takes cards only once this stock has run out. Or a
    /// foundation that waits until this stock or waste is empty, or this other
    /// foundation full.
    pub opens_after: Option<ZoneId>,
    /// Its hidden cards stay down until this foundation holds so many cards.
    pub sleeps_until: Option<(ZoneId, u8)>,
    /// A foundation that has been started takes no cards from some piles at first. Or a
    /// column never takes any from them.
    pub closed_to: Option<ClosedTo>,
    /// A foundation that can only be started once a column has been.
    pub starts_over: Option<StartsOver>,
    /// When it is empty, the pile takes a card at once from the first of these that
    /// has one.
    ///
    /// From a column it takes all open cards together.
    pub refilled_by: Vec<ZoneId>,
    /// A foundation that takes finished runs and never single cards. In a game with
    /// one of these, the others take no runs.
    pub runs_only: bool,
    /// The first card on this foundation has this colour.
    pub first_colour: Option<CardColour>,
    /// A cell that is gone once its first card has left it.
    pub vanishes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardColour {
    Red,
    Black,
}

impl CardColour {
    pub(crate) fn holds(self, card: Card) -> bool {
        (self == Self::Red) == card.suit.is_red()
    }
}

/// The column that a foundation belongs to, or the foundation it waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartsOver {
    pub column: ZoneId,
    /// The first card must have the suit of the first card in the column.
    pub in_suit: bool,
}

/// Piles that may not play to a foundation yet, or not to a column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedTo {
    pub piles: Vec<ZoneId>,
    pub until: ClosedUntil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosedUntil {
    /// For the whole first round.
    Redeal,
    /// In every round, while the stock holds cards.
    NoStock,
    /// Always, also while it is empty. A column can only be closed in this way.
    Never,
}

impl ZoneSpec {
    pub(crate) fn stock(grid: (u8, u8)) -> Self {
        Self::new("stock", ZoneRole::Stock, Layout::Pile, grid)
    }

    /// This many columns side by side under the top row.
    pub(crate) fn columns(count: u8) -> impl Iterator<Item = Self> {
        (0..count).map(|i| {
            Self::new(
                format!("tableau{}", i + 1),
                ZoneRole::Tableau,
                Layout::FanDown,
                (i, 1),
            )
        })
    }

    pub fn new(name: impl Into<String>, role: ZoneRole, layout: Layout, grid: (u8, u8)) -> Self {
        Self {
            name: name.into(),
            role,
            layout,
            grid,
            fixed_suit: None,
            empty_override: None,
            onto_override: None,
            run_override: None,
            rank_groups: None,
            ranks: None,
            one_way: false,
            foundation_indicator: None,
            manual_last_reveal: false,
            capacity: None,
            blocked_by: Vec::new(),
            freed_by_any: false,
            stays_open: false,
            vanishes: false,
            leaves_after: None,
            opens_after: None,
            sleeps_until: None,
            closed_to: None,
            starts_over: None,
            refilled_by: Vec::new(),
            runs_only: false,
            first_colour: None,
        }
    }
    pub fn blocked_by(mut self, zones: Vec<ZoneId>) -> Self {
        self.blocked_by = zones;
        self
    }
    /// Locked for as long as all of these hold cards.
    pub fn locked_by(mut self, zones: Vec<ZoneId>) -> Self {
        self.blocked_by = zones;
        self.freed_by_any = true;
        self
    }
    pub fn opens_after(mut self, stock: ZoneId) -> Self {
        self.opens_after = Some(stock);
        self
    }
    pub fn capacity(mut self, capacity: u8) -> Self {
        self.capacity = Some(capacity);
        self
    }
    pub fn foundation_indicator(mut self, source: ZoneId) -> Self {
        self.foundation_indicator = Some(FoundationIndicator { source });
        self
    }
    pub fn rank_groups(mut self, copies: std::num::NonZeroU8) -> Self {
        self.rank_groups = Some(copies);
        self
    }
    /// A foundation in suit that takes just these ranks, in this order.
    pub(crate) fn in_order(self, ranks: &'static [Rank]) -> Self {
        let mut home = self
            .capacity(ranks.len() as u8)
            .empty_override(EmptyAccepts::Rank(ranks[0]));
        home.ranks = Some(ranks);
        home
    }
    pub fn onto_override(mut self, link: Link) -> Self {
        self.onto_override = Some(link);
        self
    }
    pub fn empty_override(mut self, rule: EmptyAccepts) -> Self {
        self.empty_override = Some(rule);
        self
    }
    pub fn manual_last_reveal(mut self) -> Self {
        self.manual_last_reveal = true;
        self
    }
    pub fn fixed_suit(mut self, suit: Suit) -> Self {
        self.fixed_suit = Some(suit);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankAdvance {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
}

impl RankAdvance {
    pub(crate) const fn value(self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
            Self::Seven => 7,
            Self::Eight => 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankStep {
    /// The placed card is one rank below the card it lands on.
    Descending,
    /// The placed card is one rank above the card it lands on.
    Ascending,
    /// The ranks differ by exactly one; king and ace do not wrap.
    Adjacent,
    /// Adjacent ranks in either direction, including king and ace.
    AdjacentWrap,
    /// As `AdjacentWrap` in a deck without queens: jack and king are neighbours.
    AdjacentWithoutQueens,
    /// As `Descending`, and a king lies on an ace.
    DescendingWrap,
    /// Aces are high: a king lies on an ace, and an ace on nothing.
    DescendingAceHigh,
    /// As `Ascending`, and an ace lies on a king.
    AscendingWrap,
    /// As `Descending` in a deck without Twos to Sixes: an ace lies on a seven.
    DescendingShort,
    /// As `Ascending` in a deck without Twos to Sixes: a seven lies on an ace.
    AscendingShort,
    /// The placed card is two ranks below the card it lands on.
    DescendingByTwo,
    /// As `DescendingByTwo`, but an Ace lies only on an Ace. Where the suits have to be
    /// the same, Aces of one colour will do.
    DescendingByTwoAcesApart,
    /// Up in suit, and after the King the Ace of the next suit: clubs, spades, hearts,
    /// diamonds and clubs again.
    AscendingSuitAfterSuit,
    /// As `DescendingByTwo`, and a Queen lies on an Ace, a King on a Two.
    DescendingByTwoWrap,
    /// The ranks of the two cards make fourteen, such as a King on an Ace.
    MakesFourteen,
    /// The placed card is three ranks above the card it lands on.
    AscendingByThree,
    /// Advance by the declared number of ranks, wrapping after King.
    Advance(RankAdvance),
    /// Go back by the declared number of ranks, wrapping after Ace.
    Retreat(RankAdvance),
    /// As `Descending`, and this rank lies on an Ace to start over.
    DescendingRoundFrom(Rank),
    /// The placed card is of any lower rank.
    Lower,
    /// The ranks are equal, regardless of suit.
    Equal,
    /// The ranks are equal, or the suits are (Accordion's match).
    SameRankOrSuit,
    /// One rank down in the same suit, or the same rank in any suit. Cards move
    /// together only if they are all linked in the same one of these ways.
    SuitedOrEqual,
    /// One rank up in the same suit, one rank down in the other suit of the same
    /// colour, or the same rank in the other colour, round the corner in a deck
    /// without Twos to Sixes (Sticko).
    UpInSuitOrDownInColour,
    /// The ranks are equal, or the placed card is one rank below.
    EqualOrDescending,
    /// Down in one suit and round from Ace to King, by one rank in clubs, two in
    /// spades, three in hearts and four in diamonds.
    DescendingBySuit,
    Any,
    /// Nothing fits on an occupied pile, independently of its empty-slot rule.
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColourRule {
    Alternating,
    Same,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuitRule {
    Same,
    Different,
    /// The next suit in the circle hearts, clubs, diamonds, spades.
    Next,
    Any,
}

/// Relation between a card and the card it lies on (in a run, or at a destination).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub rank: RankStep,
    pub colour: ColourRule,
    pub suit: SuitRule,
}

/// Whether `low` comes just before `high` where a Seven follows the Ace.
fn short_step(low: u8, high: u8) -> bool {
    (low >= 7 && low + 1 == high) || (low == 1 && high == 7)
}

/// The same with the Ace also following the King, so that the ranks go round.
fn round_short_deck(low: u8, high: u8) -> bool {
    short_step(low, high) || (low == 13 && high == 1)
}

/// The place of a suit where clubs, spades, hearts and diamonds count from one to four.
fn in_turn(suit: Suit) -> u8 {
    match suit {
        Suit::Clubs => 1,
        Suit::Spades => 2,
        Suit::Hearts => 3,
        Suit::Diamonds => 4,
    }
}

impl Link {
    /// Whether `upper` may lie on `lower`.
    pub fn holds(self, upper: Card, lower: Card) -> bool {
        let (u, l) = (upper.rank.value(), lower.rank.value());
        let rank_ok = match self.rank {
            RankStep::Descending => u + 1 == l,
            RankStep::Ascending => u == l + 1,
            RankStep::Adjacent => u.abs_diff(l) == 1,
            RankStep::AdjacentWrap => matches!(u.abs_diff(l), 1 | 12),
            RankStep::AdjacentWithoutQueens => {
                // The place among the twelve ranks that are left.
                let place = |rank: u8| if rank == 13 { 11 } else { rank - 1 };
                u != 12 && l != 12 && matches!(place(u).abs_diff(place(l)), 1 | 11)
            }
            RankStep::UpInSuitOrDownInColour => {
                if upper.suit == lower.suit {
                    round_short_deck(l, u)
                } else if upper.suit.is_red() == lower.suit.is_red() {
                    round_short_deck(u, l)
                } else {
                    u == l
                }
            }
            RankStep::DescendingWrap => u + 1 == l || (u == 13 && l == 1),
            RankStep::DescendingAceHigh => (u > 1 && u + 1 == l) || (u == 13 && l == 1),
            RankStep::AscendingWrap => u == l + 1 || (u == 1 && l == 13),
            RankStep::DescendingShort => short_step(u, l),
            RankStep::AscendingShort => short_step(l, u),
            RankStep::DescendingByTwo => u + 2 == l,
            RankStep::DescendingByTwoAcesApart if u == 1 => {
                let alike = upper.suit.is_red() == lower.suit.is_red();
                return l == 1 && (self.suit != SuitRule::Same || alike);
            }
            RankStep::DescendingByTwoAcesApart => u + 2 == l,
            RankStep::AscendingSuitAfterSuit => {
                let next = in_turn(upper.suit) == in_turn(lower.suit) % 4 + 1;
                (u == l + 1 && upper.suit == lower.suit) || (u == 1 && l == 13 && next)
            }
            RankStep::AscendingByThree => u == l + 3,
            RankStep::MakesFourteen => u + l == 14,
            RankStep::DescendingByTwoWrap => u + 2 == l || u == l + 11,
            RankStep::Advance(step) => u == (l - 1 + step.value()) % 13 + 1,
            RankStep::Retreat(step) => l == (u - 1 + step.value()) % 13 + 1,
            RankStep::DescendingRoundFrom(first) => u + 1 == l || (l == 1 && u == first.value()),
            RankStep::Lower => u < l,
            RankStep::Equal => u == l,
            RankStep::SameRankOrSuit => u == l || upper.suit == lower.suit,
            RankStep::SuitedOrEqual => u == l || (u + 1 == l && upper.suit == lower.suit),
            RankStep::EqualOrDescending => u == l || u + 1 == l,
            RankStep::DescendingBySuit => {
                let step = in_turn(lower.suit);
                upper.suit == lower.suit && (u + step + 13 - l).is_multiple_of(13)
            }
            RankStep::Any => true,
            RankStep::Never => false,
        };
        let colour_ok = match self.colour {
            ColourRule::Alternating => upper.suit.is_red() != lower.suit.is_red(),
            ColourRule::Same => upper.suit.is_red() == lower.suit.is_red(),
            ColourRule::Any => true,
        };
        let suit_ok = match self.suit {
            SuitRule::Same => upper.suit == lower.suit,
            SuitRule::Different => upper.suit != lower.suit,
            SuitRule::Next => {
                let next = match lower.suit {
                    Suit::Hearts => Suit::Clubs,
                    Suit::Clubs => Suit::Diamonds,
                    Suit::Diamonds => Suit::Spades,
                    Suit::Spades => Suit::Hearts,
                };
                upper.suit == next
            }
            SuitRule::Any => true,
        };
        rank_ok && colour_ok && suit_ok
    }

    /// The rank at the bottom of a whole suit in this order.
    pub fn first_of_run(self) -> Rank {
        match self.rank {
            RankStep::Ascending | RankStep::AscendingWrap => Rank::Ace,
            _ => Rank::King,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyAccepts {
    Rank(Rank),
    /// Exactly this card.
    Card(Card),
    /// One of two ranks.
    EitherRank(Rank, Rank),
    /// The rank of the bottom card of the first foundation (Canfield's base card).
    FoundationBase,
    /// Choose any opening rank when all homes are empty, then share it across their suits.
    SharedFoundationBase,
    /// Keep the rank seeded into a home at the start, even if every home is later empty.
    InitialFoundationBase,
    /// The rank after the one that was seeded into a home at the start.
    AfterInitialBase,
    /// The rank just before the one the homes start on, going from Ace to King.
    /// Nothing while no home has been started.
    BelowFoundationBase,
    /// This rank, in a colour that no other pile of the same role starts with.
    RankInNewColour(Rank),
    /// This rank, in a suit that no other pile of the same role starts with.
    RankInNewSuit(Rank),
    /// The rank on which this home ends once it holds all thirteen ranks. The home
    /// starts with a card from the deal and builds by [`RankStep::Advance`].
    LastRankOf(ZoneId),
    /// This rank, until every card of it is at the bottom of a pile of the same
    /// role. From then on any card.
    RankFirst(Rank),
    /// Any card except of these ranks.
    AllBut(&'static [Rank]),
    /// Any card that makes a run of this many neighbouring ranks possible together
    /// with the cards in the other piles of the role, in any order. King and Ace are
    /// neighbours.
    RunWithMates(u8),
    /// Any card, once all piles of this role are empty.
    AnyAfter(ZoneRole),
    /// This rank, and once all piles of this role are empty any card.
    RankUntil(Rank, ZoneRole),
    /// The rank that the first foundation starts on, and any card once that one is full.
    BaseUntilFull,
    Any,
    None,
}

/// The cards an empty pile takes: any that match every part given here. A colour
/// that [`EmptyAccepts::RankInNewColour`] asks for is not part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vacancy {
    pub rank: Option<Rank>,
    /// A second rank that will do as well as `rank`.
    pub or: Option<Rank>,
    pub suit: Option<Suit>,
    pub colour: Option<CardColour>,
    /// Ranks it does not take.
    pub not: &'static [Rank],
}

impl Vacancy {
    pub fn accepts(self, card: Card) -> bool {
        (self.rank.is_none_or(|rank| rank == card.rank) || self.or == Some(card.rank))
            && self.suit.is_none_or(|suit| suit == card.suit)
            && self.colour.is_none_or(|colour| colour.holds(card))
            && !self.not.contains(&card.rank)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaxRun {
    One,
    /// Ordinary moves are singles; an explicit compound move may certify a run using empty tableau
    /// buffers and room in the cells.
    OneWithEmptyBuffers,
    /// Ordinary singles; only zones that explicitly accept any card when empty may buffer.
    OneWithZoneBuffers,
    Unlimited,
    /// Unlimited ordinary runs, with an explicit shortcut using empty tableau buffers and room in the cells.
    UnlimitedWithEmptyBuffers,
    /// Unlimited ordinary runs, but an empty destination takes one card at a time.
    OneToEmpty,
    /// (empty cells + 1) << (other empty zones of the destination's role).
    FreeCells,
    /// Number of empty cells plus one; vacant columns provide no capacity.
    FreeCellsOnly,
    /// The whole pile moves at once, matched by its top card (Accordion).
    WholePile,
    /// All cards of the pile at once, as one run matched by its first card.
    WholeRun,
    /// The last card alone, or as `WholeRun`.
    OneOrWholeRun,
    /// As `WholeRun`, but never a single card.
    WholeRunOfSeveral,
}

/// Moves from any zone of role `from` to any zone of role `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveRule {
    pub from: ZoneRole,
    pub to: ZoneRole,
    pub max_run: MaxRun,
    /// Validity of a moved run of more than one card (each card on the one before).
    pub run: Link,
    /// Relation of the run's first card to the destination's top card.
    pub onto: Link,
    pub empty: EmptyAccepts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redeals {
    Unlimited,
    Limited(u8),
    /// Every pass turns one card fewer at a time than the pass before, and the
    /// pass that turns single cards is the last.
    OneFewerEachPass,
    /// Every pass turns one card more at a time than the pass before, up to twelve,
    /// and then one fewer. A turn that empties the stock goes on with the next pass.
    /// There are ten redeals, and one more for each full suit on the foundations,
    /// up to seventeen (Matriarchy).
    OneMoreEachPass,
}

/// Stock-to-waste policy. Drawing from an empty stock recycles the waste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StockPolicy {
    /// Cards turned at a time in the first pass.
    pub draw: u8,
    pub redeals: Redeals,
}

impl StockPolicy {
    pub(super) const MOST_EARNED: u8 = 17;

    /// How often the waste can be turned over; `None` when there is no limit. A game
    /// can earn more: see [`RuleGame::redeal_limit`](super::RuleGame::redeal_limit).
    pub fn redeal_limit(&self) -> Option<u8> {
        match self.redeals {
            Redeals::Unlimited => None,
            Redeals::Limited(limit) => Some(limit),
            Redeals::OneFewerEachPass => Some(self.draw.saturating_sub(1)),
            Redeals::OneMoreEachPass => Some(10),
        }
    }

    /// The limit with every redeal that can still be earned.
    pub fn highest_redeal_limit(&self) -> Option<u8> {
        match self.redeals {
            Redeals::OneMoreEachPass => Some(Self::MOST_EARNED),
            _ => self.redeal_limit(),
        }
    }

    /// Cards turned at a time after this many redeals.
    pub fn draw_after(&self, redeals: u8) -> u8 {
        match self.redeals {
            Redeals::OneFewerEachPass => self.draw.saturating_sub(redeals).max(1),
            Redeals::OneMoreEachPass => 12 - redeals.abs_diff(12 - self.draw).min(11),
            _ => self.draw,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DealStep {
    /// Zone `i` of the role gets `i + 1` cards, dealt row by row, last one face up.
    Staircase(ZoneRole),
    /// Same staircase order, with every dealt card face up.
    OpenStaircase(ZoneRole),
    /// One card to each zone of the role, in zone order.
    OneEach { role: ZoneRole, face_up: bool },
    /// Fill each zone with a complete batch before dealing to the next zone.
    BatchEach {
        role: ZoneRole,
        count: u8,
        face_up: bool,
    },
    /// Fill the tableau in contiguous open fans. When blocked, return only the
    /// tableau cards to a seeded shuffle and deal the same batch size again.
    ShuffledFans {
        batch: u8,
        redeals: u8,
        one_buried_draw: bool,
    },
    /// Deal open fans; later repartition their top-first stream without a shuffle.
    /// Without `top_first` each fan is gathered from its bottom card up instead.
    OrderedFans { batch: u8, top_first: bool },
    /// One standard deck, eight open columns of six with distinct ranks in
    /// each column. Conflicting cards rotate; a full rotation has a bounded repair.
    RankDistinctColumns { role: ZoneRole, height: u8 },
    /// One open card to each zone of the role that is not in the `vacant` column, as
    /// long as there are cards.
    Slots { role: ZoneRole, vacant: Option<u8> },
    /// Draw across the columns by row, exposing the final cards of each pile.
    Heights {
        role: ZoneRole,
        heights: Vec<u8>,
        face_up_tail: u8,
    },
    /// Row-wise opening with independently configured height and open tail per zone.
    OpenTails {
        role: ZoneRole,
        columns: Vec<(u8, u8)>,
    },
    /// Deck order, one card at a time to each zone of the role in turn, until the deck is empty.
    RoundRobin { role: ZoneRole, face_up: bool },
    /// Deal remaining cards to open columns, promoting each current next rank into its suited home.
    RoundRobinWithFoundationPromotions { role: ZoneRole },
    /// Deal the first matching card to the first empty zone of the role without reordering any other cards.
    SpecificCard {
        role: ZoneRole,
        card: Card,
        face_up: bool,
    },
    /// One open card to each zone of the role, at least one of them of a listed
    /// rank: if chance gives none, the next such card in the deck takes the place
    /// of the first card dealt.
    OneEachWithRank { role: ZoneRole, ranks: Vec<Rank> },
    /// `count` open cards to the first zone of the role, in between sending every
    /// card of `rank` that turns up to an empty zone of `home`. If none does, the
    /// next one in the deck goes there.
    PileWithRankHome {
        role: ZoneRole,
        count: u8,
        rank: Rank,
        home: ZoneRole,
    },
    /// One matching open card of each listed rank to successive zones of the role, from the first.
    /// The rest of the shuffled deck keeps its order.
    RanksToPiles { role: ZoneRole, ranks: Vec<Rank> },
    /// So many cards of other ranks to the last zone of the role, and all cards of
    /// `rank` on top of them, face down.
    RankOverOthers {
        role: ZoneRole,
        rank: Rank,
        others: u8,
    },
    /// Put this card on top of the deck or under it, so that it is dealt first or last.
    CardToDeckEnd { card: Card, first: bool },
    /// Deal one card of this rank to each fixed-suit zone of the role.
    RankToSuitPiles { role: ZoneRole, rank: Rank },
    /// Put the sole remaining card into its fixed-suit target pile.
    LastCardToSuitPile { role: ZoneRole },
    /// Deal the next card straight into the target of its suit.
    FirstCardToSuitPile { role: ZoneRole },
    /// Leave the next card in the deck and send the others of its rank to their homes.
    MatesOfNextCardToSuitPiles { role: ZoneRole },
    /// The first card of each suit in the deck, whatever its rank, to successive
    /// zones of the role.
    FirstOfEachSuit { role: ZoneRole },
    /// Deal one card of each suit at the specified rank, without fixing target suits.
    RankToUnsuitedPiles { role: ZoneRole, rank: Rank },
    /// Distribute a standard deck by suit into the first four zones of this role.
    OpenBySuit { role: ZoneRole },
    /// Seed the first zone with a red card of this rank and the second with a black card.
    RankToColourPiles { role: ZoneRole, rank: Rank },
    /// Move matching cards to the bottom of every already-dealt pile of the role,
    /// preserving order among matches and among all other cards.
    StableRankFirst { role: ZoneRole, rank: Rank },
    /// In every dealt pile of the role that holds more than two cards of this rank,
    /// swap all but the lowest and the highest of them for cards of other ranks from
    /// the pile `with`, its top card first.
    SwapMiddleOfRank {
        role: ZoneRole,
        rank: Rank,
        with: ZoneRole,
    },
    /// `rows` open cards to each zone of the role, one row at a time. A card that
    /// fits a foundation goes there instead.
    RowsSendingHome {
        role: ZoneRole,
        rows: u8,
        sent: SentHome,
    },
    /// `rows` open cards to each zone of the role, one row at a time. A card of `rank`
    /// starts a foundation instead, and its zone gets the next card.
    RowsWithoutRank {
        role: ZoneRole,
        rows: u8,
        rank: Rank,
    },
    /// The packs are not mixed: all cards of one are dealt before the next pack.
    PackByPack,
    /// The whole deck in open piles of `size` cards, one pile after the other. A card
    /// of `rank` goes to a foundation instead, which leaves its pile short.
    PilesWithoutRank {
        role: ZoneRole,
        size: u8,
        rank: Rank,
    },
    /// The remaining cards, open, to the zones of the role by rank, from `first` on.
    RestByRank { role: ZoneRole, first: Rank },
    /// The whole deck in open cards, pile by pile. Each card of `rank` ends its pile,
    /// or with `homes` goes to the next empty foundation and the next pile begins
    /// under it. Then a card up to `homes` that fits a foundation goes there too. A
    /// card of `rank` is brought to the end of the deal, or with `homes` to its start.
    PilesByRank {
        role: ZoneRole,
        rank: Rank,
        homes: Option<Rank>,
    },
    /// The whole deck in open cards, pile by pile. Each card of `rank` begins the next
    /// pile, and each of `home` goes to an empty foundation of its suit. With `first` a card
    /// of `rank` is brought to the start of the deal.
    PilesFromRank {
        role: ZoneRole,
        rank: Rank,
        home: Option<Rank>,
        first: bool,
    },
    /// Open cards to the thirteen zones of the role in turn, until the deck is empty.
    /// A card dealt to the zone of its rank, a Jack, a Queen and a King each put one
    /// more card in the first stock, an Ace and a full round two.
    PacksByRank { role: ZoneRole },
    /// All remaining cards, in deck order, to the first zone of the role.
    Rest { role: ZoneRole, face_up: bool },
}

/// Number of target zones reached by one stock row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealRowWidth {
    Full,
    AllowFinalPartial,
    /// Deal to occupied target zones, or only the first target if all are empty.
    OccupiedOnly,
    /// Deal to the empty target zones, or to all of them if none is empty.
    EmptyFirst,
    /// Deal one card, always to the first target zone.
    FirstOnly,
    /// Deal to every target zone except those that end in an open run down from a
    /// King, each card linked like this to the one below.
    SkipKingRuns(Link),
    /// Send a final short row to distinct empty zones instead of the usual piles.
    DivertFinalPartial {
        to: ZoneRole,
    },
    /// The target zones stand in rows this long. Deal to the gaps in the rows that are
    /// in use, or start the next row if there are none. A refill also stays in them.
    GapsThenRow(u8),
    /// While a redeal is left, one hidden card goes to the first reserve before the
    /// row and one to the last reserve after it. They are turned up when the stock
    /// runs out.
    BetweenReserves,
    /// Deal one card to the last target zone in use, or to the next one if it is of
    /// this rank.
    NextAtRank(Rank),
    /// Deal to every target zone, but to one fewer after each redeal.
    OneFewerEachPass,
    /// Once the stock holds only one card for each zone of this role, deal it to
    /// those instead (Algerian Patience).
    LastRowTo(ZoneRole),
    /// First each target zone's cards go to the zone of this role with the same number
    /// (Trapdoor).
    DropsOnto(ZoneRole),
    /// A card of this rank starts a foundation, and its column gets the next card.
    RankSentHome(Rank),
    /// Deal one card, under the target zone of its rank. Every card of that zone can
    /// be played until the next one is dealt.
    UnderItsRank,
    /// All but the last card that a pile gets lie face down (Wave).
    LastOneOpen,
}

impl DealRowWidth {
    pub(crate) fn count(self, stock: usize, columns: usize) -> Option<usize> {
        if stock == 0 || columns == 0 {
            return None;
        }
        match self {
            Self::Full | Self::DivertFinalPartial { .. } if stock < columns => None,
            _ => Some(stock.min(columns)),
        }
    }
}

/// Deal a face-up stock row in target zone order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DealRowRule {
    pub to: ZoneRole,
    /// Refuse an ordinary row while any of its target zones is empty. In a
    /// [`Gallery`], while any pile of the gallery is.
    pub require_no_empty: bool,
    pub width: DealRowWidth,
    /// How many cards each zone gets before the next one's turn.
    pub per_pile: u8,
    /// How often the wastes can be turned over into a new stock.
    pub redeals: u8,
}

/// Move a finished run (`len` cards, each `link`-ed on the one below, all face up)
/// from the top of a zone of role `from` to the first zone of role `to` that is empty
/// or that its capacity leaves enough room in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectRule {
    pub from: ZoneRole,
    pub to: ZoneRole,
    pub len: u8,
    pub link: Link,
    /// The run lies side by side, as the top cards of all zones of role `from`.
    pub across: bool,
}

/// Removal from open pile tops, either by matching a pair or playing a single.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairRule {
    pub matching: PairMatch,
    pub reach: PairReach,
    pub single: SingleRemoval,
    pub from: Vec<ZoneRole>,
    pub to: ZoneRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairMatch {
    Never,
    Sum(u8),
    /// Ranks that add up to either total.
    EitherSum(u8, u8),
    /// Ranks that add up to the total, or two equal ranks from this one up.
    SumOrHighPair {
        sum: u8,
        from: Rank,
    },
    /// Ranks that add up to eleven, two Jacks, or a Queen and a King.
    ElevenOrCourt,
    EqualRank,
    /// Equal ranks from Ace up to this one.
    EqualUpTo(Rank),
    /// Equal ranks and both red or both black.
    RankAndColour,
    /// Equal ranks, one red and one black.
    RankOtherColour,
    /// Equal ranks and suits, from different decks.
    SameCard,
    /// Equal ranks or neighbours. Ace and King are not neighbours.
    Near,
    /// Neighbours only; King and Ace are neighbours if it goes `round`.
    Next {
        round: bool,
    },
    SameSuit,
    SameSuitNonAce,
    /// A King and a Queen, or a Jack and an Ace, of one suit. They go to the
    /// foundation of their suit: the first two to one that holds only two cards, the
    /// other two to the one with more room, the Jack on top.
    CourtInSuit,
    RankOrSuit,
    /// Two cards stand for all cards of a row from the one to the other, which leave
    /// together. Needs [`PairReach::InRow`].
    Stretch(StretchRule),
    /// Multi-selection only: the Pair action is not accepted.
    Group(GroupRule),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StretchRule {
    /// Two cards that lie between two others of the same rank or suit.
    Enclosed,
    /// Two to `most` cards that add up to a multiple of `unit`, at most `times` it.
    Total {
        unit: u8,
        times: u8,
        most: u8,
        /// Jacks, Queens and Kings count as ten.
        court_as_ten: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupRule {
    pub total: u8,
    pub highest_numeric: Rank,
    pub numeric_min: u8,
    pub numeric_max: u8,
    /// The number cards differ in rank, and one card above `highest_numeric`
    /// goes with them without counting towards the total.
    pub with_court: bool,
    pub special: SpecialGroup,
    /// Whether every group must be of one suit.
    pub one_suit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialGroup {
    Never,
    /// Exactly one card of each of these ranks.
    OneOfEach(&'static [Rank]),
    /// Exactly four cards of one rank, at or above the given rank.
    SameRankFour(Rank),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairReach {
    /// The cards lie face down and are turned up one at a time.
    FromMemory,
    Any,
    RowOrColumn,
    /// So many places from each other in a row that closes up.
    Apart(&'static [u8]),
    /// Anywhere in the same row, as [`PairMatch::Stretch`] says.
    InRow,
    /// The two grid points share an edge or (when enabled) a corner.
    Neighbors {
        diagonal: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleRemoval {
    Never,
    Rank(Rank),
    /// This rank and every higher one.
    From(Rank),
    /// A card of a row between two others of the same rank or suit.
    Enclosed,
    /// Another eligible pile has a higher exposed card of the same suit.
    Dominated {
        ace_high: bool,
    },
}

impl PairRule {
    /// A discard is an explicit choice, since the card may have another use.
    pub fn requires_discard_target(&self) -> bool {
        matches!(self.single, SingleRemoval::Dominated { .. })
    }
}

/// Consolidate single-card slots in spec order, then deal into the trailing
/// holes from stock, at the profile’s declared time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactionRule {
    pub to: ZoneRole,
    pub trigger: CompactionTrigger,
    pub order: CompactionOrder,
}

/// How the gaps are filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactionOrder {
    /// The cards slide forward in reading order, and new ones fill the end.
    CloseUp,
    /// The cards slide up in their columns, this many to a row, and new ones fill
    /// the gaps below.
    Upwards { columns: u8 },
    /// New cards fill the gaps. Once the stock is empty the cards slide forward.
    GapsFirst,
    /// New cards fill the gaps, and no other card moves.
    GapsOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactionTrigger {
    ManualFill,
    AfterRemoval,
}

/// After every move, an empty zone of role `to` takes the top `count` cards of the
/// fullest zone of role `from`, face up, or as many as it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefillRule {
    pub count: u8,
    pub from: ZoneRole,
    pub to: ZoneRole,
    /// Optional supply used only after all preferred source piles are empty.
    pub fallback: Option<ZoneRole>,
}

/// Moves between zones of one role reach only the first, third, ... nonempty zone
/// to the left, so the row closes up as piles empty (Accordion).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    pub role: ZoneRole,
    /// Distances in nonempty zones, e.g. `[1, 3]`.
    pub offsets: Vec<u8>,
}

/// Clock-style play: the only legal move takes the top card of the active zone,
/// turns it face up and slips it under the zone of its rank (zone `rank - 1` of
/// the role, so the last zone is the kings). That zone becomes active; the first
/// active zone is the last of the role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockRule {
    pub role: ZoneRole,
}

/// The player may gather the columns, from left to right and each from its bottom
/// card up, and deal the cards out again in that order, face up. Whatever the
/// columns and cells do not take becomes the stock. Allowed once the stock is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatherRule {
    /// How often, or [`GatherRule::NO_LIMIT`].
    pub redeals: u8,
    /// How many cards each column gets.
    pub heights: Vec<u8>,
    pub order: GatherOrder,
    /// Cards in cells are gathered first, and every cell gets one card last.
    pub cells: bool,
    /// Shuffle what was gathered. Without this the order is kept.
    pub shuffled: bool,
    /// Gather the stock too, so that a redeal need not wait until it is empty.
    pub with_stock: bool,
    pub faces: GatherFaces,
    /// Cards of this rank go to the bottom of the column they were dealt to.
    pub first: Option<Rank>,
}

impl GatherRule {
    pub const NO_LIMIT: u8 = u8::MAX;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GatherFaces {
    Open,
    /// Only the last card of each column is dealt face up.
    LastOpen,
    /// The last card of every whole row is face up, the row below it face down, and
    /// so on in turn. So is what a last short row holds.
    Alternating,
    /// Each column first gets this many of its cards face down, row by row, and
    /// then the others face up. A column that runs short turns up its last card.
    Under(Vec<u8>),
}

/// How often the player may turn all columns, and which way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rotation {
    pub times: u8,
    /// The card that changes places.
    pub moves: Turned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turned {
    /// Every bottom card comes to the top.
    BottomToTop,
    /// Every top card goes to the bottom.
    TopToBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatherOrder {
    /// One card to each column in turn.
    Rows,
    /// As `Rows`, with the columns picked up from right to left.
    RowsFromRight,
    /// As `RowsFromRight`, with each column picked up from its top card down.
    RowsFromTop,
    /// One whole column after the other.
    Columns,
    /// Only one column is picked up: the last one the first time, the one before it the
    /// next time, and so on. Its cards are dealt from the bottom up, one to each column,
    /// starting at its own place and going on from the first column after the last.
    OneColumn,
    /// As `OneColumn`, beginning with the first column.
    OneColumnFromLeft,
    /// The columns go under what is left of the stock. Then the card on the waste and
    /// the next ones are dealt, one to each column, and one more to the waste.
    UnderStock,
}

/// Foundations that hold one suit each and look at each other for the ranks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeOrder {
    /// Any rank that already lies on the foundation before it (Osmosis). The
    /// first foundation takes its suit in any order.
    AsBefore,
    /// All foundations get their ranks in the same order: the fullest one sets
    /// it for the others.
    AllAlike,
    /// All foundations are built up, or all down. The first card that is placed on
    /// another one decides which.
    OneWay,
    /// All foundations hold one rank each and get their suits in the same order. The
    /// fullest one sets it for the others.
    SuitsAlike,
    /// They stand in columns of four and are started from the top down, one column
    /// after the other. A card starts the next one if its suit is that of the
    /// foundation to the left (new, in the first column), no open reserve card of its
    /// suit is lower, and no foundation waits for it (Moojub).
    ColumnByColumn,
    /// Each foundation is started after the one before it.
    LeftToRight,
}

/// Turns that go their own way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Course {
    /// The ranks are called in order, from Ace to King and round again, one for each
    /// card that is turned. A card goes home only if it is of the rank called for it.
    /// The game ends when two rounds of the stock in a row bring no such card.
    Calls,
    /// A card of the grid takes the place of a neighbour, not at a corner. That one
    /// goes to a foundation that takes it, or else to an empty reserve.
    Captures,
    /// The card drawn to the waste has to be played before anything else. Then the
    /// cells are filled from the stock. An empty stock is made from the discards,
    /// shuffled.
    ForcedCard,
    /// A card from the stock takes the place of each card played from a column.
    Replaces,
    /// Gaps are filled at once, until the player puts a drawn card on a column. From
    /// then on twenty drawn cards at a time have to go to the columns before the
    /// columns may play again, unless the stock runs out (Sly Fox).
    Twenties,
    /// The stock first brings every column up to three cards. Only when none is
    /// shorter does it turn a card for the waste (Big Ben).
    TopsUp,
    /// A card leaves the columns for a foundation only while a cell is empty. After
    /// three draws in a row with an empty cell, every cell has to be filled before the
    /// next one (Step-Up).
    StepsUp,
    /// The reserves are filled only when all of them are empty (Amphibian).
    HandByHand,
    /// Only the card on the table that equals the top card of the waste may move. It
    /// changes places with a card in its row or column, and the stock turns its next card
    /// (Pas de Deux).
    Exchanges,
    /// While a cell holds a card, nothing is drawn and no gap is filled (The Lucky
    /// Number).
    SetFirst,
    /// When the stock runs out, as many cards from the bottom of the waste as lie on
    /// the reserve make the new one (King's Way).
    BuysBack,
    /// The next card of the stock lies open in the cell. Only that one can be played,
    /// and a draw puts it on the waste (Twilight Zone).
    OpenCard,
    /// Once only hidden cards are left in a column, they are dealt open, one to each of
    /// the others. The stock deals the column again (Bebop).
    Scatters,
    /// Before each row, the cards left on the wastes are set aside on the discards.
    /// These come back once, one at a time to the first waste. Nothing is dealt before
    /// a foundation has been started (Double Fives).
    SetsAside,
    /// The first round goes to the first waste. In the last one the stock keeps every
    /// waste filled instead (Octave).
    OpensWastes,
    /// Once every column holds a card and their top cards add up to 91, those all leave
    /// (Ninety-One).
    Totals,
    /// The first card of a column can go home just like the last one (Labyrinth).
    BothEnds,
    /// Cards can be put on a covered column too, and on a covered place that is empty
    /// (Princess Patience).
    BuildsOnCovered,
    /// Diamonds go straight home. No column takes one, and no card is put on one
    /// (Diamond Mine).
    DiamondsHome,
    /// Jokers stand for nothing. They only go to the cells, and no card is put on one
    /// (Obstruction).
    JokersBlock,
    /// Any card goes on a joker, and a joker on any card (Wildcards, Thieves).
    JokersMatchAll,
    /// No foundation takes a card, and no card goes from one column to another, before
    /// the stock and the waste are empty (Zodiac).
    StockFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinRule {
    /// Every zone of this role is empty.
    ZonesEmpty(ZoneRole),
    /// Every card is in a zone of this role.
    AllCardsIn(ZoneRole),
    /// Exactly this many cards are in zones of the given role.
    CountIn { role: ZoneRole, count: u16 },
    /// Every card is face up.
    AllFaceUp,
    /// This many cards are in the role, and every card in the tableau is of the rank
    /// that its zone takes when empty.
    RestInPlace { role: ZoneRole, count: u16 },
    /// Every red card is in the first half of the zones of this role, and every black
    /// one in the second half.
    ColoursApart(ZoneRole),
    /// Exactly this many zones of the role hold cards (all of them), with none left in
    /// the stock or on the waste.
    PilesLeft { role: ZoneRole, count: u8 },
    /// Every tableau zone is empty or holds one run of thirteen, from King down to
    /// Ace or for an ascending link from Ace up to King, linked like this, and nothing
    /// lies anywhere else. If the Ace follows the King, a run holds two such rounds.
    SortedColumns(Link),
    /// Every tableau zone is empty or holds the four cards of one rank.
    FoursInColumns,
    /// Every card is on a foundation or in a tableau zone that starts with the rank it
    /// takes when empty. Such a zone keeps its cards.
    Gallery(Gallery),
    /// Every tableau zone holds the [`EmptyAccepts::Card`] that it is for.
    InPlace,
    /// Every hand has its cards and they earn this many points together.
    HandPoints(u16),
    /// Every suit lies in order on a grid of single cards.
    SuitedGapRows(GapGrid),
}

/// Rows of piles that each start with a rank of their own, dealt with any cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gallery {
    /// A pile that starts with another rank is built on too.
    pub builds_anywhere: bool,
    pub trades: Trades,
}

/// When two piles that start with the wrong ranks may change places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trades {
    Never,
    /// If both come to the right place.
    BothRight,
    /// If one of them does.
    OneRight,
}

/// Single cards on a grid that move into its gaps, until every suit lies in order.
/// The tableau comes first, row by row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GapGrid {
    pub columns: u8,
    pub rows: u8,
    /// The ranks that a finished row goes from and to.
    pub ranks: (Rank, Rank),
    /// These four cards are set aside after the deal, which makes the gaps.
    pub aside: Option<Rank>,
    /// The first card of each suit goes to the left edge after the deal. A card that
    /// lies there takes its place.
    pub firsts_left: bool,
    pub fit: GapFit,
    /// The rows follow each other round in a ring, and a suit may start anywhere.
    pub ring: bool,
    pub redeals: u8,
}

/// Which card goes into a gap. At the left edge only the first of a suit does, unless
/// the grid is a ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapFit {
    /// The next card in suit after the one on the left.
    After,
    /// Also the one in suit before the card on the right.
    AfterOrBefore,
    /// Any card one rank above the one on the left.
    AfterAnySuit,
    /// Any higher card of the suit of the one on the left.
    Higher,
}

impl GapGrid {
    pub fn slots(&self) -> usize {
        usize::from(self.columns) * usize::from(self.rows)
    }
}

/// The tableau is a square of cards that earn points as hands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandRule {
    pub points: HandPoints,
    /// Cards in each row.
    pub size: u8,
    /// The columns of the square count as well as its rows.
    pub columns: bool,
    /// Two cards of the square may change places.
    pub swaps: bool,
    /// Instead of a square, so many rounds of cribbage: the player gives two of six
    /// cards to the crib in the cells, and then both the hand and the crib count.
    pub rounds: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSpec {
    pub id: GameId,
    pub title: String,
    /// Bumped whenever a rule change alters behaviour; old specs stay loadable.
    pub rules_revision: u16,
    /// Bumped whenever the shuffle changes.
    pub shuffle_revision: u8,
    pub decks: u8,
    /// Replaces the standard four-suit deck: one A-to-K run per entry, in order.
    pub run_suits: Option<Vec<Suit>>,
    pub zones: Vec<ZoneSpec>,
    pub deal: Vec<DealStep>,
    pub rules: Vec<MoveRule>,
    pub stock: Option<StockPolicy>,
    pub deal_row: Option<DealRowRule>,
    pub collect: Option<CollectRule>,
    pub pair: Option<PairRule>,
    pub compaction: Option<CompactionRule>,
    /// Fill emptied zones automatically from a reserve.
    pub refill: Option<RefillRule>,
    /// Restrict which same-role zones a move may reach.
    pub reach: Option<Reach>,
    /// Clock-style forced play.
    pub clock: Option<ClockRule>,
    /// Gather the columns and deal them again without a shuffle.
    pub gather: Option<GatherRule>,
    /// Turning all columns by one card (Crescent). Counts as a redeal.
    pub rotations: Option<Rotation>,
    /// How many jokers are shuffled in with the deck, red and black in turn. In a
    /// column a joker stands for any card that fits there.
    pub jokers: u8,
    /// Ranks the deck does not have, lowest first.
    pub left_out: Vec<Rank>,
    /// Once in the game a covered open card of a column may move to the top of
    /// that same column.
    pub raise_buried: bool,
    /// How the cards in the other foundations decide what one of them takes.
    pub home_order: Option<HomeOrder>,
    pub course: Option<Course>,
    /// Every open card of a reserve can be played to a foundation, not just the last.
    pub loose_reserves: bool,
    /// Cards from the columns and the waste go onto columns only while the stock is empty.
    pub builds_last: bool,
    /// Sides of the table, which may share zones at the corners. No card may be
    /// played from a side that the last played card also came from.
    pub sides: Vec<Vec<ZoneId>>,
    /// The most open cards in a row that may follow each other at the end of a column.
    pub longest_run: Option<u8>,
    /// The game starts with a card from a pile of this role to a foundation. Nothing
    /// else may be done before.
    pub opens_from: Option<ZoneRole>,
    /// A card of this rank at the bottom of a column stays there. A column that holds
    /// nothing else takes any card.
    pub heads: Option<Rank>,
    /// While a column is empty, the first reserve with cards turns up its top card.
    /// It stays hidden until then.
    pub wakes_reserves: bool,
    /// Gaps are refilled only after the first card has gone to a foundation.
    pub refills_once: bool,
    /// A pile that is all that lies on another one may go down onto that pile as a
    /// whole, if it fits there.
    pub drops_down: bool,
    /// Cards are removed only once every tableau zone holds a card, and from then on
    /// until the next card is placed. Once the supply is used up they always can be.
    pub removes_when_full: bool,
    /// How often the player may draw from the stock in the whole game.
    pub most_draws: Option<u8>,
    /// The deal names one card, never one of the first two, that must lie on top of
    /// the last pile.
    pub names_last_card: bool,
    /// Rows of cards that earn points as hands.
    pub hands: Option<HandRule>,
    /// Turn a face-down card face up when a move exposes it, including covered zones
    /// (`blocked_by`) whose covering zones have just emptied.
    pub flip_exposed: bool,
    pub win: WinRule,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecError(pub String);

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid game spec: {}", self.0)
    }
}
impl std::error::Error for SpecError {}

/// What a deck of 32 cards leaves out.
pub const SHORT_DECK: [Rank; 5] = [Rank::Two, Rank::Three, Rank::Four, Rank::Five, Rank::Six];

impl GameSpec {
    /// Give a copy of another game its own name.
    pub(crate) fn rename(&mut self, identity: super::registry::BuiltinIdentity) {
        self.id = GameId::new(identity.key);
        self.title = identity.title.into();
    }

    /// The finished recipe of a built-in game, which must be valid.
    pub(crate) fn finish(self) -> std::sync::Arc<Self> {
        self.validate()
            .unwrap_or_else(|error| panic!("{}: {error}", self.title));
        std::sync::Arc::new(self)
    }

    /// One deck, no stock, and won when every card is on the foundations. A game
    /// states its piles, deal and moves, and what else differs from this.
    pub(crate) fn named(identity: super::registry::BuiltinIdentity) -> Self {
        Self {
            id: GameId::new(identity.key),
            title: identity.title.into(),
            rules_revision: 1,
            shuffle_revision: 1,
            decks: 1,
            run_suits: None,
            zones: Vec::new(),
            deal: Vec::new(),
            rules: Vec::new(),
            stock: None,
            deal_row: None,
            collect: None,
            pair: None,
            compaction: None,
            refill: None,
            reach: None,
            clock: None,
            gather: None,
            rotations: None,
            jokers: 0,
            left_out: Vec::new(),
            raise_buried: false,
            home_order: None,
            course: None,
            loose_reserves: false,
            builds_last: false,
            sides: Vec::new(),
            longest_run: None,
            opens_from: None,
            refills_once: false,
            wakes_reserves: false,
            heads: None,
            drops_down: false,
            removes_when_full: false,
            most_draws: None,
            names_last_card: false,
            hands: None,
            flip_exposed: false,
            win: WinRule::AllCardsIn(ZoneRole::Foundation),
        }
    }

    /// The ranks the deck has, from the Ace up.
    pub fn ranks(&self) -> impl Iterator<Item = Rank> + '_ {
        let kept = |rank: &Rank| !self.left_out.contains(rank);
        Rank::ALL.into_iter().filter(kept)
    }

    /// Whether the deck has no rank between these two.
    pub fn follows(&self, low: Rank, high: Rank) -> bool {
        self.ranks().find(|&rank| rank > low) == Some(high)
    }

    /// The ranks that lie in order in a finished row of a gap grid.
    pub(super) fn row_ranks(&self) -> impl Iterator<Item = Rank> + '_ {
        let grid = self.gap_grid();
        let within =
            move |rank: &Rank| grid.is_some_and(|g| (g.ranks.0..=g.ranks.1).contains(rank));
        self.ranks().filter(within)
    }

    pub fn deal_id(&self, seed: u64) -> DealId {
        DealId {
            game: self.id.clone(),
            rules_revision: self.rules_revision,
            shuffle_revision: self.shuffle_revision,
            seed,
        }
    }

    pub fn group_rule(&self) -> Option<GroupRule> {
        match self.pair.as_ref()?.matching {
            PairMatch::Group(rule) => Some(rule),
            _ => None,
        }
    }

    /// Whether the player looks for pairs among hidden cards and has to remember
    /// them. Such a game has no undo and no hints.
    pub fn is_memory(&self) -> bool {
        self.pair
            .as_ref()
            .is_some_and(|pair| pair.reach == PairReach::FromMemory)
    }

    /// Whether this profile permits a manual stock action, even with no stock left.
    pub fn has_manual_stock(&self) -> bool {
        self.stock.is_some()
            || self.deal_row.is_some()
            || self.has_manual_fill()
            || self.has_manual_redeal()
    }

    pub fn has_manual_fill(&self) -> bool {
        self.compaction
            .is_some_and(|rule| rule.trigger == CompactionTrigger::ManualFill)
    }

    pub fn gallery(&self) -> Option<Gallery> {
        match self.win {
            WinRule::Gallery(gallery) => Some(gallery),
            _ => None,
        }
    }

    pub fn gap_grid(&self) -> Option<GapGrid> {
        match self.win {
            WinRule::SuitedGapRows(grid) => Some(grid),
            _ => None,
        }
    }

    pub(crate) fn shuffled_fans(&self) -> Option<(u8, u8)> {
        self.deal.iter().find_map(|step| match *step {
            DealStep::ShuffledFans { batch, redeals, .. } => Some((batch, redeals)),
            _ => None,
        })
    }

    /// Whether covered cards of some piles can be played as often as the player likes.
    pub fn plays_buried_freely(&self) -> bool {
        self.loose_reserves || self.open_pack_row() || self.course == Some(Course::BothEnds)
    }

    /// Whether each card of the stock opens the pile that it is dealt under.
    pub fn open_pack_row(&self) -> bool {
        self.deal_row
            .is_some_and(|row| row.width == DealRowWidth::UnderItsRank)
    }

    pub fn allows_buried_draw(&self) -> bool {
        self.raise_buried
            || self.deal.iter().any(|step| {
                matches!(
                    step,
                    DealStep::ShuffledFans {
                        one_buried_draw: true,
                        ..
                    }
                )
            })
    }

    pub(crate) fn ordered_fans(&self) -> Option<u8> {
        self.deal.iter().find_map(|step| match *step {
            DealStep::OrderedFans { batch, .. } => Some(batch),
            _ => None,
        })
    }

    /// Whether the redeals mix the cards.
    pub(crate) fn redeals_shuffle(&self) -> bool {
        self.gap_grid().is_some()
            || self.course == Some(Course::ForcedCard)
            || self.shuffled_fans().is_some()
            || self.gather.as_ref().is_some_and(|rule| rule.shuffled)
    }

    pub fn has_unlimited_redeal(&self) -> bool {
        self.ordered_fans().is_some()
            || self
                .gather
                .as_ref()
                .is_some_and(|rule| rule.redeals == GatherRule::NO_LIMIT)
    }

    pub fn has_manual_redeal(&self) -> bool {
        self.has_unlimited_redeal() || self.manual_redeal_limit().is_some()
    }

    /// Maximum explicit redeals in a finite no-draw game.
    pub fn manual_redeal_limit(&self) -> Option<u8> {
        self.gap_grid()
            .map(|grid| grid.redeals)
            .filter(|&redeals| redeals > 0)
            .or_else(|| self.shuffled_fans().map(|(_, limit)| limit))
            .or_else(|| self.gather.as_ref().map(|rule| rule.redeals))
            .filter(|&limit| limit != GatherRule::NO_LIMIT)
            .or(self.rotations.map(|turn| turn.times))
    }

    /// Whether a turn of the columns puts their top cards at the bottom.
    pub fn turns_down(&self) -> bool {
        self.rotations
            .is_some_and(|turn| turn.moves == Turned::TopToBottom)
    }

    /// Zones of a role, in spec order.
    pub fn zones_of(&self, role: ZoneRole) -> Vec<ZoneId> {
        self.zones
            .iter()
            .enumerate()
            .filter(|(_, z)| z.role == role)
            .map(|(i, _)| ZoneId(i as u16))
            .collect()
    }

    pub fn first_of(&self, role: ZoneRole) -> Option<ZoneId> {
        self.zones_of(role).first().copied()
    }

    pub fn zone_by_name(&self, name: &str) -> Option<ZoneId> {
        self.zones
            .iter()
            .position(|z| z.name == name)
            .map(|i| ZoneId(i as u16))
    }

    /// The one home this protected reserve may eventually complete.
    pub(crate) fn indicator_home(&self, source: ZoneId) -> Option<ZoneId> {
        self.zones
            .iter()
            .position(|zone| {
                zone.foundation_indicator
                    .is_some_and(|pair| pair.source == source)
            })
            .map(|index| ZoneId(index as u16))
    }

    pub(crate) fn uses_initial_foundation_base(&self) -> bool {
        self.rules
            .iter()
            .any(|rule| rule.empty == EmptyAccepts::InitialFoundationBase)
            || self
                .zones
                .iter()
                .any(|zone| zone.empty_override == Some(EmptyAccepts::InitialFoundationBase))
    }

    /// Structural checks; run once when a spec is built or loaded.
    pub fn validate(&self) -> Result<(), SpecError> {
        let err = |m: &str| Err(SpecError(format!("{}: {m}", self.id)));
        if self.uses_initial_foundation_base()
            && (self.rules.iter().any(|rule| {
                rule.empty == EmptyAccepts::InitialFoundationBase && rule.to != ZoneRole::Foundation
            }) || self.zones.iter().any(|zone| {
                zone.empty_override == Some(EmptyAccepts::InitialFoundationBase)
                    && zone.role != ZoneRole::Foundation
            }) || self
                .deal
                .iter()
                .filter(|step| {
                    matches!(
                        step,
                        DealStep::FirstCardToSuitPile {
                            role: ZoneRole::Foundation
                        } | DealStep::LastCardToSuitPile {
                            role: ZoneRole::Foundation
                        }
                    )
                })
                .count()
                != 1)
        {
            return err(
                "an initial foundation base needs one suited opening card and foundation targets",
            );
        }
        if self.decks == 0 {
            return err("needs at least one deck");
        }
        if self.left_out.windows(2).any(|pair| pair[0] >= pair[1])
            || self.left_out.len() >= Rank::ALL.len()
        {
            return err("the ranks left out must be some of them, lowest first");
        }
        let short = |link: Link| {
            matches!(
                link.rank,
                RankStep::DescendingShort
                    | RankStep::AscendingShort
                    | RankStep::UpInSuitOrDownInColour
            )
        };
        let steps_short = self
            .rules
            .iter()
            .any(|rule| short(rule.onto) || short(rule.run))
            || self
                .zones
                .iter()
                .any(|zone| zone.onto_override.is_some_and(short));
        if steps_short && self.left_out != SHORT_DECK {
            return err("a Seven follows the Ace only where the Twos to Sixes are left out");
        }
        let wanted = match self.home_order {
            Some(HomeOrder::OneWay) => (RankStep::AdjacentWrap, SuitRule::Same),
            Some(HomeOrder::ColumnByColumn) => (RankStep::AscendingWrap, SuitRule::Same),
            Some(HomeOrder::SuitsAlike) => (RankStep::Equal, SuitRule::Any),
            _ => (RankStep::Any, SuitRule::Same),
        };
        let in_order = |rule: &MoveRule| {
            self.home_order == Some(HomeOrder::LeftToRight)
                || (rule.onto.rank, rule.onto.suit) == wanted
        };
        if self.home_order.is_some()
            && !self.rules.iter().all(|rule| {
                let home = rule.to == ZoneRole::Foundation;
                rule.from != ZoneRole::Foundation && (!home || in_order(rule))
            })
        {
            return err("foundations that follow each other keep their cards and need the link that goes with their order");
        }
        // These count on whole suits from Ace to King.
        if !self.left_out.is_empty()
            && (self.collect.is_some()
                || self.clock.is_some()
                || self.zones.iter().any(|zone| zone.rank_groups.is_some())
                || matches!(self.win, WinRule::SortedColumns(_)))
        {
            return err("this game needs whole suits");
        }
        for (i, z) in self.zones.iter().enumerate() {
            if self.zones[..i].iter().any(|o| o.name == z.name) {
                return err("duplicate zone name");
            }
            let begins = |over: StartsOver| {
                let column = self.zones.get(over.column.index());
                column.is_some_and(|column| {
                    matches!(column.role, ZoneRole::Tableau | ZoneRole::Foundation)
                })
            };
            if z.starts_over.is_some_and(|over| !begins(over)) {
                return err("a foundation can only stand over a column or another foundation");
            }
            if z.opens_after.is_some_and(|stock| {
                let supply = self.zones.get(stock.index()).map(|zone| zone.role);
                !matches!(
                    (z.role, supply),
                    (ZoneRole::Cell | ZoneRole::Foundation, Some(ZoneRole::Stock))
                        | (
                            ZoneRole::Foundation,
                            Some(ZoneRole::Waste | ZoneRole::Foundation)
                        )
                )
            }) {
                return err("a cell opens after a stock, and a foundation after a stock, a waste or another one");
            }
            if z.sleeps_until.is_some_and(|(home, _)| {
                self.zones.get(home.index()).map(|zone| zone.role) != Some(ZoneRole::Foundation)
            }) {
                return err("a pile can only sleep until a foundation has enough cards");
            }
            if (z.runs_only || z.first_colour.is_some()) && z.role != ZoneRole::Foundation
                || z.runs_only && self.collect.is_none()
            {
                return err("only a foundation waits for a run or for a colour");
            }
            if z.closed_to.as_ref().is_some_and(|closed| {
                let fits = match closed.until {
                    ClosedUntil::Never => {
                        matches!(z.role, ZoneRole::Tableau | ZoneRole::Foundation)
                    }
                    _ => z.role == ZoneRole::Foundation,
                };
                !fits
                    || closed.until == ClosedUntil::Redeal && self.gather.is_none()
                    || closed.until == ClosedUntil::NoStock
                        && self.first_of(ZoneRole::Stock).is_none()
                    || closed
                        .piles
                        .iter()
                        .any(|pile| pile.index() >= self.zones.len())
            }) {
                return err(
                    "only a foundation or a column can be closed to other piles, a column for good",
                );
            }
            if z.ranks.is_some_and(|ranks| {
                z.role != ZoneRole::Foundation
                    || z.fixed_suit.is_none()
                    || z.onto_override.is_some()
                    || z.capacity.map(usize::from) != Some(ranks.len())
            }) {
                return err(
                    "a foundation with its own order of ranks needs a suit and one place for each",
                );
            }
            if z.one_way && z.role != ZoneRole::Tableau {
                return err("only a column keeps to one way");
            }
            if let Some(copies) = z.rank_groups {
                if z.role != ZoneRole::Foundation
                    || z.fixed_suit.is_some()
                    || z.onto_override.is_some()
                    || z.empty_override.is_some()
                    || z.foundation_indicator.is_some()
                    || copies.get().checked_mul(13) != z.capacity
                    || z.capacity.is_none()
                {
                    return err("rank-group destination needs an unsuited foundation with one slot per copy of each rank");
                }
            }
        }
        if self
            .zones
            .iter()
            .any(|zone| zone.foundation_indicator.is_some())
        {
            let protected = |role| matches!(role, ZoneRole::Reserve | ZoneRole::Foundation);
            for (index, home) in self.zones.iter().enumerate() {
                let Some(pair) = home.foundation_indicator else {
                    continue;
                };
                if home.role != ZoneRole::Foundation
                    || home.capacity != Some(13)
                    || self.indicator_home(pair.source) != Some(ZoneId(index as u16))
                    || self.zones.get(pair.source.index()).is_none_or(|marker| {
                        marker.role != ZoneRole::Reserve
                            || marker.capacity != Some(1)
                            || marker.manual_last_reveal
                    })
                {
                    return err("a paired foundation needs a unique one-card reserve indicator");
                }
            }
            if self.rules.iter().any(|rule| {
                rule.to == ZoneRole::Reserve
                    || rule.from == ZoneRole::Foundation
                    || (rule.from == ZoneRole::Reserve && rule.to != ZoneRole::Foundation)
            }) || self.deal_row.is_some_and(|row| {
                protected(row.to)
                    || matches!(row.width, DealRowWidth::DivertFinalPartial { to } if protected(to))
            }) || self
                .compaction
                .is_some_and(|compaction| protected(compaction.to))
                || self.refill.is_some_and(|refill| {
                    protected(refill.to)
                        || protected(refill.from)
                        || refill.fallback.is_some_and(protected)
                })
                || self.clock.is_some_and(|clock| protected(clock.role))
                || self
                    .collect
                    .is_some_and(|collect| protected(collect.from) || protected(collect.to))
                || self.pair.as_ref().is_some_and(|pair| {
                    protected(pair.to) || pair.from.iter().copied().any(protected)
                })
            {
                return err(
                    "paired foundation indicators must remain untouched until their final move",
                );
            }
        }
        if self.gap_grid().is_some_and(|grid| {
            let slots = grid.slots();
            let columns = usize::from(grid.columns);
            let has = |role| self.first_of(role).is_some();
            self.run_suits.is_some()
                || self.zones_of(ZoneRole::Tableau).len() != slots
                || self.zones[..slots].iter().enumerate().any(|(i, zone)| {
                    zone.role != ZoneRole::Tableau
                        || zone.capacity != Some(1)
                        || zone.grid != ((i % columns) as u8, (i / columns) as u8)
                        || !zone.blocked_by.is_empty()
                })
                || has(ZoneRole::Stock) != (grid.redeals > 0)
                || has(ZoneRole::Discard) != grid.aside.is_some()
                || (grid.ring && grid.redeals > 0)
                || (!grid.ring && grid.rows != 4 * self.decks)
                || (grid.ring && self.decks != 1)
                || !matches!(
                    self.deal[..],
                    [DealStep::Slots {
                        role: ZoneRole::Tableau,
                        ..
                    }]
                )
                || !self.rules.is_empty()
                || self.stock.is_some()
                || self.deal_row.is_some()
                || self.compaction.is_some()
                || self.pair.is_some()
                || self.collect.is_some()
                || self.refill.is_some()
                || self.clock.is_some()
                || self.reach.is_some()
        }) {
            return err(
                "suited gap rows need a standard open grid and separate redeal and discard slots",
            );
        }
        if self.zones.iter().any(|zone| {
            zone.manual_last_reveal && !matches!(zone.role, ZoneRole::Reserve | ZoneRole::Tableau)
        }) {
            return err("cards that the player turns up lie in a reserve or a column");
        }
        if let Some(rule) = self.refill {
            if rule.count == 0 {
                return err("a refill needs a positive count");
            }
            if rule.fallback.is_some_and(|role| {
                role == rule.from || role == rule.to || self.first_of(role).is_none()
            }) {
                return err("refill fallback needs a separate supply role");
            }
        }
        if let Some(policy) = self.stock {
            if policy.draw == 0 {
                return err("stock draw count must be positive");
            }
            if self.first_of(ZoneRole::Stock).is_none() || self.first_of(ZoneRole::Waste).is_none()
            {
                return err("a stock policy needs a stock zone and a waste zone");
            }
        }
        if let Some(row) = self.deal_row {
            if row.per_pile == 0
                || (row.per_pile > 1
                    && matches!(
                        row.width,
                        DealRowWidth::OccupiedOnly
                            | DealRowWidth::EmptyFirst
                            | DealRowWidth::DropsOnto(_)
                            | DealRowWidth::RankSentHome(_)
                            | DealRowWidth::FirstOnly
                            | DealRowWidth::OneFewerEachPass
                            | DealRowWidth::NextAtRank(_)
                            | DealRowWidth::UnderItsRank
                            | DealRowWidth::SkipKingRuns(_)
                            | DealRowWidth::DivertFinalPartial { .. }
                    ))
            {
                return err("a deal-row rule needs a positive count, and one card per pile for a special row");
            }
            if row.redeals > 0 && self.first_of(ZoneRole::Waste).is_none() {
                return err("only wastes can be turned over into a new stock");
            }
            if self.first_of(ZoneRole::Stock).is_none() {
                return err("a deal-row rule needs a stock zone");
            }
            if row.to == ZoneRole::Stock || self.first_of(row.to).is_none() {
                return err("a deal-row rule needs a distinct nonempty target role");
            }
            if row.width == DealRowWidth::OccupiedOnly && row.require_no_empty {
                return err("an occupied-only row cannot also forbid gaps");
            }
            if let DealRowWidth::DivertFinalPartial { to } = row.width {
                let final_count = self.zones_of(to).len();
                if to == row.to
                    || to == ZoneRole::Stock
                    || final_count == 0
                    || final_count >= self.zones_of(row.to).len()
                {
                    return err("a diverted row needs fewer zones in a separate target role");
                }
            }
        }
        if let Some(compaction) = self.compaction {
            let slots = self.zones_of(compaction.to);
            if (self.first_of(ZoneRole::Stock).is_none()
                && compaction.trigger == CompactionTrigger::ManualFill)
                || compaction.to == ZoneRole::Stock
                || slots.is_empty()
                || slots
                    .iter()
                    .any(|zone| self.zones[zone.index()].capacity != Some(1))
            {
                return err("compaction needs a stock and separate single-card slots");
            }
            if compaction.trigger == CompactionTrigger::AfterRemoval
                && (!self
                    .pair
                    .as_ref()
                    .is_some_and(|rule| rule.from.contains(&compaction.to))
                    || self.refill.is_some())
            {
                return err("automatic compaction needs a removal rule and no second refill");
            }
        }
        let has = |role| self.first_of(role).is_some();
        if match self.course {
            None => false,
            Some(Course::Calls) => self.stock.is_none_or(|policy| policy.draw != 1),
            Some(Course::Captures) => !has(ZoneRole::Reserve) || !has(ZoneRole::Foundation),
            Some(Course::ForcedCard) => {
                self.stock.is_none() || !has(ZoneRole::Cell) || !has(ZoneRole::Discard)
            }
            Some(Course::SetsAside) => {
                !has(ZoneRole::Discard)
                    || self
                        .deal_row
                        .is_none_or(|row| (row.to, row.redeals) != (ZoneRole::Waste, 1))
            }
            Some(Course::Exchanges) => {
                self.stock.is_none() || !has(ZoneRole::Waste) || self.win != WinRule::InPlace
            }
            Some(Course::SetFirst) => !has(ZoneRole::Cell),
            Some(Course::Totals) => !has(ZoneRole::Discard),
            Some(Course::JokersBlock | Course::JokersMatchAll) => self.jokers == 0,
            Some(Course::StockFirst) => self.stock.is_none() || !has(ZoneRole::Foundation),
            Some(Course::BothEnds | Course::DiamondsHome | Course::BuildsOnCovered) => {
                !has(ZoneRole::Foundation)
            }
            Some(Course::BuysBack) => self.stock.is_none() || !has(ZoneRole::Reserve),
            Some(Course::Scatters) => self.flip_exposed || !has(ZoneRole::Stock),
            Some(Course::Replaces) => !has(ZoneRole::Stock),
            Some(Course::HandByHand) => self
                .refill
                .is_none_or(|refill| refill.to != ZoneRole::Reserve),
            Some(Course::StepsUp | Course::OpenCard) => {
                self.stock.is_none() || !has(ZoneRole::Cell)
            }
            Some(Course::Twenties | Course::TopsUp | Course::OpensWastes) => {
                self.stock.is_none() || !has(ZoneRole::Waste)
            }
        } {
            return err("this course of the game needs other piles");
        }
        let has_rank = |zone: &ZoneSpec| {
            zone.role != ZoneRole::Tableau
                || matches!(zone.empty_override, Some(EmptyAccepts::Rank(_)))
        };
        if self.gallery().is_some() && !self.zones.iter().all(has_rank) {
            return err("every pile of a gallery needs a rank to start with");
        }
        if self.drops_down
            && (self.collect.is_some()
                || self.zones.iter().any(|zone| {
                    let on = |cover: &ZoneId| self.zones[cover.index()].role != ZoneRole::Tableau;
                    zone.role == ZoneRole::Tableau && zone.blocked_by.iter().any(on)
                }))
        {
            return err("piles only drop onto columns that other columns cover");
        }
        if self.names_last_card && self.zones_of(ZoneRole::Tableau).len() < 3 {
            return err("the last card is named among at least three piles");
        }
        if let Some(pair) = &self.pair {
            let in_row = matches!(pair.reach, PairReach::Apart(_) | PairReach::InRow)
                || pair.single == SingleRemoval::Enclosed;
            // The places of a row are counted from its first zone.
            if in_row
                && (pair.from.as_slice() != [ZoneRole::Tableau]
                    || self.compaction.is_none_or(|rule| {
                        rule.to != ZoneRole::Tableau
                            || rule.trigger != CompactionTrigger::AfterRemoval
                    })
                    || !self
                        .zones
                        .windows(2)
                        .all(|two| two[1].role != ZoneRole::Tableau || two[0].role == two[1].role))
            {
                return err("cards leave a row only if it lies first and closes up");
            }
            if matches!(pair.matching, PairMatch::Stretch(_)) != (pair.reach == PairReach::InRow) {
                return err("a stretch of cards leaves a row");
            }
            if self.first_of(pair.to).is_none() {
                return err("a pair rule needs a destination zone");
            }
            if pair.reach == PairReach::FromMemory
                && (pair.single != SingleRemoval::Never
                    || pair.from.contains(&pair.to)
                    || self.group_rule().is_some()
                    || self.flip_exposed
                    || self.compaction.is_some()
                    || self.refill.is_some()
                    || !self.rules.is_empty()
                    || self.zones.iter().any(|zone| {
                        pair.from.contains(&zone.role)
                            && (zone.capacity != Some(1) || !zone.blocked_by.is_empty())
                    }))
            {
                return err("a memory game only turns single, free cards");
            }
        }
        if let Some(group) = self.group_rule() {
            let pair = self.pair.as_ref().expect("group is a removal rule");
            let tableau = self.zones_of(ZoneRole::Tableau);
            if pair.from.as_slice() != [ZoneRole::Tableau]
                || pair.to != ZoneRole::Discard
                || pair.reach != PairReach::Any
                || matches!(pair.single, SingleRemoval::Dominated { .. })
                || tableau.is_empty()
                || tableau.len() > 16
                || tableau
                    .iter()
                    .any(|zone| self.zones[zone.index()].capacity != Some(1))
                || !(2..=group.numeric_max).contains(&group.numeric_min)
                || usize::from(group.numeric_max) + usize::from(group.with_court)
                    > super::MAX_GROUP_SLOTS
                || self.compaction.is_some()
            {
                return err("group removal needs a bounded, single-card tableau");
            }
        }
        if let Some(batch) = self
            .ordered_fans()
            .or_else(|| self.shuffled_fans().map(|(batch, _)| batch))
        {
            if batch == 0
                || self.shuffled_fans().is_some_and(|(_, limit)| limit == 0)
                || self
                    .deal
                    .iter()
                    .filter(|step| {
                        matches!(
                            step,
                            DealStep::ShuffledFans { .. } | DealStep::OrderedFans { .. }
                        )
                    })
                    .count()
                    != 1
                || !matches!(
                    self.deal.last(),
                    Some(DealStep::ShuffledFans { .. } | DealStep::OrderedFans { .. })
                )
                || !self.zones.iter().any(|z| z.role == ZoneRole::Tableau)
                || self.zones_of(ZoneRole::Stock).len() != 1
                || self.first_of(ZoneRole::Waste).is_some()
                || self.stock.is_some()
                || self.deal_row.is_some()
                || self.compaction.is_some()
                || self.gap_grid().is_some()
                || self.zones.iter().any(|z| {
                    z.role == ZoneRole::Tableau
                        && (z.capacity.is_some() || !z.blocked_by.is_empty())
                })
            {
                return err("redealt fans need a final positive batch, uncapped tableau and a separate redeal control");
            }
        }
        if let Some(gather) = &self.gather {
            if gather.redeals == 0
                || gather.heights.len() != self.zones_of(ZoneRole::Tableau).len()
                || matches!(&gather.faces, GatherFaces::Under(hidden)
                    if hidden.len() != gather.heights.len()
                        || hidden.iter().zip(&gather.heights).any(|(under, all)| under > all))
                || (gather.cells && self.first_of(ZoneRole::Cell).is_none())
                || self.zones_of(ZoneRole::Stock).len() != 1
                || self.stock.is_some() != (gather.order == GatherOrder::UnderStock)
                || self.compaction.is_some()
                || self.ordered_fans().is_some()
                || self.shuffled_fans().is_some()
                || self.gap_grid().is_some()
            {
                return err("a redeal in order needs a height for every column, a stock zone and no other redeal");
            }
        }
        if self.jokers > 0
            && (self.pair.is_some()
                || self.compaction.is_some()
                || self.clock.is_some()
                || self.reach.is_some()
                || self.gap_grid().is_some()
                || self.shuffled_fans().is_some()
                || !matches!(
                    self.course,
                    Some(Course::JokersBlock | Course::JokersMatchAll)
                ) && !self.zones.iter().any(|zone| {
                    zone.role == ZoneRole::Discard
                        && zone.empty_override == Some(EmptyAccepts::Rank(Rank::Joker))
                })
                || !matches!(
                    self.win,
                    WinRule::CountIn {
                        role: ZoneRole::Foundation,
                        ..
                    } | WinRule::ZonesEmpty(ZoneRole::Tableau)
                ))
        {
            return err(
                "jokers need columns to build on, a place of their own and a win without them",
            );
        }
        if let Some(turn) = self.rotations {
            if turn.times == 0
                || self.first_of(ZoneRole::Tableau).is_none()
                || self.zones_of(ZoneRole::Stock).len() != 1
                || self.stock.is_some()
                || self.deal_row.is_some()
                || self.compaction.is_some()
                || self.gather.is_some()
                || self.ordered_fans().is_some()
                || self.shuffled_fans().is_some()
                || self.gap_grid().is_some()
            {
                return err(
                    "rotations need columns, a stock zone as their button and no other redeal",
                );
            }
        }
        if self.allows_buried_draw()
            && (self.reach.is_some()
                || self.clock.is_some()
                || self.pair.is_some()
                || self.collect.is_some()
                || self.refill.is_some()
                || self.flip_exposed)
        {
            return err("a buried draw requires ordinary face-up fan placement");
        }
        for step in &self.deal {
            if matches!(step, DealStep::BatchEach { count: 0, .. }) {
                return err("deal batch count must be positive");
            }
            if let DealStep::RankDistinctColumns { role, height } = step {
                let columns = self.zones_of(*role).len();
                let cards = columns * usize::from(*height);
                if self.run_suits.is_some()
                    || !matches!(self.deal[0], DealStep::RankDistinctColumns { .. })
                    || *height > 10
                    || columns < 8
                    || cards > 52 * usize::from(self.decks)
                    || cards <= 52 * usize::from(self.decks - 1)
                {
                    return err("columns without equal ranks need whole decks and enough columns");
                }
            }
            if let DealStep::FirstOfEachSuit { role } = step {
                let each = Suit::ALL.len() * usize::from(self.decks);
                if self.zones_of(*role).len() != each || self.run_suits.is_some() {
                    return err("a card of each suit needs four piles for each deck");
                }
            }
            if let DealStep::RanksToPiles { role, ranks } = step {
                let targets = self.zones_of(*role);
                if ranks.is_empty()
                    || ranks.len() > targets.len()
                    || targets
                        .iter()
                        .any(|id| self.zones[id.index()].fixed_suit.is_some())
                {
                    return err("rank-list opening needs an unsuited target for each rank");
                }
            }
            if let DealStep::RankToSuitPiles { role, .. }
            | DealStep::MatesOfNextCardToSuitPiles { role } = step
            {
                if self
                    .zones_of(*role)
                    .iter()
                    .any(|zone| self.zones[zone.index()].fixed_suit.is_none())
                {
                    return err("rank opening needs suited target piles");
                }
            }
            if let DealStep::LastCardToSuitPile { role } | DealStep::FirstCardToSuitPile { role } =
                step
            {
                let targets = self.zones_of(*role);
                if Suit::ALL.iter().any(|&suit| {
                    !targets
                        .iter()
                        .any(|id| self.zones[id.index()].fixed_suit == Some(suit))
                }) {
                    return err("single suited card opening needs one target for each suit");
                }
            }
            if let DealStep::OpenBySuit { role } = step {
                let targets = self.zones_of(*role);
                if self.decks != 1
                    || self.run_suits.is_some()
                    || targets.len() < Suit::ALL.len()
                    || targets
                        .iter()
                        .any(|id| self.zones[id.index()].fixed_suit.is_some())
                {
                    return err("open suit partition needs a standard deck and four or more unrestricted zones");
                }
            }
            if let DealStep::RankToColourPiles { role, .. } = step {
                let targets = self.zones_of(*role);
                if targets.len() != 2
                    || targets
                        .iter()
                        .any(|id| self.zones[id.index()].fixed_suit.is_some())
                {
                    return err("colour opening needs exactly two unsuited targets");
                }
            }
            if let DealStep::RankToUnsuitedPiles { role, .. } = step {
                let targets = self.zones_of(*role);
                if self.run_suits.is_some()
                    || targets.len() != Suit::ALL.len() * usize::from(self.decks)
                    || targets
                        .iter()
                        .any(|id| self.zones[id.index()].fixed_suit.is_some())
                {
                    return err(
                        "unsuited rank opening needs an unsuited target for each card of the rank",
                    );
                }
            }
            if let DealStep::OpenTails { role, columns } = step {
                if columns.len() != self.zones_of(*role).len()
                    || columns.iter().any(|&(height, open)| open > height)
                {
                    return err("opening heights and tails must fit their target zones");
                }
            }
            if let DealStep::RoundRobinWithFoundationPromotions { role } = step {
                let homes = self.zones_of(ZoneRole::Foundation);
                if self.decks != 1
                    || self.run_suits.is_some()
                    || *role != ZoneRole::Tableau
                    || homes.len() != Suit::ALL.len()
                    || Suit::ALL.iter().any(|&suit| {
                        !homes
                            .iter()
                            .any(|id| self.zones[id.index()].fixed_suit == Some(suit))
                    })
                {
                    return err("opening promotions need one standard deck and four suited homes");
                }
            }
            if let DealStep::RowsSendingHome { role, rows, .. } = step {
                let sorts =
                    |link: Link| matches!(link.rank, RankStep::Ascending | RankStep::Descending);
                let mut to_homes = self
                    .rules
                    .iter()
                    .filter(|rule| rule.to == ZoneRole::Foundation)
                    .peekable();
                let sorted = to_homes.peek().is_some()
                    && self.zones_of(ZoneRole::Foundation).iter().all(|home| {
                        let home = &self.zones[home.index()];
                        to_homes
                            .clone()
                            .all(|rule| sorts(home.onto_override.unwrap_or(rule.onto)))
                    });
                if *rows == 0 || !matches!(role, ZoneRole::Tableau | ZoneRole::Reserve) || !sorted {
                    return err(
                        "a deal that sends cards home needs rows and foundations built card by card",
                    );
                }
            }
            let role = match step {
                DealStep::CardToDeckEnd { .. } | DealStep::PackByPack => continue,
                DealStep::ShuffledFans { .. } | DealStep::OrderedFans { .. } => ZoneRole::Tableau,
                DealStep::Staircase(r)
                | DealStep::OpenStaircase(r)
                | DealStep::OneEach { role: r, .. }
                | DealStep::Slots { role: r, .. }
                | DealStep::RankDistinctColumns { role: r, .. }
                | DealStep::BatchEach { role: r, .. }
                | DealStep::Heights { role: r, .. }
                | DealStep::OpenTails { role: r, .. }
                | DealStep::RoundRobin { role: r, .. }
                | DealStep::RoundRobinWithFoundationPromotions { role: r }
                | DealStep::SpecificCard { role: r, .. }
                | DealStep::OneEachWithRank { role: r, .. }
                | DealStep::RanksToPiles { role: r, .. }
                | DealStep::FirstOfEachSuit { role: r }
                | DealStep::PileWithRankHome { role: r, .. }
                | DealStep::RankToSuitPiles { role: r, .. }
                | DealStep::MatesOfNextCardToSuitPiles { role: r }
                | DealStep::LastCardToSuitPile { role: r }
                | DealStep::FirstCardToSuitPile { role: r }
                | DealStep::RankToUnsuitedPiles { role: r, .. }
                | DealStep::OpenBySuit { role: r }
                | DealStep::RankToColourPiles { role: r, .. }
                | DealStep::StableRankFirst { role: r, .. }
                | DealStep::SwapMiddleOfRank { role: r, .. }
                | DealStep::RowsSendingHome { role: r, .. }
                | DealStep::PilesWithoutRank { role: r, .. }
                | DealStep::RowsWithoutRank { role: r, .. }
                | DealStep::RankOverOthers { role: r, .. }
                | DealStep::PilesByRank { role: r, .. }
                | DealStep::PilesFromRank { role: r, .. }
                | DealStep::PacksByRank { role: r }
                | DealStep::RestByRank { role: r, .. }
                | DealStep::Rest { role: r, .. } => *r,
            };
            let other = match step {
                DealStep::SwapMiddleOfRank { with, .. } => Some(*with),
                DealStep::PileWithRankHome { home, .. } => Some(*home),
                _ => None,
            };
            if self.first_of(role).is_none()
                || other.is_some_and(|with| with == role || self.first_of(with).is_none())
            {
                return err("deal step names a role with no zone");
            }
        }
        Ok(())
    }
}

/// When the cards of a dealt row that fit a foundation go there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentHome {
    /// While they are dealt, which leaves their column short.
    WhileDealt,
    /// After the row, until no card at the end of a column fits.
    AfterRow,
    /// As `AfterRow`, with the next card of the deck in the place of each.
    AfterRowRefilled,
}

impl DealStep {
    /// What is left becomes the face-down stock.
    pub(crate) const REST: Self = Self::Rest {
        role: ZoneRole::Stock,
        face_up: false,
    };
}

impl Link {
    /// Any card on any other.
    pub(crate) const ANY: Self = Self {
        rank: RankStep::Any,
        colour: ColourRule::Any,
        suit: SuitRule::Any,
    };
    pub(crate) const UP_IN_SUIT: Self = Self {
        rank: RankStep::Ascending,
        suit: SuitRule::Same,
        ..Self::ANY
    };
    pub(crate) const DOWN_IN_SUIT: Self = Self {
        rank: RankStep::Descending,
        ..Self::UP_IN_SUIT
    };
    pub(crate) const DOWN_ALTERNATING: Self = Self {
        rank: RankStep::Descending,
        colour: ColourRule::Alternating,
        ..Self::ANY
    };
}

// Short forms of what most games write out.

impl ZoneSpec {
    /// `count` piles from `(x, y)` to the right, numbered from one.
    pub(crate) fn row(
        name: &'static str,
        role: ZoneRole,
        layout: Layout,
        count: u8,
        (x, y): (u8, u8),
    ) -> impl Iterator<Item = Self> {
        (0..count).map(move |i| Self::new(format!("{name}{}", i + 1), role, layout, (x + i, y)))
    }
}

impl Link {
    pub(crate) const fn step(self, rank: RankStep) -> Self {
        Self { rank, ..self }
    }

    pub(crate) const fn suits(self, suit: SuitRule) -> Self {
        Self { suit, ..self }
    }
}

impl MoveRule {
    /// One card at a time.
    pub(crate) const fn single(
        from: ZoneRole,
        to: ZoneRole,
        onto: Link,
        empty: EmptyAccepts,
    ) -> Self {
        Self {
            from,
            to,
            max_run: MaxRun::One,
            run: Link::ANY,
            onto,
            empty,
        }
    }
}

impl DealStep {
    /// One open card to each pile.
    pub(crate) const fn one_each(role: ZoneRole) -> Self {
        Self::OneEach {
            role,
            face_up: true,
        }
    }

    /// Piles of these heights with every card open.
    pub(crate) fn open(role: ZoneRole, heights: Vec<u8>) -> Self {
        let face_up_tail = heights.iter().copied().max().unwrap_or(0);
        Self::Heights {
            role,
            heights,
            face_up_tail,
        }
    }
}

impl StockPolicy {
    pub(crate) const fn new(draw: u8, redeals: Redeals) -> Self {
        Self { draw, redeals }
    }
}

impl DealRowRule {
    /// One card to each pile, vacant ones too; the last row may be short.
    pub(crate) const fn to(to: ZoneRole) -> Self {
        Self {
            to,
            require_no_empty: false,
            width: DealRowWidth::AllowFinalPartial,
            per_pile: 1,
            redeals: 0,
        }
    }
}

impl RefillRule {
    /// The next card of `from` goes to a vacant pile at once.
    pub(crate) const fn one(from: ZoneRole, to: ZoneRole) -> Self {
        Self {
            count: 1,
            from,
            to,
            fallback: None,
        }
    }

    /// When `from` has run out, take the card from here.
    pub(crate) const fn or(self, fallback: ZoneRole) -> Self {
        Self {
            fallback: Some(fallback),
            ..self
        }
    }
}
