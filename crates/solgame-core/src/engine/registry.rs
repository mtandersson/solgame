//! Built-in generic specs and catalog metadata, in native catalog order.
//! These IDs belong to the rules engine, not the native storage codecs.

use std::sync::{Arc, LazyLock};

use super::{
    accordion::{accordion, ACCORDION},
    aces_up::{aces_up, ACES_UP},
    black_hole::{black_hole, BLACK_HOLE},
    bristol::{bristol, BRISTOL},
    canfield::{acme, canfield, chameleon, ACME, CANFIELD, CHAMELEON},
    clock::{clock, CLOCK},
    corner_suite::{corner_suite, CORNER_SUITE},
    five_piles::{five_piles, FIVE_PILES},
    gaps::{gaps, GAPS},
    golf::{golf, golf_rush, GOLF_NON_WRAPPING, GOLF_RUSH},
    links::{links, LINKS},
    pyramid::{giza, pyramid, GIZA, PYRAMID},
    robert::{robert, ROBERT},
    tripeaks::{tripeaks, TRIPEAKS_NON_WRAPPING},
    trusty_twelve::{trusty_twelve, TRUSTY_TWELVE},
    GameId, GameSpec, RuleGame, SpecError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Klondike,
    FreeCell,
    Spider,
    Pyramid,
    Golf,
    /// Games that fit no other family: Accordion, Clock.
    Other,
}

/// Editorial catalog guidance, not a measured solvability estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Moderate,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
    Piles,
    ExposedCards,
}

/// Reusable logical desktop layouts. The app supplies coordinates and sizes.
/// Column boards hit the tableau first. Overlapping grids hit cards in
/// reverse paint order before testing any visible empty slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BoardProfile {
    #[default]
    Automatic,
    Columns(Strip),
    Grid(Grid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strip {
    FourDiscard,
    TenDiscard,
    Cells,
    /// Eight cells and four foundations above eight columns.
    EightCells,
    /// Four cells and four foundations above ten columns.
    TenCells,
    TwoCellsSeven,
    ThirteenHomes,
    TwelveStock,
    WideStock(u8),
    PairingColumns {
        columns: u8,
        refill: bool,
    },
    TwelveDiscard,
    SevenDiscard,
    SingleTarget,
    SevenWaste,
    SevenNumbered,
    EightMultiWaste,
    TenNumbered,
    CastleHomes(u8),
    CastleCell,
    TenSuited,
    EightCompact,
    TenReserve,
    NineNumbered,
    NineCompact,
    SevenSuited,
    SixSuited,
    SevenRuns,
    /// The stock and a count of the completed runs above this many columns;
    /// swept runs leave the board.
    CountedRuns(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grid {
    CentralTarget,
    Fans(u8),
    StockLattice { fan_height: u16 },
    LayeredCells,
    ReserveRows,
    PyramidWithSides,
    ReserveStrip,
    FourByThirteen,
    ReserveAndHomes,
    ThreeByThree,
    FiveByFive,
    FiveAcross,
    ReserveColumns,
    PackedRows,
    Dial,
    Peaks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Activation {
    #[default]
    Automatic,
    SelectThenPlace,
    Pair,
    Forced,
    /// A press on a column's top card plays it where the rules allow (Golf).
    PlayOnClick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusPolicy {
    #[default]
    Automatic,
    ColumnsAndStock,
    PairParticipants,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DesktopProfile {
    pub board: BoardProfile,
    pub activation: Activation,
    pub focus: FocusPolicy,
    pub fan_all: bool,
    /// Auto plays safe cards home one at a time, and a double or right click
    /// sends a card home unless the player turned that off.
    pub safe_home: bool,
    /// A run moved in one step is shown card by card through the free places.
    pub staged_runs: bool,
}

impl DesktopProfile {
    pub const DEFAULT: Self = Self {
        board: BoardProfile::Automatic,
        activation: Activation::Automatic,
        focus: FocusPolicy::Automatic,
        fan_all: false,
        safe_home: false,
        staged_runs: false,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub desktop: DesktopProfile,
    pub name: &'static str,
    pub family: Family,
    pub rules: RuleText,
    pub difficulty: Difficulty,
    pub tags: &'static [&'static str],
    pub navigation: Navigation,
}

/// Short catalog description and complete compact rules preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleText {
    pub summary: &'static str,
    pub layout: &'static str,
    pub objective: &'static str,
    pub stock: &'static str,
    pub tip: &'static str,
    pub moves: &'static [&'static str],
}

/// An immutable catalog entry that shares its spec with created games.
#[derive(Debug)]
pub struct Entry {
    spec: Arc<GameSpec>,
    metadata: Metadata,
}

impl Entry {
    /// An entry built from another one, outside the built-in catalog.
    pub(super) fn derived(spec: Arc<GameSpec>, metadata: Metadata) -> Self {
        Self { spec, metadata }
    }

    pub fn id(&self) -> &GameId {
        &self.spec.id
    }

    pub const fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn spec(&self) -> &GameSpec {
        &self.spec
    }

    pub fn start(&self, seed: u64) -> Result<RuleGame, SpecError> {
        RuleGame::new(Arc::clone(&self.spec), seed)
    }
}

/// Stable storage key and player-facing title of a built-in game. A catalog
/// label may differ (e.g. to distinguish draw modes); the key is never generated.
#[derive(Clone, Copy)]
pub(crate) struct BuiltinIdentity {
    pub(crate) key: &'static str,
    pub(crate) title: &'static str,
    catalog_override: Option<&'static str>,
}

impl BuiltinIdentity {
    pub(crate) const fn new(
        key: &'static str,
        title: &'static str,
        catalog_override: Option<&'static str>,
    ) -> Self {
        Self {
            key,
            title,
            catalog_override,
        }
    }

    const fn catalog_name(self) -> &'static str {
        match self.catalog_override {
            Some(name) => name,
            None => self.title,
        }
    }
}

/// Data that accompanies a game identity, without repeating its key or name.
pub(crate) struct CatalogDetails {
    pub(crate) desktop: DesktopProfile,
    pub(crate) family: Family,
    pub(crate) rules: RuleText,
    pub(crate) difficulty: Difficulty,
    pub(crate) tags: &'static [&'static str],
    pub(crate) navigation: Navigation,
}

#[derive(Clone, Copy)]
pub(crate) struct Definition {
    id: &'static str,
    factory: fn() -> Arc<GameSpec>,
    metadata: Metadata,
}

impl Definition {
    pub(crate) const fn from_identity(
        identity: BuiltinIdentity,
        factory: fn() -> Arc<GameSpec>,
        details: CatalogDetails,
    ) -> Self {
        Self::new(
            identity.key,
            factory,
            Metadata {
                desktop: details.desktop,
                name: identity.catalog_name(),
                family: details.family,
                rules: details.rules,
                difficulty: details.difficulty,
                tags: details.tags,
                navigation: details.navigation,
            },
        )
    }

    pub(crate) const fn new(
        id: &'static str,
        factory: fn() -> Arc<GameSpec>,
        metadata: Metadata,
    ) -> Self {
        Self {
            id,
            factory,
            metadata,
        }
    }
}

pub(crate) const FOUNDATIONS: &str = "Build all four suit foundations from ace through king.";
pub(crate) const ALTERNATE: &str = "Build columns downward in alternating colors.";
pub(crate) const KINGS: &str = "Only a king or a king-led run can fill an empty column.";

static DEFINITIONS: &[Definition] = &[
    crate::games::klondike::draw_one::DEFINITION,
    crate::games::klondike::draw_three::DEFINITION,
    crate::games::freecell::classic::DEFINITION,
    crate::games::spider::one_suit::DEFINITION,
    Definition {
        id: PYRAMID,
        factory: pyramid,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Pyramid",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Pair exposed cards to make 13. Remove kings alone.",
                layout: "Twenty-eight cards are arranged in seven overlapping rows. A card is exposed when no remaining card covers it. The rest form the stock.",
                stock: "Turn one card onto the waste at a time. Only its top card can help a pairing. There is no redeal.",
                tip: "Prefer pairs that uncover another card, especially when both cards are in the pyramid.",
                objective: "Win by clearing all cards in the pyramid.",
                moves: &[
                    "Pair exposed cards whose ranks add to 13: Ace is 1, Jack is 11, and Queen is 12.",
                    "Remove an exposed King by itself.",
                    "A top waste card can pair with an exposed pyramid card; buried cards cannot play.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["pairing", "single pass", "sum 13"],
            navigation: Navigation::ExposedCards,
        },
    },
    Definition {
        id: GOLF_NON_WRAPPING,
        factory: golf,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                activation: Activation::PlayOnClick,
                focus: FocusPolicy::ColumnsAndStock,
                ..DesktopProfile::DEFAULT
            },
            name: "Golf",
            family: Family::Golf,
            rules: RuleText {
                summary: "Clear the columns by moving a card one rank from the waste.",
                layout: "Seven columns of five face-up cards sit above the stock and a waste pile that starts with one card.",
                stock: "Draw one card to the waste whenever you choose. Neither the stock nor the waste cycles.",
                tip: "Before playing a card, look for a chain of adjacent ranks that clears several columns.",
                objective: "Clear all seven columns.",
                moves: &[
                    "Move a column’s top card onto the waste if it is exactly one rank higher or lower.",
                    "Suits do not matter. Ace and King cannot follow each other.",
                    "Cards moved onto the waste cannot be moved back to the columns.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["adjacent ranks", "single pass", "no wrapping"],
            navigation: Navigation::ExposedCards,
        },
    },
    Definition {
        id: TRIPEAKS_NON_WRAPPING,
        factory: tripeaks,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Peaks),
                ..DesktopProfile::DEFAULT
            },
            name: "TriPeaks",
            family: Family::Golf,
            rules: RuleText {
                summary: "Clear three overlapping peaks by playing cards one rank from the waste.",
                layout: "Twenty-eight cards form three overlapping peaks. Only the ten cards of the bottom row start face up. The other 23 cards form the stock, and one of them starts the waste.",
                stock: "Draw one card to the waste whenever you choose. Neither the stock nor the waste cycles.",
                tip: "Look for a long chain of adjacent ranks that clears a card shared by two peaks.",
                objective: "Clear all three peaks.",
                moves: &[
                    "Move a face-up peak card onto the waste if it is exactly one rank higher or lower.",
                    "Suits do not matter. Ace and King cannot follow each other.",
                    "A card turns up once both cards covering it are gone.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["adjacent ranks", "single pass", "no wrapping", "peaks"],
            navigation: Navigation::ExposedCards,
        },
    },
    crate::games::spider::two_suit::DEFINITION,
    crate::games::spider::four_suit::DEFINITION,
    crate::games::klondike::thoughtful::DEFINITION,
    crate::games::klondike::whitehead::DEFINITION,
    crate::games::klondike::easthaven::DEFINITION,
    crate::games::klondike::yukon::DEFINITION,
    crate::games::klondike::russian::DEFINITION,
    crate::games::freecell::bakers::DEFINITION,
    crate::games::freecell::eight_off::DEFINITION,
    crate::games::freecell::seahaven::DEFINITION,
    crate::games::spider::spiderette::DEFINITION,
    crate::games::forty_thieves::classic::DEFINITION,
    crate::games::forty_thieves::copper_gate::DEFINITION,
    crate::games::forty_thieves::evening_star::DEFINITION,
    crate::games::forty_thieves::turning_mill::DEFINITION,
    crate::games::forty_thieves::twin_falls::DEFINITION,
    crate::games::forty_thieves::sun_vault::DEFINITION,
    crate::games::forty_thieves::hidden_brook::DEFINITION,
    crate::games::forty_thieves::garden_maze::DEFINITION,
    crate::games::forty_thieves::echo_chamber::DEFINITION,
    crate::games::forty_thieves::archipelago::DEFINITION,
    crate::games::forty_thieves::royal_fountain::DEFINITION,
    crate::games::forty_thieves::spring_well::DEFINITION,
    crate::games::forty_thieves::autumn_loop::DEFINITION,
    crate::games::forty_thieves::dawn_chorus::DEFINITION,
    crate::games::forty_thieves::river_junction::DEFINITION,
    crate::games::forty_thieves::slate_quarry::DEFINITION,
    crate::games::forty_thieves::spiral_court::DEFINITION,
    crate::games::forty_thieves::kings_ferry::DEFINITION,
    crate::games::forty_thieves::stone_orchard::DEFINITION,
    crate::games::forty_thieves::crosscurrent::DEFINITION,
    crate::games::forty_thieves::sunrise_ridge::DEFINITION,
    crate::games::forty_thieves::rainfall::DEFINITION,
    crate::games::forty_thieves::amber_lock::DEFINITION,
    crate::games::forty_thieves::north_wind::DEFINITION,
    crate::games::forty_thieves::redwood_trail::DEFINITION,
    crate::games::forty_thieves::crown_relay::DEFINITION,
    crate::games::forty_thieves::silver_spire::DEFINITION,
    crate::games::forty_thieves::three_keys::DEFINITION,
    crate::games::forty_thieves::lantern_walk::DEFINITION,
    crate::games::forty_thieves::glass_arcade::DEFINITION,
    crate::games::forty_thieves::kingfisher::DEFINITION,
    crate::games::forty_thieves::pocket_parade::DEFINITION,
    crate::games::forty_thieves::mirror_hall::DEFINITION,
    crate::games::forty_thieves::snow_bridge::DEFINITION,
    crate::games::forty_thieves::harbor_lights::DEFINITION,
    crate::games::forty_thieves::high_meadow::DEFINITION,
    crate::games::forty_thieves::tidal_ring::DEFINITION,
    crate::games::forty_thieves::painted_steps::DEFINITION,
    crate::games::forty_thieves::moon_ladder::DEFINITION,
    crate::games::forty_thieves::switchback::DEFINITION,
    crate::games::forty_thieves::silk_road::DEFINITION,
    Definition {
        id: CANFIELD,
        factory: canfield,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::ReserveColumns),
                ..DesktopProfile::DEFAULT
            },
            name: "Canfield",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build four foundations from a random base rank, fed by a 13-card reserve.",
                layout: "Thirteen cards form the reserve, one card starts the first foundation and sets the base rank for all four, and four cards start the tableau. The other 34 cards form the stock.",
                stock: "Turn three cards at a time onto the waste. The waste can be recycled any number of times.",
                tip: "Empty the reserve early: an empty tableau column refills from it automatically.",
                objective: "Move all 52 cards to the foundations.",
                moves: &[
                    "Build tableau columns downward in alternating colours; ranks wrap from Ace to King.",
                    "Move a whole run or any card from the reserve or waste onto a column.",
                    "Start each foundation with the base rank and build upward in suit, wrapping past King.",
                    "A column that empties is filled from the reserve at once.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["reserve", "wrapping", "draw three", "redeals"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ACCORDION,
        factory: accordion,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::PackedRows),
                ..DesktopProfile::DEFAULT
            },
            name: "Accordion",
            family: Family::Other,
            rules: RuleText {
                summary: "Fold a row of 52 cards into a single pile by matching rank or suit.",
                layout: "All 52 cards lie face up in a row, one per pile. There is no stock.",
                stock: "There is no stock.",
                tip: "Prefer moves that keep several matches available instead of the first one you see.",
                objective: "Combine every card into one pile.",
                moves: &[
                    "Move a pile onto the pile immediately to its left or three piles to its left.",
                    "The top cards must match in rank or suit.",
                    "Gaps close up, so the next pile along becomes the neighbour.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["matching", "single pile", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CLOCK,
        factory: clock,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Dial),
                activation: Activation::Forced,
                fan_all: true,
                ..DesktopProfile::DEFAULT
            },
            name: "Clock",
            family: Family::Other,
            rules: RuleText {
                summary: "Turn cards around a clock face and find the kings last. Pure luck.",
                layout: "Thirteen piles of four face-down cards: twelve around the clock for Ace to Queen, and one in the middle for the kings.",
                stock: "There is no stock.",
                tip: "There is nothing to decide. Each move is forced, so just play it out.",
                objective: "Turn every card face up before the fourth king appears.",
                moves: &[
                    "Turn the top card of the middle pile and slide it face up under the pile of its rank.",
                    "Then turn the top face-down card of that pile and repeat.",
                    "The game is lost when the fourth king is turned with cards still face down.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["luck", "no decisions", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::streets_and_alleys::classic::DEFINITION,
    crate::games::spider::simple_simon::DEFINITION,
    crate::games::yukon::australian_patience::DEFINITION,
    crate::games::klondike::alaska::DEFINITION,
    crate::games::klondike::double_klondike::DEFINITION,
    crate::games::pairing::thirteens::DEFINITION,
    crate::games::forty_thieves::emperor::DEFINITION,
    Definition {
        id: LINKS,
        factory: links,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenDiscard),
                ..DesktopProfile::DEFAULT
            },
            name: "Links",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Pair the top cards of piles to make 13. Kings go alone.",
                layout: "Seven open columns hold 33 cards, with one fewer card in each outside column. The other 19 cards become the stock.",
                stock: "Draw one to the waste. When the stock is empty, it cannot be recycled.",
                tip: "Pair the top of the waste with a column when you can; uncovering the previous waste card can give you another match.",
                objective: "Clear all 52 cards into the discard pile.",
                moves: &[
                    "Match top cards from two different columns or match a top column card with the top of the waste.",
                    "Suits do not matter. Count Ace as 1, Jack as 11, and Queen as 12.",
                    "Select a top King to discard it on its own. Empty columns are not refilled.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["pairs", "sum 13", "draw one", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::forty_thieves::rank_and_file::DEFINITION,
    Definition {
        id: CORNER_SUITE,
        factory: corner_suite,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::NineNumbered),
                ..DesktopProfile::DEFAULT
            },
            name: "Corner Suite",
            family: Family::Other,
            rules: RuleText {
                summary: "Build nine columns from an entirely undealt deck.",
                layout: "Nine columns and four foundations start empty. All 52 cards begin face down in the stock.",
                stock: "Draw one to the waste each turn. The waste cannot be recycled.",
                tip: "A gap gives the waste a new home, but you cannot move a tableau card into it.",
                objective: "Build four foundations in suit from Ace through King.",
                moves: &[
                    "Play one top card at a time. On a column, play exactly one rank lower, in any suit or colour.",
                    "Only the top waste card can occupy a vacant column.",
                    "Start a foundation with an Ace and follow it with the next rank in the same suit.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["empty tableau", "single cards", "draw one", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::spider::scorpion::DEFINITION,
    Definition {
        id: GOLF_RUSH,
        factory: golf_rush,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenWaste),
                activation: Activation::SelectThenPlace,
                ..DesktopProfile::DEFAULT
            },
            name: "Golf Rush",
            family: Family::Golf,
            rules: RuleText {
                summary: "Clear an open staircase by following consecutive ranks in either direction.",
                layout: "Seven open columns grow from one card on the left to seven on the right. One card starts the target pile, and 23 remain in the stock.",
                stock: "Draw one to the target whenever you want. There is no second pass.",
                tip: "Look for a chain of neighbouring ranks before using up a stock card.",
                objective: "Clear the seven columns. Any stock cards left over do not count against a win.",
                moves: &[
                    "Play one column's top card to the target if it is one rank higher or lower. Suits do not matter.",
                    "Queen can follow King and King can follow Queen. Ace and King do not connect.",
                    "No cards can be moved into a tableau column, even when it is empty.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["adjacent ranks", "open staircase", "no wrapping", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::pairing::fourteen_out::DEFINITION,
    crate::games::klondike::batsford::DEFINITION,
    Definition {
        id: BLACK_HOLE,
        factory: black_hole,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::CentralTarget),
                ..DesktopProfile::DEFAULT
            },
            name: "Black Hole",
            family: Family::Golf,
            rules: RuleText {
                summary: "Send each fan's exposed card into a single target pile.",
                layout: "The Ace of Spades begins in the middle. Seventeen fans of three open cards surround it.",
                stock: "The entire deck is dealt at the start; there are no draws.",
                tip: "When two exposed cards have the same rank, consider what each one reveals before choosing.",
                objective: "Clear all seventeen fans into the center.",
                moves: &[
                    "Play only the top card of a fan, and only to the central target.",
                    "The played card must be one rank higher or lower than the target's top card, regardless of suit.",
                    "Ace and King are neighbours in either direction. Aces also connect to Twos.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["adjacent ranks", "wrapping", "all visible", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::forty_thieves::forty_and_eight::DEFINITION,
    Definition {
        id: ROBERT,
        factory: robert,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SingleTarget),
                ..DesktopProfile::DEFAULT
            },
            name: "Robert",
            family: Family::Golf,
            rules: RuleText {
                summary: "Build a single pile up or down from the top of the waste.",
                layout: "One random card begins the target. There are no tableau columns; the other 51 cards start face down.",
                stock: "Draw one to the waste each time. You can turn the waste back into the stock twice.",
                tip: "The next rank can reverse direction at any time. Watch the cards waiting below the waste's top.",
                objective: "Move the entire deck to the target.",
                moves: &[
                    "Only the top waste card can move to the target, one rank higher or lower in any suit.",
                    "Ace and King are neighbours in both directions.",
                    "The target is one-way; cards cannot move out of it.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["adjacent ranks", "wrapping", "two redeals", "no tableau"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::flower_garden::classic::DEFINITION,
    Definition {
        id: ACES_UP,
        factory: aces_up,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::FourDiscard),
                ..DesktopProfile::DEFAULT
            },
            name: "Aces Up",
            family: Family::Other,
            rules: RuleText {
                summary: "Thin the columns by discarding lower cards of suits already showing.",
                layout: "Four open cards start the columns. The stock holds twelve four-card rows.",
                stock: "Deal one card to each column whenever you choose, even if a column is empty. The stock is not recycled.",
                tip: "A lower card can be worth moving to an empty column instead of discarding it immediately.",
                objective: "Discard 48 cards so only the four Aces remain.",
                moves: &[
                    "A top card may go to the discard pile if another exposed top of its suit ranks higher. Ace ranks above King.",
                    "Select a card and then the discard pile, or drag it there. No card is discarded automatically.",
                    "Move a single top card to an empty column if you want to free the card below it. You cannot build onto an occupied column.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["same suit", "discard", "ace high", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::fan::classic::DEFINITION,
    crate::games::fan::shamrocks::DEFINITION,
    crate::games::flower_garden::wildflower::DEFINITION,
    Definition {
        id: FIVE_PILES,
        factory: five_piles,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::FiveAcross),
                ..DesktopProfile::DEFAULT
            },
            name: "Five Piles",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Discard matching pairs from five columns, with two grace cards at the end.",
                layout: "Each column starts with one open card. Two spaces are set aside for the last cards.",
                stock: "Deal a five-card row whenever you like, including onto vacant columns. The final two cards go to the separate grace spaces; there is no redeal.",
                tip: "When two pairings are possible, prefer the one that uncovers a card in a deeper column.",
                objective: "Discard all 52 cards.",
                moves: &[
                    "Match two exposed cards totaling 13, with Ace counting as 1, Jack as 11 and Queen as 12.",
                    "Discard an exposed King by itself.",
                    "A grace card is playable once revealed, like the top of a column. Cards never move back to a column or grace space.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["baroness", "sum 13", "grace cards", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::bakers_dozen::classic::DEFINITION,
    crate::games::freecell::forecell::DEFINITION,
    crate::games::pairing::monte_carlo::DEFINITION,
    crate::games::pairing::aces_square::DEFINITION,
    crate::games::pairing::neighbour::DEFINITION,
    crate::games::pairing::elevens::DEFINITION,
    crate::games::pairing::tens::DEFINITION,
    crate::games::pairing::fifteens::DEFINITION,
    Definition {
        id: TRUSTY_TWELVE,
        factory: trusty_twelve,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TwelveStock),
                ..DesktopProfile::DEFAULT
            },
            name: "Trusty Twelve",
            family: Family::Other,
            rules: RuleText {
                summary: "Build down among twelve piles until the last stock card is on the table.",
                layout: "A single open card starts each pile. The other forty are face down in stock.",
                stock: "The stock cannot be drawn manually. It automatically replaces the card in a pile that has just emptied.",
                tip: "When a move empties a pile, it brings the next stock card into play. Prefer building longer descending sequences.",
                objective: "Win as soon as the last stock card is placed onto the tableau. There are no foundations.",
                moves: &[
                    "Move only the exposed top card of a pile.",
                    "Place it on a card one rank higher, regardless of suit.",
                    "Vacancies fill as part of the same move, so Undo also returns that replacement to stock.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["automatic refills", "twelve piles", "single cards", "no foundation"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BRISTOL,
        factory: bristol,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::EightMultiWaste),
                ..DesktopProfile::DEFAULT
            },
            name: "Bristol",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four mixed-suit foundations using the tops of three separate waste piles.",
                layout: "Eight columns start with three open cards each. Kings sit at the bottom of their own column.",
                stock: "Deal one card onto each waste pile from left to right, even before playing other moves. The final card goes to the first pile; no redeal.",
                tip: "Each waste has its own playable top. Check all three before covering useful cards with another draw.",
                objective: "Move all 52 cards to four Ace-to-King foundations. Suits need not match.",
                moves: &[
                    "Move one exposed card from a column or a waste pile.",
                    "Columns build down by one rank, and foundations build up by one; ignore suits in both cases.",
                    "Cleared columns are closed permanently. Stock is the only way to add to a waste pile.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["three wastes", "any suit", "single cards", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::pairing::nestor::DEFINITION,
    crate::games::forty_thieves::westcliff::DEFINITION,
    Definition {
        id: GIZA,
        factory: giza,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::PyramidWithSides),
                activation: Activation::Pair,
                focus: FocusPolicy::PairParticipants,
                ..DesktopProfile::DEFAULT
            },
            name: "Giza",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Find pairs totaling 13 in a pyramid and eight open side piles.",
                layout: "Twenty-eight cards form the overlapped pyramid, and eight piles of three sit at its side. All cards start face up.",
                stock: "The entire deck is on the table; there is no stock or refill.",
                tip: "Removing a covering card from the pyramid or a top card from a side pile can expose several new matches.",
                objective: "Discard all 52 cards, not just the pyramid.",
                moves: &[
                    "Use an uncovered pyramid card or the top card of a side pile.",
                    "Match ranks totaling 13 across either area. An exposed King is discarded by itself.",
                    "Empty spaces stay empty.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["sum 13", "open tableau", "pyramid", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: GAPS,
        factory: gaps,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::FourByThirteen),
                activation: Activation::SelectThenPlace,
                focus: FocusPolicy::ColumnsAndStock,
                ..DesktopProfile::DEFAULT
            },
            name: "Gaps",
            family: Family::Other,
            rules: RuleText {
                summary: "Slide cards into gaps and make four suited rows.",
                layout: "Thirteen open slots per row, four rows. The Aces are set aside, leaving four gaps.",
                stock: "When no move remains, use Redeal (D). You can do this twice.",
                tip: "Control which suit starts a row by choosing the Two that goes into its first slot.",
                objective: "Build each row from Two through King in one suit, with its gap at the right.",
                moves: &[
                    "Put any Two in a gap at the start of a row.",
                    "For other gaps, move the next card in the same suit as its immediate left neighbor.",
                    "A redeal keeps only consecutive suited cards correctly placed from the start of each row.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["montana", "spaces", "grid", "suit sequences", "two redeals"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::streets_and_alleys::fortress::DEFINITION,
    crate::games::pairing::simple_pairs::DEFINITION,
    crate::games::fan::trefoil::DEFINITION,
    crate::games::supply::sir_tommy::DEFINITION,
    crate::games::forty_thieves::deuces::DEFINITION,
    crate::games::fan::cruel::DEFINITION,
    crate::games::forty_thieves::limited::DEFINITION,
    crate::games::forty_thieves::lucas::DEFINITION,
    crate::games::forty_thieves::maria::DEFINITION,
    crate::games::forty_thieves::napoleons_shoulder::DEFINITION,
    crate::games::forty_thieves::diplomat::DEFINITION,
    crate::games::klondike::thumb_and_pouch::DEFINITION,
    crate::games::klondike::blind_alleys::DEFINITION,
    crate::games::klondike::eastcliff::DEFINITION,
    crate::games::klondike::big_harp::DEFINITION,
    crate::games::klondike::aunt_mary::DEFINITION,
    crate::games::spider::black_widow::DEFINITION,
    crate::games::spider::tarantula::DEFINITION,
    crate::games::spider::relaxed_spider::DEFINITION,
    crate::games::spider::will_o_the_wisp::DEFINITION,
    crate::games::spider::grounds_for_a_divorce::DEFINITION,
    crate::games::streets_and_alleys::beleaguered_castle::DEFINITION,
    crate::games::streets_and_alleys::citadel::DEFINITION,
    crate::games::streets_and_alleys::chessboard::DEFINITION,
    crate::games::streets_and_alleys::castles_in_spain::DEFINITION,
    crate::games::streets_and_alleys::stronghold::DEFINITION,
    crate::games::fan::la_belle_lucie::DEFINITION,
    crate::games::fan::scotch_patience::DEFINITION,
    crate::games::fan::super_flower_garden::DEFINITION,
    crate::games::fan::bear_river::DEFINITION,
    crate::games::fan::three_shuffles_and_a_draw::DEFINITION,
    crate::games::yukon::odessa::DEFINITION,
    crate::games::yukon::double_yukon::DEFINITION,
    crate::games::yukon::yukon_cells::DEFINITION,
    crate::games::yukon::russian_point::DEFINITION,
    crate::games::yukon::hawaiian::DEFINITION,
    crate::games::supply::congress::DEFINITION,
    crate::games::supply::carpet::DEFINITION,
    crate::games::supply::royal_east::DEFINITION,
    crate::games::supply::eagle_wing::DEFINITION,
    crate::games::supply::auld_lang_syne::DEFINITION,
    crate::games::foundation_routes::calculation::DEFINITION,
    crate::games::foundation_routes::betsy_ross::DEFINITION,
    crate::games::foundation_routes::aces_and_kings::DEFINITION,
    crate::games::foundation_routes::odd_and_even::DEFINITION,
    crate::games::foundation_routes::interregnum::DEFINITION,
    crate::games::freecell::king_only_bakers::DEFINITION,
    crate::games::freecell::four_colours::DEFINITION,
    crate::games::freecell::headquarters::DEFINITION,
    crate::games::freecell::clink::DEFINITION,
    crate::games::freecell::footling::DEFINITION,
    crate::games::freecell::seven_by_four::DEFINITION,
    crate::games::freecell::seven_by_five::DEFINITION,
    crate::games::freecell::double_freecell_traditional::DEFINITION,
    crate::games::klondike::steps::DEFINITION,
    crate::games::yukon::moosehide::DEFINITION,
    crate::games::forty_thieves::interchange::DEFINITION,
    crate::games::forty_thieves::breakwater::DEFINITION,
    crate::games::forty_thieves::alternations::DEFINITION,
    crate::games::pairing::vertical::DEFINITION,
    crate::games::pairing::patient_pairs::DEFINITION,
    crate::games::pairing::doublets::DEFINITION,
    Definition {
        id: ACME,
        factory: acme,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveColumns), ..DesktopProfile::DEFAULT },
            name: "Acme",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build four suited homes from predealt Aces.",
                layout: "Four Aces start the foundations, thirteen cards form the reserve and four cards start the tableau. The other 31 form the stock.",
                stock: "Draw one card at a time; the waste may be recycled once.",
                tip: "Each empty column refills from the reserve until the supply runs out.",
                objective: "Build each suited foundation from Ace to King.",
                moves: &[
                    "Build down in suit, one card at a time, without wrapping.",
                    "Only the top of the reserve or waste can be moved. Foundation cards stay where they are.",
                    "After the reserve runs out, a valid move can fill an empty column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["reserve refill", "draw one", "four foundations"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CHAMELEON,
        factory: chameleon,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveColumns), ..DesktopProfile::DEFAULT },
            name: "Chameleon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build suited homes from a dealt base while linking tableau cards by rank alone.",
                layout: "Twelve cards form the reserve, three cards start the tableau and one card sets the common base rank. The other 36 form the stock.",
                stock: "Draw one card at a time; there is no redeal.",
                tip: "Each empty column refills from the reserve until the supply runs out.",
                objective: "Build four suited foundations upward from the base rank, wrapping from King to Ace.",
                moves: &[
                    "Build down regardless of suit and colour, wrapping from Ace to King. Valid runs may move together.",
                    "Only the top of the reserve or waste can be moved. Foundation cards stay where they are.",
                    "After the reserve runs out, a valid move can fill an empty column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["reserve refill", "draw one", "four foundations"],
            navigation: Navigation::Piles,
        },
    },
    crate::games::yukon::brisbane::DEFINITION,
    crate::games::yukon::queenie::DEFINITION,
    crate::games::forty_thieves::floradora::DEFINITION,
    crate::games::forty_thieves::napoleons_square::DEFINITION,
    crate::games::forty_thieves::busy_aces::DEFINITION,
    crate::games::forty_thieves::famous_fifty::DEFINITION,
    crate::games::forty_thieves::streets::DEFINITION,
    crate::games::klondike::trigon::DEFINITION,
    crate::games::klondike::double_trigon::DEFINITION,
    crate::games::forty_thieves::eight_sages::DEFINITION,
    crate::games::yukon::lexington_harp::DEFINITION,
    crate::games::yukon::brunswick::DEFINITION,
    crate::games::yukon::mississippi::DEFINITION,
    crate::games::yukon::griffon::DEFINITION,
    crate::games::forty_thieves::gypsy::DEFINITION,
    crate::games::forty_thieves::yeast_dough::DEFINITION,
    crate::games::forty_thieves::nomad::DEFINITION,
    crate::games::bakers_dozen::portuguese_solitaire::DEFINITION,
    crate::games::bakers_dozen::realm::DEFINITION,
    crate::games::klondike::king_albert::DEFINITION,
    crate::games::klondike::raglan::DEFINITION,
    crate::games::klondike::brigade::DEFINITION,
    crate::games::klondike::stonewall::DEFINITION,
    crate::games::klondike::needle::DEFINITION,
    crate::games::klondike::haystack::DEFINITION,
    crate::games::klondike::pitchfork::DEFINITION,
    crate::games::fan::box_fan::DEFINITION,
    crate::games::fan::ceiling_fan::DEFINITION,
    crate::games::fan::free_fan::DEFINITION,
    crate::games::pairing::simple_carlo::DEFINITION,
    crate::games::supply::board_patience::DEFINITION,
    crate::games::supply::castle_of_indolence::DEFINITION,
    crate::games::supply::four_seasons::DEFINITION,
    crate::games::forty_thieves::indian::DEFINITION,
    crate::games::forty_thieves::eight_x_eight::DEFINITION,
    crate::games::forty_thieves::single_rail::DEFINITION,
    crate::games::freecell::king_cell::DEFINITION,
];

static BUILT_INS: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let definitions = DEFINITIONS.iter().copied();
    #[cfg(feature = "contract-fixture")]
    let definitions = definitions.chain([staircase_fixture()]);
    validate(definitions).expect("built-in game registry must be valid")
});

#[cfg(any(test, feature = "contract-fixture"))]
fn staircase_fixture() -> Definition {
    let template = DEFINITIONS.iter().find(|def| def.id == GOLF_RUSH).unwrap();
    Definition {
        id: "test-staircase",
        factory: || {
            let mut spec = golf_rush();
            let game = Arc::make_mut(&mut spec);
            game.id = GameId::new("test-staircase");
            game.title = "Test staircase".into();
            spec
        },
        metadata: Metadata {
            name: "Test staircase",
            ..template.metadata
        },
    }
}

fn validate(definitions: impl IntoIterator<Item = Definition>) -> Result<Vec<Entry>, SpecError> {
    let mut entries: Vec<Entry> = Vec::new();
    for Definition {
        id,
        factory,
        metadata,
    } in definitions
    {
        let invalid = |reason| SpecError(format!("registry {id}: {reason}"));
        let spec = factory();
        spec.validate()?;
        if id.trim().is_empty() || spec.id.as_str() != id {
            return Err(invalid("factory ID disagrees with registry ID"));
        }
        if entries.iter().any(|entry| entry.id() == &spec.id) {
            return Err(invalid("duplicate game ID"));
        }
        if metadata.name.trim().is_empty()
            || metadata.rules.summary.trim().is_empty()
            || metadata.rules.objective.trim().is_empty()
            || metadata.rules.layout.trim().is_empty()
            || metadata.rules.stock.trim().is_empty()
            || metadata.rules.tip.trim().is_empty()
            || metadata.rules.moves.is_empty()
            || metadata
                .rules
                .moves
                .iter()
                .any(|rule| rule.trim().is_empty())
            || metadata.tags.is_empty()
            || metadata.tags.iter().any(|tag| tag.trim().is_empty())
        {
            return Err(invalid("empty display metadata"));
        }
        entries.push(Entry { spec, metadata });
    }
    Ok(entries)
}

/// Enumerate the validated built-ins in display order.
pub fn entries() -> &'static [Entry] {
    &BUILT_INS
}

/// Resolve the spec for an engine game ID: a built-in game, or one played by the
/// player's own rules (see [`super::house_rules`]).
pub fn lookup(id: &GameId) -> Option<&'static Entry> {
    lookup_str(id.as_str())
}

/// Resolve a stored string exactly, without interpreting a native codec key.
pub fn lookup_str(id: &str) -> Option<&'static Entry> {
    entries()
        .iter()
        .find(|entry| entry.id().as_str() == id)
        .or_else(|| super::house_rules::lookup(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{
        australian_patience::australian_patience,
        yukon::{
            brisbane, brunswick, double_yukon, griffon, hawaiian, lexington_harp, mississippi,
            moosehide, odessa, queenie, russian_point, yukon_cells,
        },
    };
    use crate::engine::{
        bakers_dozen::{bakers_dozen, portuguese_solitaire, realm},
        streets_and_alleys::{
            beleaguered_castle, castles_in_spain, chessboard, citadel, fortress,
            streets_and_alleys, stronghold,
        },
    };
    use crate::engine::{
        batsford::batsford,
        double_klondike::{double_klondike, steps},
        klondike::{
            brigade, double_trigon, haystack, king_albert, needle, pitchfork, raglan, stonewall,
            trigon,
        },
    };
    use crate::engine::{
        cell_games::{
            clink, double_freecell_traditional, footling, four_colours, headquarters,
            king_only_bakers,
        },
        freecell::{
            bakers, eight_off, forecell, freecell, king_cell, seahaven, seven_by_five,
            seven_by_four,
        },
    };
    use crate::engine::{
        fan::{
            bear_river, box_fan, ceiling_fan, cruel, fan, free_fan, la_belle_lucie,
            scotch_patience, shamrocks, super_flower_garden, three_shuffles_and_a_draw, trefoil,
        },
        flower_garden::{flower_garden, wildflower},
    };
    use crate::engine::{
        foundation_routes::{aces_and_kings, betsy_ross, calculation, interregnum, odd_and_even},
        sir_tommy::sir_tommy,
        supply::{
            auld_lang_syne, board_patience, carpet, castle_of_indolence, congress, eagle_wing,
            four_seasons, royal_east,
        },
    };
    use crate::engine::{
        fourteen_out::fourteen_out,
        monte_carlo::{monte_carlo, simple_carlo},
        nestor::{doublets, nestor, patient_pairs, vertical},
        pairing_grid::{aces_square, elevens, fifteens, neighbour, tens},
        thirteens::{simple_pairs, thirteens},
    };
    use crate::engine::{
        klondike::{
            alaska, aunt_mary, big_harp, blind_alleys, eastcliff, easthaven, klondike, russian,
            thoughtful, thumb_and_pouch, whitehead, yukon, KLONDIKE_DRAW1, KLONDIKE_DRAW3,
        },
        Redeals,
    };
    use crate::engine::{
        scorpion::scorpion,
        simple_simon::simple_simon,
        spider::{
            black_widow, grounds_for_a_divorce, relaxed_spider, spider, spider_with_profile,
            tarantula, will_o_the_wisp, SpiderProfile, SPIDER_1SUIT, SPIDER_2SUIT,
        },
    };
    use crate::engine::{Game as _, ZoneRole};
    use crate::DrawProfile;

    #[test]
    fn production_catalog_identities_match_the_ordered_fixture() {
        let expected = include_str!("../../tests/fixtures/builtin-identities.tsv");
        assert_eq!(DEFINITIONS.len(), expected.lines().count());
        // The contract-fixture feature appends a test-only entry, not a built-in.
        assert_eq!(
            entries().len(),
            DEFINITIONS.len() + usize::from(cfg!(feature = "contract-fixture"))
        );
        for (entry, line) in entries().iter().zip(expected.lines()) {
            let (id, names) = line.split_once('\t').unwrap();
            let (title, label) = names.split_once('\t').unwrap();
            assert_eq!(entry.id().as_str(), id);
            assert_eq!(entry.spec().title, title, "spec title for {id}");
            assert_eq!(entry.metadata().name, label, "catalog label for {id}");
        }
    }

    #[test]
    fn explicit_catalog_name_overrides_only_the_display_label() {
        const IDENTITY: BuiltinIdentity =
            BuiltinIdentity::new("stable-id", "Table title", Some("Catalog label"));
        assert_eq!(IDENTITY.key, "stable-id");
        assert_eq!(IDENTITY.title, "Table title");
        assert_eq!(IDENTITY.catalog_name(), "Catalog label");
    }

    #[test]
    fn every_registered_game_has_complete_rules_help() {
        for entry in entries() {
            let rule = entry.metadata().rules;
            for text in [rule.layout, rule.objective, rule.stock, rule.tip] {
                assert!(!text.trim().is_empty(), "{}", entry.id());
            }
            assert!(!rule.moves.is_empty() && rule.moves.iter().all(|m| !m.trim().is_empty()));
        }
    }

    #[test]
    fn stable_ids_and_order() {
        let ids: Vec<_> = entries().iter().map(|entry| entry.id().as_str()).collect();
        // Preserve the published prefix while allowing new declarations at the end.
        assert!(ids.starts_with(&[
            "klondike-draw1",
            "klondike-draw3",
            "freecell",
            "spider-1suit",
            "pyramid-single-pass",
            "golf-non-wrapping",
            "tripeaks-non-wrapping",
            "spider-2suit",
            "spider-4suit",
            "thoughtful",
            "whitehead",
            "easthaven",
            "yukon",
            "russian",
            "bakers",
            "eight-off",
            "seahaven-towers",
            "spiderette",
            "forty-thieves",
            "copper-gate",
            "evening-star",
            "turning-mill",
            "twin-falls",
            "sun-vault",
            "hidden-brook",
            "garden-maze",
            "echo-chamber",
            "archipelago",
            "royal-fountain",
            "spring-well",
            "autumn-loop",
            "dawn-chorus",
            "river-junction",
            "slate-quarry",
            "spiral-court",
            "kings-ferry",
            "stone-orchard",
            "crosscurrent",
            "sunrise-ridge",
            "rainfall",
            "amber-lock",
            "north-wind",
            "redwood-trail",
            "crown-relay",
            "silver-spire",
            "three-keys",
            "lantern-walk",
            "glass-arcade",
            "kingfisher",
            "pocket-parade",
            "mirror-hall",
            "snow-bridge",
            "harbor-lights",
            "high-meadow",
            "tidal-ring",
            "painted-steps",
            "moon-ladder",
            "switchback",
            "silk-road",
            "canfield",
            "accordion",
            "clock",
            "streets-and-alleys",
            "simple-simon",
            "australian-patience",
            "alaska",
            "double-klondike",
            "thirteens",
            "emperor",
            "links",
            "rank-and-file",
            "corner-suite",
            "scorpion",
            "golf-rush",
            "fourteen-out",
            "batsford",
            "black-hole",
            "forty-and-eight",
            "robert",
            "flower-garden",
            "aces-up",
            "fan",
            "shamrocks",
            "wildflower",
            "five-piles",
            "bakers-dozen",
            "forecell",
            "monte-carlo",
            "aces-square",
            "neighbour",
            "elevens",
            "tens",
            "fifteens",
            "trusty-twelve",
            "bristol",
            "nestor",
            "westcliff",
            "giza",
            "gaps",
            "fortress",
            "simple-pairs",
            "trefoil",
            "sir-tommy",
            "deuces",
            "cruel",
        ]));
        for entry in entries() {
            assert!(std::ptr::eq(lookup(entry.id()).unwrap(), entry));
            assert!(std::ptr::eq(
                lookup_str(entry.id().as_str()).unwrap(),
                entry
            ));
            assert!(!entry.spec().zones.is_empty());
        }
        assert!(lookup_str("klondike-one").is_none());
        assert!(lookup(&GameId::new("unknown")).is_none());
        assert_eq!(
            lookup_str(PYRAMID).unwrap().metadata().navigation,
            Navigation::ExposedCards
        );
        assert_eq!(
            lookup_str(GOLF_NON_WRAPPING).unwrap().metadata().navigation,
            Navigation::ExposedCards
        );
        assert_eq!(
            lookup_str(SPIDER_2SUIT).unwrap().metadata().family,
            Family::Spider
        );
    }

    #[test]
    fn every_entry_starts_the_matching_seeded_profile() {
        let direct = [
            klondike(1),
            klondike(3),
            freecell(),
            spider(false),
            pyramid(),
            golf(),
            tripeaks(),
            spider(true),
            spider_with_profile(SpiderProfile::FourSuit),
            thoughtful(DrawProfile::Three, Redeals::Unlimited),
            whitehead(),
            easthaven(),
            yukon(),
            russian(),
            bakers(),
            eight_off(),
            seahaven(),
            spider_with_profile(SpiderProfile::Spiderette),
            crate::engine::forty_thieves::forty_thieves(),
            crate::engine::forty_thieves::copper_gate(),
            crate::engine::forty_thieves::evening_star(),
            crate::engine::forty_thieves::turning_mill(),
            crate::engine::forty_thieves::twin_falls(),
            crate::engine::forty_thieves::sun_vault(),
            crate::engine::forty_thieves::hidden_brook(),
            crate::engine::forty_thieves::garden_maze(),
            crate::engine::forty_thieves::echo_chamber(),
            crate::engine::forty_thieves::archipelago(),
            crate::engine::forty_thieves::royal_fountain(),
            crate::engine::forty_thieves::spring_well(),
            crate::engine::forty_thieves::autumn_loop(),
            crate::engine::forty_thieves::dawn_chorus(),
            crate::engine::forty_thieves::river_junction(),
            crate::engine::forty_thieves::slate_quarry(),
            crate::engine::forty_thieves::spiral_court(),
            crate::engine::forty_thieves::kings_ferry(),
            crate::engine::forty_thieves::stone_orchard(),
            crate::engine::forty_thieves::crosscurrent(),
            crate::engine::forty_thieves::sunrise_ridge(),
            crate::engine::forty_thieves::rainfall(),
            crate::engine::forty_thieves::amber_lock(),
            crate::engine::forty_thieves::north_wind(),
            crate::engine::forty_thieves::redwood_trail(),
            crate::engine::forty_thieves::crown_relay(),
            crate::engine::forty_thieves::silver_spire(),
            crate::engine::forty_thieves::three_keys(),
            crate::engine::forty_thieves::lantern_walk(),
            crate::engine::forty_thieves::glass_arcade(),
            crate::engine::forty_thieves::kingfisher(),
            crate::engine::forty_thieves::pocket_parade(),
            crate::engine::forty_thieves::mirror_hall(),
            crate::engine::forty_thieves::snow_bridge(),
            crate::engine::forty_thieves::harbor_lights(),
            crate::engine::forty_thieves::high_meadow(),
            crate::engine::forty_thieves::tidal_ring(),
            crate::engine::forty_thieves::painted_steps(),
            crate::engine::forty_thieves::moon_ladder(),
            crate::engine::forty_thieves::switchback(),
            crate::engine::forty_thieves::silk_road(),
            canfield(),
            accordion(),
            clock(),
            streets_and_alleys(),
            simple_simon(),
            australian_patience(),
            alaska(),
            double_klondike(),
            thirteens(),
            crate::engine::forty_thieves::emperor(),
            links(),
            crate::engine::forty_thieves::rank_and_file(),
            corner_suite(),
            scorpion(),
            golf_rush(),
            fourteen_out(),
            batsford(),
            black_hole(),
            crate::engine::forty_thieves::forty_and_eight(),
            robert(),
            flower_garden(),
            aces_up(),
            fan(),
            shamrocks(),
            wildflower(),
            five_piles(),
            bakers_dozen(),
            forecell(),
            monte_carlo(),
            aces_square(),
            neighbour(),
            elevens(),
            tens(),
            fifteens(),
            trusty_twelve(),
            bristol(),
            nestor(),
            crate::engine::forty_thieves::westcliff(),
            giza(),
            gaps(),
            fortress(),
            simple_pairs(),
            trefoil(),
            sir_tommy(),
            crate::engine::forty_thieves::deuces(),
            cruel(),
            crate::engine::forty_thieves::limited(),
            crate::engine::forty_thieves::lucas(),
            crate::engine::forty_thieves::maria(),
            crate::engine::forty_thieves::napoleons_shoulder(),
            crate::engine::forty_thieves::diplomat(),
            thumb_and_pouch(),
            blind_alleys(),
            eastcliff(),
            big_harp(),
            aunt_mary(),
            black_widow(),
            tarantula(),
            relaxed_spider(),
            will_o_the_wisp(),
            grounds_for_a_divorce(),
            beleaguered_castle(),
            citadel(),
            chessboard(),
            castles_in_spain(),
            stronghold(),
            la_belle_lucie(),
            scotch_patience(),
            super_flower_garden(),
            bear_river(),
            three_shuffles_and_a_draw(),
            odessa(),
            double_yukon(),
            yukon_cells(),
            russian_point(),
            hawaiian(),
            congress(),
            carpet(),
            royal_east(),
            eagle_wing(),
            auld_lang_syne(),
            calculation(),
            betsy_ross(),
            aces_and_kings(),
            odd_and_even(),
            interregnum(),
            king_only_bakers(),
            four_colours(),
            headquarters(),
            clink(),
            footling(),
            seven_by_four(),
            seven_by_five(),
            double_freecell_traditional(),
            steps(),
            moosehide(),
            crate::engine::forty_thieves::interchange(),
            crate::engine::forty_thieves::breakwater(),
            crate::engine::forty_thieves::alternations(),
            vertical(),
            patient_pairs(),
            doublets(),
            acme(),
            chameleon(),
            brisbane(),
            queenie(),
            crate::engine::forty_thieves::floradora(),
            crate::engine::forty_thieves::napoleons_square(),
            crate::engine::forty_thieves::busy_aces(),
            crate::engine::forty_thieves::famous_fifty(),
            crate::engine::forty_thieves::streets(),
            trigon(),
            double_trigon(),
            crate::engine::forty_thieves::eight_sages(),
            lexington_harp(),
            brunswick(),
            mississippi(),
            griffon(),
            crate::engine::forty_thieves::gypsy(),
            crate::engine::forty_thieves::yeast_dough(),
            crate::engine::forty_thieves::nomad(),
            portuguese_solitaire(),
            realm(),
            king_albert(),
            raglan(),
            brigade(),
            stonewall(),
            needle(),
            haystack(),
            pitchfork(),
            box_fan(),
            ceiling_fan(),
            free_fan(),
            simple_carlo(),
            board_patience(),
            castle_of_indolence(),
            four_seasons(),
            crate::engine::forty_thieves::indian(),
            crate::engine::forty_thieves::eight_x_eight(),
            crate::engine::forty_thieves::single_rail(),
            king_cell(),
        ];
        assert_eq!(DEFINITIONS.len(), direct.len());
        for (entry, expected) in entries().iter().zip(direct) {
            assert_eq!(entry.spec(), &*expected);
        }
        for entry in entries() {
            let expected = &entry.spec;
            for seed in [0, 42, u64::MAX] {
                let game = entry.start(seed).unwrap();
                assert_eq!(game.deal_id(), expected.deal_id(seed));
                assert_eq!(game, RuleGame::new(Arc::clone(expected), seed).unwrap());
                assert_eq!(game.move_count(), 0);
                assert!(game.view().zones.iter().any(|zone| !zone.cards.is_empty()));
            }
        }
        let one = lookup_str(KLONDIKE_DRAW1).unwrap();
        let three = lookup_str(KLONDIKE_DRAW3).unwrap();
        assert_eq!(one.spec().stock.unwrap().draw, 1);
        assert_eq!(three.spec().stock.unwrap().draw, 3);
        let one = lookup_str(SPIDER_1SUIT).unwrap();
        let two = lookup_str(SPIDER_2SUIT).unwrap();
        assert_ne!(one.spec().run_suits, two.spec().run_suits);
        assert_eq!(two.spec().zones_of(ZoneRole::Tableau).len(), 10);
    }

    #[test]
    fn a_new_definition_reuses_mechanics_and_desktop_profile() {
        let template = lookup_str(GOLF_RUSH).unwrap();
        let entries = validate([staircase_fixture()]).unwrap();
        let entry = &entries[0];
        assert_eq!(entry.metadata().desktop, template.metadata().desktop);
        assert_eq!(
            entry.start(1).unwrap().legal_actions(),
            template.start(1).unwrap().legal_actions()
        );
    }

    #[test]
    fn rejects_duplicate_ids_mismatched_factory_and_missing_metadata() {
        let make = || DEFINITIONS[2];
        assert!(validate([make(), make()])
            .unwrap_err()
            .0
            .contains("duplicate"));
        let mut mismatched = make();
        mismatched.factory = golf;
        assert!(validate([mismatched]).unwrap_err().0.contains("factory ID"));
        let mut empty = make();
        empty.metadata.tags = &[" "];
        assert!(validate([empty]).unwrap_err().0.contains("metadata"));
    }
}
