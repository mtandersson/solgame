//! Built-in generic specs and catalog metadata, in native catalog order.
//! These IDs belong to the rules engine, not the native storage codecs.

use std::sync::{Arc, LazyLock};

use super::{
    accordion::{accordion, ACCORDION},
    aces_up::{aces_up, ACES_UP},
    australian_patience::{australian_patience, AUSTRALIAN_PATIENCE},
    bakers_dozen::{bakers_dozen, BAKERS_DOZEN},
    bakers_dozen::{portuguese_solitaire, realm, PORTUGUESE_SOLITAIRE, REALM},
    batsford::{batsford, BATSFORD},
    black_hole::{black_hole, BLACK_HOLE},
    bristol::{bristol, BRISTOL},
    canfield::{acme, canfield, chameleon, ACME, CANFIELD, CHAMELEON},
    cell_games::{
        clink, double_freecell_traditional, footling, four_colours, headquarters, king_only_bakers,
        CLINK, DOUBLE_FREECELL_TRADITIONAL, FOOTLING, FOUR_COLOURS, HEADQUARTERS, KING_ONLY_BAKERS,
    },
    clock::{clock, CLOCK},
    corner_suite::{corner_suite, CORNER_SUITE},
    double_klondike::{double_klondike, steps, DOUBLE_KLONDIKE, STEPS},
    fan::{
        bear_river, cruel, fan, la_belle_lucie, scotch_patience, shamrocks, super_flower_garden,
        three_shuffles_and_a_draw, trefoil, BEAR_RIVER, CRUEL, FAN, LA_BELLE_LUCIE,
        SCOTCH_PATIENCE, SHAMROCKS, SUPER_FLOWER_GARDEN, THREE_SHUFFLES_AND_A_DRAW, TREFOIL,
    },
    fan::{box_fan, ceiling_fan, free_fan, BOX_FAN, CEILING_FAN, FREE_FAN},
    five_piles::{five_piles, FIVE_PILES},
    flower_garden::{flower_garden, wildflower, FLOWER_GARDEN, WILDFLOWER},
    forty_thieves::{
        alternations, breakwater, diplomat, floradora, interchange, limited, lucas, maria,
        napoleons_shoulder, napoleons_square, ALTERNATIONS, BREAKWATER, DIPLOMAT, FLORADORA,
        INTERCHANGE, LIMITED, LUCAS, MARIA, NAPOLEONS_SHOULDER, NAPOLEONS_SQUARE,
    },
    forty_thieves::{
        amber_lock, archipelago, autumn_loop, copper_gate, crosscurrent, crown_relay, dawn_chorus,
        deuces, echo_chamber, emperor, evening_star, forty_and_eight, forty_thieves, garden_maze,
        glass_arcade, harbor_lights, hidden_brook, high_meadow, kingfisher, kings_ferry,
        lantern_walk, mirror_hall, moon_ladder, north_wind, painted_steps, pocket_parade, rainfall,
        rank_and_file, redwood_trail, river_junction, royal_fountain, silk_road, silver_spire,
        slate_quarry, snow_bridge, spiral_court, spring_well, stone_orchard, sun_vault,
        sunrise_ridge, switchback, three_keys, tidal_ring, turning_mill, twin_falls, westcliff,
        AMBER_LOCK, ARCHIPELAGO, AUTUMN_LOOP, COPPER_GATE, CROSSCURRENT, CROWN_RELAY, DAWN_CHORUS,
        DEUCES, ECHO_CHAMBER, EMPEROR, EVENING_STAR, FORTY_AND_EIGHT, FORTY_THIEVES, GARDEN_MAZE,
        GLASS_ARCADE, HARBOR_LIGHTS, HIDDEN_BROOK, HIGH_MEADOW, KINGFISHER, KINGS_FERRY,
        LANTERN_WALK, MIRROR_HALL, MOON_LADDER, NORTH_WIND, PAINTED_STEPS, POCKET_PARADE, RAINFALL,
        RANK_AND_FILE, REDWOOD_TRAIL, RIVER_JUNCTION, ROYAL_FOUNTAIN, SILK_ROAD, SILVER_SPIRE,
        SLATE_QUARRY, SNOW_BRIDGE, SPIRAL_COURT, SPRING_WELL, STONE_ORCHARD, SUNRISE_RIDGE,
        SUN_VAULT, SWITCHBACK, THREE_KEYS, TIDAL_RING, TURNING_MILL, TWIN_FALLS, WESTCLIFF,
    },
    forty_thieves::{busy_aces, famous_fifty, streets, BUSY_ACES, FAMOUS_FIFTY, STREETS},
    forty_thieves::{eight_sages, EIGHT_SAGES},
    forty_thieves::{eight_times_eight, single_rail, EIGHT_TIMES_EIGHT, SINGLE_RAIL},
    forty_thieves::{gypsy, nomad, yeast_dough, GYPSY, NOMAD, YEAST_DOUGH},
    forty_thieves::{indian, INDIAN},
    foundation_routes::{
        aces_and_kings, betsy_ross, calculation, interregnum, odd_and_even, ACES_AND_KINGS,
        BETSY_ROSS, CALCULATION, INTERREGNUM, ODD_AND_EVEN,
    },
    fourteen_out::{fourteen_out, FOURTEEN_OUT},
    freecell::{
        bakers, eight_off, forecell, freecell, seahaven, seven_by_five, seven_by_four, BAKERS,
        EIGHT_OFF, FORECELL, FREECELL, SEAHAVEN, SEVEN_BY_FIVE, SEVEN_BY_FOUR,
    },
    freecell::{king_cell, KING_CELL},
    gaps::{gaps, GAPS},
    golf::{golf, golf_rush, GOLF_NON_WRAPPING, GOLF_RUSH},
    klondike::{
        alaska, aunt_mary, big_harp, blind_alleys, eastcliff, easthaven, klondike, russian,
        thoughtful, thumb_and_pouch, whitehead, yukon, ALASKA, AUNT_MARY, BIG_HARP, BLIND_ALLEYS,
        EASTCLIFF, EASTHAVEN, KLONDIKE_DRAW1, KLONDIKE_DRAW3, RUSSIAN, THOUGHTFUL, THUMB_AND_POUCH,
        WHITEHEAD, YUKON,
    },
    klondike::{brigade, king_albert, raglan, stonewall, BRIGADE, KING_ALBERT, RAGLAN, STONEWALL},
    klondike::{double_trigon, trigon, DOUBLE_TRIGON, TRIGON},
    klondike::{haystack, needle, pitchfork, HAYSTACK, NEEDLE, PITCHFORK},
    links::{links, LINKS},
    monte_carlo::{monte_carlo, MONTE_CARLO},
    monte_carlo::{simple_carlo, SIMPLE_CARLO},
    nestor::{
        doublets, nestor, patient_pairs, vertical, DOUBLETS, NESTOR, PATIENT_PAIRS, VERTICAL,
    },
    pairing_grid::{
        aces_square, elevens, fifteens, neighbour, tens, ACES_SQUARE, ELEVENS, FIFTEENS, NEIGHBOUR,
        TENS,
    },
    pyramid::{giza, pyramid, GIZA, PYRAMID},
    robert::{robert, ROBERT},
    scorpion::{scorpion, SCORPION},
    simple_simon::{simple_simon, SIMPLE_SIMON},
    sir_tommy::{sir_tommy, SIR_TOMMY},
    spider::{
        black_widow, grounds_for_a_divorce, relaxed_spider, spider, spider_with_profile, tarantula,
        will_o_the_wisp, SpiderProfile, BLACK_WIDOW, GROUNDS_FOR_A_DIVORCE, RELAXED_SPIDER,
        SPIDERETTE, SPIDER_1SUIT, SPIDER_2SUIT, SPIDER_4SUIT, TARANTULA, WILL_O_THE_WISP,
    },
    streets_and_alleys::{
        beleaguered_castle, castles_in_spain, chessboard, citadel, fortress, streets_and_alleys,
        stronghold, BELEAGUERED_CASTLE, CASTLES_IN_SPAIN, CHESSBOARD, CITADEL, FORTRESS,
        STREETS_AND_ALLEYS, STRONGHOLD,
    },
    supply::{
        auld_lang_syne, carpet, congress, eagle_wing, royal_east, AULD_LANG_SYNE, CARPET, CONGRESS,
        EAGLE_WING, ROYAL_EAST,
    },
    supply::{board_patience, BOARD_PATIENCE},
    supply::{castle_of_indolence, four_seasons, CASTLE_OF_INDOLENCE, FOUR_SEASONS},
    thirteens::{simple_pairs, thirteens, SIMPLE_PAIRS, THIRTEENS},
    tripeaks::{tripeaks, TRIPEAKS_NON_WRAPPING},
    trusty_twelve::{trusty_twelve, TRUSTY_TWELVE},
    yukon::{
        brisbane, brunswick, double_yukon, griffon, hawaiian, lexington_harp, mississippi,
        moosehide, odessa, queenie, russian_point, yukon_cells, BRISBANE, BRUNSWICK, DOUBLE_YUKON,
        GRIFFON, HAWAIIAN, LEXINGTON_HARP, MISSISSIPPI, MOOSEHIDE, ODESSA, QUEENIE, RUSSIAN_POINT,
        YUKON_CELLS,
    },
    GameId, GameSpec, Redeals, RuleGame, SpecError,
};
use crate::DrawProfile;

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
    TwoCellsSeven,
    ThirteenHomes,
    TwelveStock,
    WideStock(u8),
    PairingColumns { columns: u8, refill: bool },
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
}

impl DesktopProfile {
    pub const DEFAULT: Self = Self {
        board: BoardProfile::Automatic,
        activation: Activation::Automatic,
        focus: FocusPolicy::Automatic,
        fan_all: false,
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

#[derive(Clone, Copy)]
struct Definition {
    id: &'static str,
    factory: fn() -> Arc<GameSpec>,
    metadata: Metadata,
}

const FOUNDATIONS: &str = "Build all four suit foundations from ace through king.";
const ALTERNATE: &str = "Build columns downward in alternating colors.";
const KINGS: &str = "Only a king or a king-led run can fill an empty column.";

static DEFINITIONS: &[Definition] = &[
    Definition {
        id: KLONDIKE_DRAW1,
        factory: || klondike(1),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Klondike · Draw 1",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Turn over the stock one card at a time.",
                layout: "Seven columns hold one through seven cards. Only the top card of each starts face up. The rest make the stock.",
                stock: "Turn one card at a time onto the waste. Only its top card may be played. Recycle the waste when the stock runs out.",
                tip: "Uncover hidden cards before building a long run on a column that already has none.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Move an ordered, exposed run between columns. Turn over any card you uncover.",
                    "You may bring a foundation’s top card back down if it fits a column.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["foundations", "alternating colors", "draw one"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KLONDIKE_DRAW3,
        factory: || klondike(3),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Klondike · Draw 3",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Turn over three stock cards at a time and play the top one.",
                layout: "Seven columns hold one through seven cards, with only each top card initially visible. The rest form the stock.",
                stock: "Turn up to three cards onto the waste. Only its top card may be played. When the stock is empty, the waste can be recycled.",
                tip: "Notice which cards a waste move will expose on the next pass.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Move an ordered, exposed run between columns. Turn over any card you uncover.",
                    "You may bring a foundation’s top card back down if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "alternating colors", "draw three"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FREECELL,
        factory: freecell,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "FreeCell",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "All cards are visible. Use four temporary cells to open up moves.",
                layout: "Four columns receive seven cards and four receive six; every card is visible. Four reserve cells start empty.",
                stock: "There is no stock or waste; all 52 cards are in the opening deal.",
                tip: "Keep a cell or a column vacant rather than filling it just because you can.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    "Each free cell holds one card, and an empty column accepts any rank.",
                    "Available cells and empty columns determine how many cards can move together.",
                    "Once moved to a foundation, a card stays there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open information", "temporary cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIDER_1SUIT,
        factory: || spider(false),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Spider · One Suit",
            family: Family::Spider,
            rules: RuleText {
                summary: "Build same-suit runs from king to ace to clear them.",
                layout: "Ten columns hold 54 cards: six in each of the first four, then five in each remaining column. Only the top cards show. Both decks use one suit.",
                stock: "Deal one card per column only when every column is occupied. There are five rows, with no redeal.",
                tip: "Reveal buried cards and keep a spare column for untangling long runs.",
                objective: "Clear all eight complete king-to-ace runs.",
                moves: &[
                    "Build down by a single rank. Move a face-up descending run as a group.",
                    "Any movable card or run fits a gap; uncovering a hidden card turns it up.",
                    "Complete King-to-Ace runs leave the columns automatically.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["runs", "one suit", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: SPIDER_2SUIT,
        factory: || spider(true),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Spider · Two Suits",
            family: Family::Spider,
            rules: RuleText {
                summary: "Build runs of hearts or spades from king to ace.",
                layout: "Ten columns hold 54 cards, with six in each of the first four and five in each of the rest. Only the top cards are visible. Hearts and spades each appear in four copies per rank.",
                stock: "Deal a row of ten only when every column has a card. There are five rows and no redeal.",
                tip: "Try to put a card on its own suit if both placements reveal the same number of cards.",
                objective: "Clear all eight complete king-to-ace runs.",
                moves: &[
                    "Build downward by one rank regardless of suit. Ordinary group moves must be face up and in one suit.",
                    "A face-up mixed run can use the shortcut if each extra suited group has a spare empty column and no hidden card would be exposed.",
                    "Any movable card or run may fill a gap. Reveal a card when it is uncovered.",
                    "A single-suit King-to-Ace run clears automatically.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["runs", "two suits", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIDER_4SUIT,
        factory: || spider_with_profile(SpiderProfile::FourSuit),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Spider · Four Suits",
            family: Family::Spider,
            rules: RuleText {
                summary: "Build with all four suits and clear eight complete runs.",
                layout: "Two decks are split into ten columns and a stock. The first four columns hold six cards each; the rest hold five. Only the top cards show.",
                stock: "Five stock rows add one card to each column. Every column must be occupied before dealing; there is no redeal.",
                tip: "Do not bury a long suited run under an off-suit card unless it buys you something useful.",
                objective: "Clear all eight complete king-to-ace runs.",
                moves: &[
                    "Build downward by one rank regardless of suit. Ordinary group moves must be face up and in one suit.",
                    "A face-up mixed run can use the shortcut if each extra suited group has a spare empty column and no hidden card would be exposed.",
                    "Any movable card or run can fill a gap; uncovered cards turn face up.",
                    "Complete suited King-to-Ace runs clear automatically.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["runs", "four suits", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: THOUGHTFUL,
        factory: || thoughtful(DrawProfile::Three, Redeals::Unlimited),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Thoughtful",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Plan ahead with every tableau card in view.",
                layout: "The seven columns hold one through seven face-up cards. The stock remains hidden.",
                stock: "Turn up to three cards to the waste and play only the top card. You can recycle the waste after the stock empties.",
                tip: "Use the visible cards to choose which order to empty columns; you need not guess what is buried.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Choose an exposed descending run in alternating colours to move together.",
                    "You may bring a foundation’s top card back down if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "draw three"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: WHITEHEAD,
        factory: whitehead,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Whitehead",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build with matching colours and make the most of one stock pass.",
                layout: "Seven columns of one through seven cards start fully exposed. The remaining 24 cards are in the stock.",
                stock: "Turn one stock card at a time; only the top waste card can play. There is no redeal.",
                tip: "Put same-suit cards together when you can, so a packed group remains movable.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build downward within one colour. Ordinary group moves take only same-suit descending groups.",
                    "Move a mixed-suit run of one colour if spare columns let you move its same-suit packets separately.",
                    "An empty column accepts any exposed card or movable group.",
                    "Cards cannot be taken back from the foundations.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "same colour", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EASTHAVEN,
        factory: easthaven,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Easthaven",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build alternating runs as the stock covers the board in rows.",
                layout: "Seven columns open with three cards each, the top one showing. The other 31 form the stock.",
                stock: "Deal a face-up row straight onto the columns, including empty ones, from left to right. There are four full rows and a final row of three. No waste or redeal.",
                tip: "Move a useful exposed run before a stock row has a chance to cover it.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Move an ordered, exposed run between columns. Turn over any card you uncover.",
                    "You may bring a foundation’s top card back down if it fits a column.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "stock rows", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: YUKON,
        factory: yukon,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Yukon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move whole groups of exposed cards without putting them in order first.",
                layout: "The first column starts with one open card. The remaining six have one through six hidden cards and five open cards each.",
                stock: "There is no stock or waste; all cards start in the columns.",
                tip: "Use the loose group rule to reach buried cards, even when the moved cards are not in sequence.",
                objective: FOUNDATIONS,
                moves: &[
                    "Lift any face-up card with every card covering it, even if they are unordered.",
                    "Only the leading card has to fit: one rank lower and the opposite colour.",
                    "A King must lead a move into an empty column. Reveal any card you uncover.",
                    "You may bring a foundation’s top card back down if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "unordered groups", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RUSSIAN,
        factory: russian,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Russian Solitaire",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Carry exposed groups together and build down within a suit.",
                layout: "The first column holds one open card. The other columns have one through six hidden cards plus five open cards apiece.",
                stock: "There is no stock or waste; every card is dealt at the start.",
                tip: "Look for the same-suit parent of an exposed group before freeing an empty column.",
                objective: FOUNDATIONS,
                moves: &[
                    "Lift a face-up card with all cards above it, without reordering them.",
                    "The leading card must fit one rank lower in the same suit.",
                    "A King must lead a move into an empty column. Reveal any card you uncover.",
                    "You may bring a foundation’s top card back down if it fits a column.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "unordered groups", "same suit", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BAKERS,
        factory: bakers,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Baker’s Game",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build same-suit runs and use four cells to make room.",
                layout: "All cards are exposed across eight columns, with four empty reserve cells available at the start.",
                stock: "There is no stock or waste.",
                tip: "A spare cell is often more useful than one more card temporarily stored there.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build down in one suit; any rank can fill a vacancy.",
                    "Each reserve cell holds a single card. Available cells and columns limit group moves.",
                    "Once moved to a foundation, a card stays there.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["free cells", "foundations", "same suit"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EIGHT_OFF,
        factory: eight_off,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Eight Off",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Use eight cells and play one card at a time.",
                layout: "Each of eight columns begins with six open cards. Four of eight reserve cells are already filled.",
                stock: "There is no stock or waste.",
                tip: "Keep some cells free and leave an empty column available when you need to move a King.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time; build down in the same suit.",
                    "Only a King may fill a vacant column; each reserve cell can hold one card.",
                    "Cards cannot come back from foundations.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["free cells", "foundations", "same suit", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SEAHAVEN,
        factory: seahaven,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Seahaven Towers",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build within each suit across ten columns, with four reserve cells.",
                layout: "Ten columns each receive five exposed cards. The first two of four reserve cells hold the remaining cards.",
                stock: "There is no stock or waste.",
                tip: "Free an occupied cell early if you can; a King is the only way to reuse an empty column.",
                objective: FOUNDATIONS,
                moves: &[
                    "Play one card at a time and build down within a suit.",
                    "Any card may occupy a free cell, but only a King may fill an empty column.",
                    "Cards cannot come back from foundations.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["free cells", "foundations", "same suit", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIDERETTE,
        factory: || spider_with_profile(SpiderProfile::Spiderette),
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Spiderette",
            family: Family::Spider,
            rules: RuleText {
                summary: "Clear four suited runs on a seven-column, one-deck board.",
                layout: "One deck forms seven columns of one through seven cards. Each column shows only its top card, leaving 24 cards in the stock.",
                stock: "Every column must contain a card to deal. The first three rows place seven cards each; the final three cards go to the leftmost columns. There is no redeal.",
                tip: "Build suited groups and uncover the bottom of the longer columns before the last short row.",
                objective: "Clear four suited King-to-Ace runs.",
                moves: &[
                    "Build downward by one rank regardless of suit. Ordinary group moves must be face up and in one suit.",
                    "A face-up mixed run can use the shortcut if each extra suited group has a spare empty column and no hidden card would be exposed.",
                    "Any movable card or group may go into a gap. Cards you uncover turn face up.",
                    "Complete suited runs from King through Ace clear automatically.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["runs", "same suit", "stock rows", "one deck"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FORTY_THIEVES,
        factory: forty_thieves,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Forty Thieves",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Make room in ten columns and build eight foundations with two decks.",
                layout: "Deal four face-up cards to each of ten columns and leave the other 64 in the stock.",
                stock: "Turn one card onto the waste at a time; only its top card is playable and there are no redeals.",
                tip: "Keep a column open so you can rearrange blocked cards one at a time.",
                objective: "Move all 104 cards to the foundations.",
                moves: &[
                    "Each column begins with four exposed cards.",
                    "Move one card at a time, building downward in suit. Any card fits a gap.",
                    "Draw one card to the waste. You cannot recycle the stock.",
                    "Start each foundation with an Ace and build upward in that suit.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "same suit", "single card", "one pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: COPPER_GATE,
        factory: copper_gate,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Copper Gate",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Move alternating runs and open gates for Kings.",
                layout: "Deal four face-up cards to each of ten columns and leave the other 64 in the stock.",
                stock: "Turn one card onto the waste at a time; only its top card is playable and there are no redeals.",
                tip: "Clear a column when a King is ready to lead a new run.",
                objective: "Move all 104 cards to the foundations.",
                moves: &[
                    "Each column begins with four exposed cards.",
                    "Build down by alternating colour. Move matching runs. Only Kings can lead into gaps.",
                    "Draw one card to the waste. You cannot recycle the stock.",
                    "Start each foundation with an Ace and build upward in that suit.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "alternating", "kings", "one pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EVENING_STAR,
        factory: evening_star,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Evening Star",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up in suit. Move single cards.",
                layout: "3 holding cells. Deal across ten columns (1, 2, 3, 4, 3, 2, 1, 4, 3, 2 cards). Expose up to 2 per column.",
                stock: "Stock fills gaps automatically. Draw 2 at a time from 27 cards. No redeals.",
                tip: "Use the cells to uncover Kings and save the last open column for low cards.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up in suit.",
                    "Move single cards. Any card can lead into a space.",
                    "With no cards in the stock, an ordered suited group may move through enough spare spaces.",
                    "Stock fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "single card", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TURNING_MILL,
        factory: turning_mill,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Turning Mill",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) regardless of suit. Move single cards.",
                layout: "4 holding cells. Deal across ten columns (3, 2, 1, 2, 3, 4, 5, 4, 3, 2 cards). Expose up to 1 per column.",
                stock: "Stock fills gaps automatically. Draw 1 at a time from 23 cards. Two redeals.",
                tip: "Keep cells empty near the end. Columns close once the stock runs dry.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) regardless of suit.",
                    "Move single cards. Empty columns stay closed.",
                    "Stock fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "regardless of suit", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TWIN_FALLS,
        factory: twin_falls,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Twin Falls",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down by matching colour. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (1, 2, 3, 4, 5, 4, 3, 2, 1, 2 cards). Expose up to 2 per column.",
                stock: "Stock fills gaps automatically. Draw 3 at a time from 25 cards. One redeal.",
                tip: "Clear two columns in succession to change the next three-card draw.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build up or down by matching colour.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Stock fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SUN_VAULT,
        factory: sun_vault,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Sun Vault",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up by alternating colour. Move ordered runs.",
                layout: "1 holding cell. Deal across ten columns (1, 4, 2, 3, 1, 4, 2, 3, 1, 4 cards). Expose up to 2 per column.",
                stock: "Stock fills gaps automatically. Draw 2 at a time from 27 cards. One redeal.",
                tip: "Wait for the stock to run out before using an Ace to lead a new column.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up by alternating colour.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Stock fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "runs", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: HIDDEN_BROOK,
        factory: hidden_brook,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Hidden Brook",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down in suit. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (1, 2, 3, 4, 4, 3, 4, 3, 2, 1 cards). Expose up to 1 per column.",
                stock: "Stock fills gaps automatically. Draw 1 at a time from 25 cards. No redeals.",
                tip: "Clear the short columns to bring stock cards straight into play.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down in suit.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Stock fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: GARDEN_MAZE,
        factory: garden_maze,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Garden Maze",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down regardless of suit. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (3, 3, 1, 1, 3, 3, 1, 1, 3, 3 cards). Expose up to 2 per column.",
                stock: "Waste fills gaps automatically. Draw 3 at a time from 30 cards. No redeals.",
                tip: "Plan the next turn before moving a whole run. Only the waste can reopen a column.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up or down regardless of suit.",
                    "Move ordered runs. Empty columns stay closed.",
                    "Waste fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "regardless of suit", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ECHO_CHAMBER,
        factory: echo_chamber,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Echo Chamber",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) by matching colour. Move single cards.",
                layout: "1 holding cell. Deal across ten columns (5, 4, 3, 2, 1, 1, 2, 3, 4, 5 cards). All face up.",
                stock: "Waste fills gaps automatically. Draw 1 at a time from 22 cards. No redeals.",
                tip: "Time the refill to put a King into a gap without spending your one cell.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) by matching colour.",
                    "Move single cards. Kings lead into spaces.",
                    "Waste fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ARCHIPELAGO,
        factory: archipelago,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Archipelago",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down in suit. Move single cards.",
                layout: "4 holding cells. Deal across ten columns (1, 5, 1, 5, 1, 5, 1, 5, 1, 5 cards). Expose up to 1 per column.",
                stock: "Waste fills gaps automatically. Draw 2 at a time from 22 cards. Two redeals.",
                tip: "Empty the short islands first to pull useful pairs from the waste.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build up or down in suit.",
                    "Move single cards. Any card can lead into a space.",
                    "With no cards in the waste, an ordered suited group may move through enough spare spaces.",
                    "Waste fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "single card", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ROYAL_FOUNTAIN,
        factory: royal_fountain,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Royal Fountain",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up by matching colour. Move ordered runs.",
                layout: "3 holding cells. Deal across ten columns (4, 3, 2, 1, 1, 2, 3, 4, 5, 4 cards). Expose up to 2 per column.",
                stock: "Waste fills gaps automatically. Draw 3 at a time from 23 cards. One redeal.",
                tip: "Clear a column to bring the top waste card into play and reveal the one beneath.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up by matching colour.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Waste fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPRING_WELL,
        factory: spring_well,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Spring Well",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by alternating colour. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (1, 2, 3, 4, 4, 3, 2, 1, 2, 3 cards). Expose up to 1 per column.",
                stock: "Waste fills gaps automatically. Draw 1 at a time from 27 cards. No redeals.",
                tip: "Wait for a useful waste card before moving the last card out of a column.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down by alternating colour.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Waste fills gaps first. Park a column or waste card in a cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: AUTUMN_LOOP,
        factory: autumn_loop,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Autumn Loop",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) by alternating colour. Move single cards.",
                layout: "2 holding cells. Deal across ten columns (3, 4, 5, 4, 3, 3, 4, 5, 4, 3 cards). Expose up to 2 per column.",
                stock: "Deal 14 stock cards in rows of ten, left to right. Fill gaps before dealing.",
                tip: "Keep a cell available to fill a gap. The last row lands on four columns.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) by alternating colour.",
                    "Move single cards. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "single card", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DAWN_CHORUS,
        factory: dawn_chorus,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Dawn Chorus",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up by matching colour. Move single cards.",
                layout: "3 holding cells. Deal across ten columns (2, 3, 2, 3, 2, 3, 2, 3, 2, 3 cards). Expose up to 1 per column.",
                stock: "Deal 27 stock cards in rows of ten, left to right. Gaps allowed.",
                tip: "Uncover the three-card piles first and save cells for the last seven cards.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up by matching colour.",
                    "Move single cards. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "single card", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RIVER_JUNCTION,
        factory: river_junction,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "River Junction",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down regardless of suit. Move single cards.",
                layout: "1 holding cell. Deal across ten columns (1, 1, 2, 2, 3, 3, 2, 2, 1, 1 cards). Expose up to 2 per column.",
                stock: "Deal 34 stock cards in rows of ten, left to right. Fill gaps before dealing.",
                tip: "Use either neighbour of a rank to keep every column occupied before dealing.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up or down regardless of suit.",
                    "Move single cards. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "regardless of suit", "single card", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SLATE_QUARRY,
        factory: slate_quarry,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Slate Quarry",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down in suit. Move single cards.",
                layout: "4 holding cells. Deal across ten columns (4, 4, 4, 4, 2, 2, 4, 4, 4, 4 cards). Expose up to 1 per column.",
                stock: "Deal 16 stock cards in rows of ten, left to right. Gaps allowed.",
                tip: "Dig into the deep columns while a new row can still refill the short ones.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down in suit.",
                    "Move single cards. Empty columns stay closed.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "single card", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SPIRAL_COURT,
        factory: spiral_court,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Spiral Court",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) in suit. Move ordered runs.",
                layout: "3 holding cells. Deal across ten columns (2, 2, 2, 3, 3, 3, 3, 2, 2, 2 cards). All face up.",
                stock: "Deal 28 stock cards in rows of ten, left to right. Fill gaps before dealing.",
                tip: "Move a suited run through an Ace and onto a King to free space for a row.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) in suit.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "runs", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KINGS_FERRY,
        factory: kings_ferry,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Kings Ferry",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up regardless of suit. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (4, 3, 2, 1, 1, 2, 1, 2, 3, 4 cards). Expose up to 1 per column.",
                stock: "Deal 29 stock cards in rows of ten, left to right. Gaps allowed.",
                tip: "Ferry Kings to their homes before dealing more cards onto the columns.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up regardless of suit.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "regardless of suit", "runs", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: STONE_ORCHARD,
        factory: stone_orchard,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Stone Orchard",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by matching colour. Move ordered runs.",
                layout: "4 holding cells. Deal across ten columns (3, 3, 3, 3, 3, 3, 3, 3, 3, 3 cards). Expose up to 2 per column.",
                stock: "Deal 22 stock cards in rows of ten, left to right. Gaps allowed.",
                tip: "Keep a King ready or wait for the next row to seed a bare column.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down by matching colour.",
                    "Move ordered runs. Kings lead into spaces.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "runs", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CROSSCURRENT,
        factory: crosscurrent,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Crosscurrent",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down by alternating colour. Move ordered runs.",
                layout: "1 holding cell. Deal across ten columns (3, 1, 2, 4, 3, 1, 2, 4, 3, 1 cards). Expose up to 1 per column.",
                stock: "Deal 28 stock cards in rows of ten, left to right. Gaps allowed.",
                tip: "Weave a run in both directions before the next row covers it.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build up or down by alternating colour.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "runs", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SUNRISE_RIDGE,
        factory: sunrise_ridge,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Sunrise Ridge",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up in suit. Move ordered runs.",
                layout: "3 holding cells. Deal across ten columns (1, 2, 3, 4, 5, 5, 4, 3, 2, 1 cards). Expose up to 2 per column.",
                stock: "Deal 22 stock cards in rows of ten, left to right. Fill gaps before dealing.",
                tip: "Move low cards out of the cells to fill gaps before the next row.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up in suit.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "runs", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RAINFALL,
        factory: rainfall,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Rainfall",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by alternating colour. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (2, 2, 2, 2, 2, 2, 2, 2, 2, 2 cards). Expose up to 1 per column.",
                stock: "Deal 32 stock cards in rows of ten, left to right. Gaps allowed.",
                tip: "Clear space for the last two cards in the first two columns.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down by alternating colour.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Park a column card in each free cell.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "runs", "deal rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: AMBER_LOCK,
        factory: amber_lock,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Amber Lock",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) by matching colour. Move ordered runs.",
                layout: "1 holding cell. Deal across ten columns (4, 1, 4, 1, 4, 1, 4, 1, 4, 1 cards). Expose up to 1 per column.",
                stock: "Draw 1 at a time from 27 cards. One redeal.",
                tip: "Keep the single cell open until a King is ready to unlock a column.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) by matching colour.",
                    "Move ordered runs. Kings lead into spaces.",
                    "Park a column or waste card in a free cell. Draw 1 at a time from 27 cards. One redeal.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: NORTH_WIND,
        factory: north_wind,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "North Wind",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up by alternating colour. Move single cards.",
                layout: "4 holding cells. Deal across ten columns (6, 5, 4, 3, 2, 1, 1, 2, 3, 4 cards). Expose up to 3 per column.",
                stock: "Draw 2 at a time from 21 cards. One redeal.",
                tip: "Move a covered King into view before committing the last holding cell.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up by alternating colour.",
                    "Move single cards. Any card can lead into a space.",
                    "Park a column or waste card in a free cell. Draw 2 at a time from 21 cards. One redeal.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "single card", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: REDWOOD_TRAIL,
        factory: redwood_trail,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Redwood Trail",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by matching colour. Move single cards.",
                layout: "3 holding cells. Deal across ten columns (2, 2, 2, 4, 4, 4, 4, 2, 2, 2 cards). Expose up to 1 per column.",
                stock: "Draw 2 at a time from 24 cards. Two redeals.",
                tip: "Empty cells matter most late in the deal when several columns have closed.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down by matching colour.",
                    "Move single cards. Empty columns stay closed.",
                    "Park a column or waste card in a free cell. Draw 2 at a time from 24 cards. Two redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "single card", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CROWN_RELAY,
        factory: crown_relay,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Crown Relay",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down regardless of suit. Move ordered runs.",
                layout: "2 holding cells. Deal across ten columns (5, 4, 3, 2, 1, 2, 3, 4, 5, 6 cards). Expose up to 2 per column.",
                stock: "Draw 3 at a time from 17 cards. No redeals.",
                tip: "Turn a run back toward a King to make it easier to reach the foundations.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up or down regardless of suit.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Park a column or waste card in a free cell. Draw 3 at a time from 17 cards. No redeals.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "regardless of suit", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SILVER_SPIRE,
        factory: silver_spire,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Silver Spire",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) in suit. Move single cards.",
                layout: "2 holding cells. Deal across ten columns (1, 1, 2, 2, 3, 3, 4, 4, 5, 5 cards). Expose up to 1 per column.",
                stock: "Draw 1 at a time from 22 cards. Two redeals.",
                tip: "A King can sit on an Ace of its suit. Use the cells to separate them later.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) in suit.",
                    "Move single cards. Any card can lead into a space.",
                    "Park a column or waste card in a free cell. Draw 1 at a time from 22 cards. Two redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: THREE_KEYS,
        factory: three_keys,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Three Keys",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down regardless of suit. Move single cards.",
                layout: "3 holding cells. Deal across ten columns (5, 4, 3, 2, 1, 2, 3, 4, 5, 4 cards). Expose up to 2 per column.",
                stock: "Draw 1 at a time from 19 cards. No redeals.",
                tip: "Use the three cells to free a King before you open a space.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down regardless of suit.",
                    "Move single cards. Kings lead into spaces.",
                    "Park a column or waste card in a free cell. Draw 1 at a time from 19 cards. No redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "regardless of suit", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: LANTERN_WALK,
        factory: lantern_walk,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Lantern Walk",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) by alternating colour. Move ordered runs.",
                layout: "1 holding cell. Deal across ten columns (1, 2, 3, 4, 5, 5, 4, 3, 2, 1 cards). Expose up to 1 per column.",
                stock: "Draw 3 at a time from 22 cards. One redeal.",
                tip: "Park a waste card in the cell to change which cards surface on the second pass.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) by alternating colour.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Park a column or waste card in a free cell. Draw 3 at a time from 22 cards. One redeal.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by alternating colour", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: GLASS_ARCADE,
        factory: glass_arcade,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Glass Arcade",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down by matching colour. Move single cards.",
                layout: "4 holding cells. Deal across ten columns (4, 2, 4, 2, 4, 2, 4, 2, 4, 2 cards). All face up.",
                stock: "Draw 2 at a time from 22 cards. One redeal.",
                tip: "Keep low cards accessible. A cleared column cannot replace a holding cell.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build up or down by matching colour.",
                    "Move single cards. Empty columns stay closed.",
                    "Park a column or waste card in a free cell. Draw 2 at a time from 22 cards. One redeal.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "by matching colour", "single card", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KINGFISHER,
        factory: kingfisher,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Kingfisher",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up in suit. Move ordered runs.",
                layout: "1 holding cell. Deal across ten columns (4, 3, 2, 1, 2, 2, 1, 2, 3, 4 cards). Expose up to 1 per column.",
                stock: "Draw 1 at a time from 28 cards. One redeal.",
                tip: "Keep the lone cell free for a King buried beneath a low card.",
                objective: "Build four suited foundations from King down to Ace.",
                moves: &[
                    "Build up in suit.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Park a column or waste card in a free cell. Draw 1 at a time from 28 cards. One redeal.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: POCKET_PARADE,
        factory: pocket_parade,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Pocket Parade",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down in suit. Move single cards.",
                layout: "2 holding cells. Deal across ten columns (3, 3, 3, 3, 3, 3, 3, 3, 3, 3 cards). All face up.",
                stock: "Draw 1 at a time from 22 cards. No redeals.",
                tip: "Leave a cell open to free the next foundation card.",
                objective: "Build four suited foundations from Ace up to King.",
                moves: &[
                    "Build down in suit.",
                    "Move single cards. Any card can lead into a space.",
                    "Park a column or waste card in a free cell. Draw 1 at a time from 22 cards. No redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["holding cells", "in suit", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: MIRROR_HALL,
        factory: mirror_hall,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Mirror Hall",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up by alternating colour. Move ordered runs.",
                layout: "Deal across ten columns (6, 6, 6, 4, 4, 4, 4, 6, 6, 6 cards). Expose up to 3 per column.",
                stock: "Draw 3 at a time from 52 cards. One redeal.",
                tip: "Build upward in alternating colours to expose the Kings for the descending foundations.",
                objective: "Build eight suited foundations from King down to Ace.",
                moves: &[
                    "Build up by alternating colour.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Draw 3 at a time from 52 cards. One redeal.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "by alternating colour", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SNOW_BRIDGE,
        factory: snow_bridge,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Snow Bridge",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by alternating colour. Move ordered runs.",
                layout: "Deal across ten columns (6, 5, 4, 3, 2, 1, 2, 3, 4, 5 cards). Expose up to 1 per column.",
                stock: "Draw 1 at a time from 69 cards. Two redeals.",
                tip: "Avoid closing short columns until their last card can reach a foundation.",
                objective: "Build eight suited foundations from Ace up to King.",
                moves: &[
                    "Build down by alternating colour.",
                    "Move ordered runs. Empty columns stay closed.",
                    "Draw 1 at a time from 69 cards. Two redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "by alternating colour", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: HARBOR_LIGHTS,
        factory: harbor_lights,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Harbor Lights",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down in suit. Move ordered runs.",
                layout: "Deal across ten columns (3, 5, 3, 5, 3, 5, 3, 5, 3, 5 cards). Expose up to 3 per column.",
                stock: "Draw 2 at a time from 64 cards. Two redeals.",
                tip: "Reverse direction within a suited run to free an outer card.",
                objective: "Build eight suited foundations from Ace up to King.",
                moves: &[
                    "Build up or down in suit.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Draw 2 at a time from 64 cards. Two redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "in suit", "runs", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: HIGH_MEADOW,
        factory: high_meadow,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "High Meadow",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up regardless of suit. Move single cards.",
                layout: "Deal across ten columns (7, 6, 5, 4, 3, 2, 3, 4, 5, 6 cards). Expose up to 1 per column.",
                stock: "Draw 1 at a time from 59 cards. One redeal.",
                tip: "Expose the long columns first and keep low cards ready for a new climb.",
                objective: "Build eight suited foundations from King down to Ace.",
                moves: &[
                    "Build up regardless of suit.",
                    "Move single cards. Any card can lead into a space.",
                    "Draw 1 at a time from 59 cards. One redeal.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "regardless of suit", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TIDAL_RING,
        factory: tidal_ring,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Tidal Ring",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down (King on Ace allowed) regardless of suit. Move ordered runs.",
                layout: "Deal across ten columns (5, 5, 5, 5, 5, 5, 5, 5, 5, 5 cards). All face up.",
                stock: "Draw 1 at a time from 54 cards. No redeals.",
                tip: "Loop a King onto an Ace to clear a longer run before splitting it.",
                objective: "Build eight suited foundations from Ace up to King.",
                moves: &[
                    "Build down (King on Ace allowed) regardless of suit.",
                    "Move ordered runs. Kings lead into spaces.",
                    "Draw 1 at a time from 54 cards. No redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "regardless of suit", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: PAINTED_STEPS,
        factory: painted_steps,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Painted Steps",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by matching colour. Move ordered runs.",
                layout: "Deal across ten columns (1, 2, 3, 4, 5, 6, 7, 6, 5, 4 cards). Expose up to 2 per column.",
                stock: "Draw 3 at a time from 61 cards. Two redeals.",
                tip: "Uncover the seventh card before spending your last open column.",
                objective: "Build eight suited foundations from Ace up to King.",
                moves: &[
                    "Build down by matching colour.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Draw 3 at a time from 61 cards. Two redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "by matching colour", "runs", "draw 3"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: MOON_LADDER,
        factory: moon_ladder,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Moon Ladder",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up by matching colour. Move ordered runs.",
                layout: "Deal across ten columns (5, 4, 3, 2, 2, 3, 4, 5, 6, 6 cards). Expose up to 2 per column.",
                stock: "Draw 2 at a time from 64 cards. One redeal.",
                tip: "Reserve an Ace for the first space. Reveal the deepest stacks early.",
                objective: "Build eight suited foundations from King down to Ace.",
                moves: &[
                    "Build up by matching colour.",
                    "Move ordered runs. Aces lead into spaces.",
                    "Draw 2 at a time from 64 cards. One redeal.",
                    "Build foundations by suit from King down to Ace.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "by matching colour", "runs", "draw 2"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SWITCHBACK,
        factory: switchback,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Switchback",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down by alternating colour. Move single cards.",
                layout: "Deal across ten columns (2, 3, 4, 5, 6, 6, 5, 4, 3, 2 cards). All face up.",
                stock: "Draw 1 at a time from 64 cards. No redeals.",
                tip: "Use a higher card as a bridge to uncover a lower one.",
                objective: "Build eight suited foundations from Ace up to King.",
                moves: &[
                    "Build up or down by alternating colour.",
                    "Move single cards. Any card can lead into a space.",
                    "Draw 1 at a time from 64 cards. No redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "by alternating colour", "single card", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SILK_ROAD,
        factory: silk_road,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Silk Road",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down in suit. Move ordered runs.",
                layout: "Deal across ten columns (4, 4, 4, 4, 4, 4, 4, 4, 4, 4 cards). All face up.",
                stock: "Draw 1 at a time from 64 cards. No redeals.",
                tip: "Save a space to separate two runs of different suits.",
                objective: "Build eight suited foundations from Ace up to King.",
                moves: &[
                    "Build down in suit.",
                    "Move ordered runs. Any card can lead into a space.",
                    "Draw 1 at a time from 64 cards. No redeals.",
                    "Build foundations by suit from Ace up to King.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "in suit", "runs", "draw 1"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: STREETS_AND_ALLEYS,
        factory: streets_and_alleys,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Streets and Alleys",
            family: Family::Other,
            rules: RuleText {
                summary: "Build down by rank and move only one exposed card at a time.",
                layout: "Eight columns hold all 52 cards face up: seven in each of the first four, six in each of the last four. The four foundations start empty.",
                stock: "There is no stock, waste or redeal.",
                tip: "Free a column when you can; its empty space can hold any exposed card.",
                objective: FOUNDATIONS,
                moves: &[
                    "An ordinary move takes the top card. Drag a linked stack if spare columns can hold the separate steps.",
                    "Build columns down one rank at a time, regardless of suit or colour.",
                    "Any exposed card can fill an empty column.",
                    "Start a foundation with an ace, then build up in the same suit. Cards cannot move back from foundations.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "single card", "open tableau", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SIMPLE_SIMON,
        factory: simple_simon,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Simple Simon",
            family: Family::Spider,
            rules: RuleText {
                summary: "Build down by rank, then assemble four full runs in suit.",
                layout: "All 52 cards start face up in ten columns, with heights 8, 8, 8, 7, 6, 5, 4, 3, 2 and 1.",
                stock: "There is no stock or redeal. Completed runs are set aside automatically.",
                tip: "When a run changes suit, each extra suited group needs a spare empty column. The destination does not count as spare.",
                objective: "Complete one descending King-to-Ace run in each suit.",
                moves: &[
                    "Build one rank down regardless of suit. A King cannot be placed on an Ace.",
                    "Move one exposed card or a descending group in one suit.",
                    "Move a descending mixed run as a shortcut when it can be taken apart and reassembled using spare empty columns.",
                    "Fill an empty column with any exposed card or a valid group.",
                    "A complete exposed King-to-Ace run in one suit is removed automatically; it cannot be moved back.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["one deck", "suited runs", "open tableau", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: AUSTRALIAN_PATIENCE,
        factory: australian_patience,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Australian Patience",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move open packets even when the cards inside them are out of sequence.",
                layout: "Seven columns start with four open cards each. The 24 remaining cards form the stock; the waste and foundations start empty.",
                stock: "Draw one card onto the waste at a time. Only its top card is playable, and the stock is not recycled.",
                tip: "Keep an empty column for a King, and think twice before burying a useful waste card.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move a face-up tableau card together with every card covering it. The packet does not need to be ordered or in one suit.",
                    "The first card in the packet must be one rank below the destination card and match its suit.",
                    "Only a King or a packet led by a King can fill an empty column.",
                    "Move a single top card from the tableau or waste to a matching foundation. Cards do not return from foundations.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "unordered groups", "same suit", "one pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ALASKA,
        factory: alaska,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Alaska",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build one rank higher or lower in the same suit.",
                layout: "The first column holds one open card. The next six hold one through six hidden cards, with five open cards on each.",
                stock: "All 52 cards start in the tableau; there is no stock or waste.",
                tip: "Look in both directions for a move that uncovers a hidden card.",
                objective: FOUNDATIONS,
                moves: &[
                    "Pick an exposed card and carry every card above it, regardless of their order or suits.",
                    "The first card in the packet must be one rank higher or lower in the same suit. Ace and King do not connect.",
                    "Only a King or a packet led by a King can fill an empty column. Reveal any hidden card left uncovered.",
                    "Send single top cards to ascending suit foundations. Cards do not return from foundations.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["foundations", "unordered groups", "same suit", "both directions", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DOUBLE_KLONDIKE,
        factory: double_klondike,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::NineCompact),
                ..DesktopProfile::DEFAULT
            },
            name: "Double Klondike",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Play with two decks, building eight foundations in suit.",
                layout: "Nine columns hold one through nine cards with only their tips open. The remaining 59 cards form the stock.",
                stock: "Draw one card at a time onto the waste. When the stock runs out, the waste may be recycled once.",
                tip: "Keep both foundation piles of a suit within reach so either copy of its next card has a home.",
                objective: "Build eight foundations from Ace through King, two in each suit.",
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Carry an exposed descending run in alternating colours, or play just the top card of the waste.",
                    "Start an empty foundation with any Ace, then build up in that suit. The other Ace of that suit starts a separate foundation.",
                    "Turn up any hidden card you uncover. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating colors", "draw one", "one redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: THIRTEENS,
        factory: thirteens,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TenDiscard),
                ..DesktopProfile::DEFAULT
            },
            name: "Thirteens",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Make 13 with two cards, or remove a King by itself.",
                layout: "Ten slots start with a single open card each. The other 42 cards wait face down in the reserve.",
                stock: "The reserve replaces removed cards immediately; it is not drawn from by hand.",
                tip: "Ace counts as 1, Jack as 11 and Queen as 12. Suits do not affect a match.",
                objective: "Discard the entire deck.",
                moves: &[
                    "Select two cards that add up to 13, or drag one onto the other.",
                    "Click or activate a King to discard it on its own.",
                    "Once the reserve is empty, vacated slots stay empty.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["pairs", "sum 13", "automatic refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EMPEROR,
        factory: emperor,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Emperor",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down in alternating colours, moving one card at a time.",
                layout: "Each of ten columns starts with three hidden cards below one exposed card. The 64 undealt cards become the stock.",
                stock: "Draw one card to the waste. There is no redeal.",
                tip: "Clear a column to make space for a single card of any rank.",
                objective: "Complete all eight foundations, from Ace to King in suit.",
                moves: &[
                    "Play the top card of a tableau column or the waste. An exposed alternating run can be transferred as a shortcut if each extra card has a spare empty column.",
                    "Build tableau columns down by one rank, alternating red and black; turn up newly uncovered cards.",
                    "Start a foundation with an Ace and build it in suit. Either copy can start a separate foundation.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "alternating colors", "single cards", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: RANK_AND_FILE,
        factory: rank_and_file,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Rank and File",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move packed runs between ten columns while uncovering the hidden cards.",
                layout: "Each column holds three face-down cards under one face-up card. Two decks supply eight empty foundations and 64 cards in the stock.",
                stock: "Draw one card onto the waste each time. The stock is used once.",
                tip: "A clear column can hold any properly ordered run, not just one starting with a King.",
                objective: "Complete all eight foundations from Ace through King in suit.",
                moves: &[
                    "Build columns downward by one rank in alternating colours. Carry an exposed run if every card follows that order.",
                    "Any single playable card or ordered run can fill a gap. Newly uncovered tableau cards turn face up.",
                    "Play only the top waste card. Move cards to foundations singly, starting with an Ace and continuing in its suit.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating colors", "group moves", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: SCORPION,
        factory: scorpion,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenNumbered),
                ..DesktopProfile::DEFAULT
            },
            name: "Scorpion",
            family: Family::Spider,
            rules: RuleText {
                summary: "Carry any exposed tail, even when the cards in it are out of order.",
                layout: "Seven columns hold seven cards each. Only the first four columns hide their bottom three cards.",
                stock: "The three stock cards are dealt together onto the three leftmost columns. There is only one stock deal.",
                tip: "Uncover a hidden card when you can; a misplaced card can pin a whole column.",
                objective: "Clear all four suits by building a descending King-to-Ace run in each suit.",
                moves: &[
                    "Move any exposed card with every card covering it. The two joining cards must be consecutive and of the same suit.",
                    "Only a King, alone or heading an exposed tail, can start an empty column.",
                    "Newly uncovered cards turn face up, and a completed suited run is set aside automatically.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["unordered groups", "same suit", "single stock row", "auto collection"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: FOURTEEN_OUT,
        factory: fourteen_out,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TwelveDiscard),
                ..DesktopProfile::DEFAULT
            },
            name: "Fourteen Out",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Clear an open deck by pairing cards whose ranks add to 14.",
                layout: "Twelve open piles hold the whole deck. The four leftmost piles each have one more card than the other eight.",
                stock: "There is no stock and no replacement after a match.",
                tip: "Either pair two Sevens or use complementary ranks, such as Ace and King. Suits are irrelevant.",
                objective: "Discard all 52 cards in 26 pairs.",
                moves: &[
                    "Match only the top cards of two different piles.",
                    "Count Ace as 1, Jack as 11, Queen as 12 and King as 13.",
                    "No card can be discarded alone. Clearing a pile leaves it empty.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["pairs", "sum 14", "no stock", "all visible"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BATSFORD,
        factory: batsford,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TenReserve),
                ..DesktopProfile::DEFAULT
            },
            name: "Batsford",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build with two decks and park extra Kings in a three-card reserve.",
                layout: "Ten columns start with one to ten cards, only their tips exposed. There are eight empty foundations, a King's reserve, and 49 stock cards.",
                stock: "Draw one to the waste each time. The stock cannot be recycled.",
                tip: "The last King stored is the first one you can take out. Keep that in mind when choosing which King to park.",
                objective: "Build eight foundations from Ace through King in suit.",
                moves: &[
                    "Build columns downward in alternating colours; a correctly packed exposed run can move together. Only a King can head an empty column.",
                    "Store up to three single Kings from tableau or waste in the reserve. Only its top King is playable, to a column or foundation.",
                    "Start a foundation with an Ace and follow it with the next rank in the same suit.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "alternating colors", "king reserve", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: FORTY_AND_EIGHT,
        factory: forty_and_eight,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::EightCompact),
                ..DesktopProfile::DEFAULT
            },
            name: "Forty and Eight",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build suited foundations with eight open columns and one stock recycle.",
                layout: "Two decks supply eight columns of five open cards each. The 64 undealt cards become the stock.",
                stock: "Draw one to the waste each time. You can turn the waste back into the stock once.",
                tip: "Keep available low cards accessible so you can bring both foundations of the same suit into play.",
                objective: "Complete eight suited foundations from Ace through King.",
                moves: &[
                    "Move one top card at a time from the tableau or waste.",
                    "Build a column downward in its current suit. An empty column can start with any single card.",
                    "Aces start separate foundations. Each pile continues upward in the suit of its own Ace.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "same suit", "single cards", "one redeal"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: FLOWER_GARDEN,
        factory: flower_garden,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::ReserveRows),
                ..DesktopProfile::DEFAULT
            },
            name: "Flower Garden",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build four foundations with help from a bouquet of sixteen open cards.",
                layout: "Six open columns hold six cards each. The rest are available individually in the bouquet.",
                stock: "There is no stock or waste; every card starts visible.",
                tip: "The bouquet never refills. Keep a useful card there until you know where you want it.",
                objective: "Build an Ace-to-King foundation for each suit.",
                moves: &[
                    "Play only the top card of a tableau column, or select any remaining bouquet card.",
                    "Build a column downward by one rank in any suit. Any single card can start a vacant column.",
                    "Build the foundations up in suit. No card may be returned to the bouquet.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["bouquet", "open tableau", "single cards", "no stock"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: FAN,
        factory: fan,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "Fan",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four foundations from eighteen open fans, without redeals.",
                layout: "Seventeen fans start with three cards and the last starts with one.",
                stock: "There is no stock and the fans are never redealt.",
                tip: "A freed fan can hold a King and expose the card beneath it in its old fan.",
                objective: "Move all 52 cards onto four suited Ace-to-King foundations.",
                moves: &[
                    "Only the top card of a fan can move.",
                    "Inside a fan, build down by one rank in the same suit. Only a King can fill a vacancy.",
                    "Build each foundation up in suit from Ace. Its cards stay there.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["fans", "open tableau", "same suit", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SHAMROCKS,
        factory: shamrocks,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "Shamrocks",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four foundations while working within a three-card limit on each fan.",
                layout: "Seventeen fans start with three open cards, and one with a single card. Kings start at the bottom of their fan.",
                stock: "There is no stock and no redeal.",
                tip: "Keep enough nonempty fans to rearrange cards, since an emptied fan is gone for good.",
                objective: "Move all 52 cards onto four suited Ace-to-King foundations.",
                moves: &[
                    "Only the top card of a fan can move.",
                    "Add a card one rank higher or lower to a nonempty fan of fewer than three cards. Suit does not matter, and Ace and King do not connect.",
                    "Build each foundation up in suit from Ace.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "three card cap", "open tableau", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: WILDFLOWER,
        factory: wildflower,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::ReserveRows),
                ..DesktopProfile::DEFAULT
            },
            name: "Wildflower",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build four foundations with a bouquet, and move suited runs between columns.",
                layout: "Six columns each start with six open cards. Sixteen more sit one by one in the bouquet.",
                stock: "There is no stock or waste.",
                tip: "For a descending mixed run, leave one spare empty column per extra suited group. The destination does not count as spare.",
                objective: "Move all 52 cards to their suited Ace-to-King foundations.",
                moves: &[
                    "Build columns down one rank in any suit. An empty column accepts any single card or legal run.",
                    "Move a descending same-suit sequence as one unit between columns.",
                    "The mixed-run shortcut moves a descending run if ordinary moves can take it apart and reassemble it using spare empty columns.",
                    "Any card in the bouquet can move on its own. Foundations take single cards, and no card moves back to the bouquet.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["bouquet", "open tableau", "suited runs", "no stock"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: BAKERS_DOZEN,
        factory: bakers_dozen,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::ThirteenHomes),
                ..DesktopProfile::DEFAULT
            },
            name: "Baker's Dozen",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four suited foundations from thirteen columns with no spare cells.",
                layout: "Each column begins with four open cards. Kings sit at the bottom of their own column.",
                stock: "The whole deck is on the table from the start. There is no stock or redeal.",
                tip: "Look at the cards already visible under a column before covering its top card.",
                objective: "Move all 52 cards to their suited Ace-to-King foundations.",
                moves: &[
                    "Only the exposed top card of a column can move.",
                    "Build a column downward by one rank, regardless of suit. An empty column cannot be refilled.",
                    "Place Aces on the foundations and build each up in suit through King.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["thirteen columns", "open tableau", "singles", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FORECELL,
        factory: forecell,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::Cells),
                ..DesktopProfile::DEFAULT
            },
            name: "ForeCell",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build four foundations with all four holding cells occupied at the start.",
                layout: "Eight columns hold six open cards each, and every cell starts with one card.",
                stock: "The entire deck starts face up on the board, with no stock or redeal.",
                tip: "Free a cell early to make moving ordered runs possible.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Build columns downward by one rank, alternating red and black.",
                    "Only a King or a legal King-led run can fill an empty column.",
                    "An ordered run may contain one more card than the number of empty cells. Empty columns never increase that limit.",
                    "Cells hold one card at a time, and foundations take single cards in suit.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["filled cells", "king vacancies", "alternating colors", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: MONTE_CARLO,
        factory: monte_carlo,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::FiveByFive),
                ..DesktopProfile::DEFAULT
            },
            name: "Monte Carlo",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Pair neighboring cards of equal rank, and choose when to close the gaps.",
                layout: "The grid starts with twenty-five open cards across five rows, with twenty-seven more in stock.",
                stock: "Use Fill (the stock slot or D) to slide cards into the first gaps in reading order, then deal new cards at the end. You can consolidate even after the stock runs out.",
                tip: "Filling early can create a different set of neighbors. Look at the gaps before clearing them.",
                objective: "Discard all 52 cards in matching pairs.",
                moves: &[
                    "Select or drag together two equal ranks touching side-to-side, above and below, or across a corner.",
                    "The last card in a row does not touch the first card of the next row.",
                    "You may Fill while a pair still exists, but not if filling would leave the board unchanged.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["equal ranks", "grid", "pairs", "fill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ACES_SQUARE,
        factory: aces_square,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Aces Square",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Match non-Aces of the same suit in a shared row or column.",
                layout: "Sixteen open cards fill a four-by-four grid; the other thirty-six start in stock.",
                stock: "The stock fills the exact two spaces just cleared, in reading order. There is no manual draw or redeal.",
                tip: "A match can span a gap or another card as long as it stays in one row or column.",
                objective: "Discard forty-eight cards, leaving just the four Aces.",
                moves: &[
                    "Select or drag together two non-Aces of the same suit in the same row or column.",
                    "Diagonals do not count and Aces stay on the grid.",
                    "Once the stock is empty, the gaps stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["same suit", "pairing grid", "automatic refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: NEIGHBOUR,
        factory: neighbour,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::FiveByFive),
                ..DesktopProfile::DEFAULT
            },
            name: "Neighbour",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Remove neighboring cards that add up to thirteen, or a King by itself.",
                layout: "The starting grid has twenty-five open cards across five rows, with twenty-seven in stock.",
                stock: "After each removal, survivors slide forward in reading order and stock fills the spaces at the end. There is no manual draw or redeal.",
                tip: "A lone King can change which cards touch, even when the stock has run out.",
                objective: "Discard all fifty-two cards.",
                moves: &[
                    "Pair cards totaling thirteen that touch by an edge or corner. Suit does not matter.",
                    "Ace is one, Jack eleven and Queen twelve. Remove a King on its own.",
                    "The last card of one row does not touch the first card of the next row.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["sum thirteen", "neighbors", "automatic compaction"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ELEVENS,
        factory: elevens,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Elevens",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Remove pairs adding to eleven or a Jack, Queen and King together.",
                layout: "Nine open cards begin in a three-by-three grid, with forty-three in stock.",
                stock: "The stock fills the exact spaces just cleared in reading order. There is no manual draw or redeal.",
                tip: "Click a card or press Space on it to toggle its selection. Press Esc to clear all marks.",
                objective: "Discard all fifty-two cards.",
                moves: &[
                    "Select two number cards adding to eleven. Ace counts as one; the largest number card is ten.",
                    "Instead choose one Jack, one Queen and one King of any suits.",
                    "Click the discard pile or press Enter to remove the selected group together.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["group selection", "arithmetic", "automatic refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TENS,
        factory: tens,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Tens",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Remove pairs adding to ten or a quartet of the same high rank.",
                layout: "Thirteen open cards start on the grid, with thirty-nine in stock.",
                stock: "The stock fills the exact spaces just cleared in reading order. There is no manual draw or redeal.",
                tip: "Click a card or press Space on it to toggle its selection. Press Esc to clear all marks.",
                objective: "Discard all fifty-two cards.",
                moves: &[
                    "Select two cards ranked Ace through Nine adding to ten.",
                    "For tens and court cards, choose all four of one rank. Mixed ranks cannot form a quartet.",
                    "Click the discard pile or press Enter to remove the selected group together.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["group selection", "arithmetic", "automatic refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FIFTEENS,
        factory: fifteens,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Fifteens",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Remove number-card groups adding to fifteen or a quartet of equal high cards.",
                layout: "Sixteen open cards start in a four-by-four grid, with thirty-six in stock.",
                stock: "The stock fills the exact spaces just cleared in reading order. There is no manual draw or redeal.",
                tip: "Click a card or press Space on it to toggle its selection. Press Esc to clear all marks.",
                objective: "Discard all fifty-two cards.",
                moves: &[
                    "Choose any two to nine Ace-through-Nine cards adding to fifteen.",
                    "Tens and court cards belong only in four-card sets of a single rank.",
                    "Click the discard pile or press Enter to remove the selected group together.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["group selection", "arithmetic", "automatic refill"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: NESTOR,
        factory: nestor,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::ReserveStrip),
                ..DesktopProfile::DEFAULT
            },
            name: "Nestor",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Find equal ranks among eight columns and four independent reserve cards.",
                layout: "Each column has six open cards with no repeated rank. Four other cards start individually available in the reserve.",
                stock: "The whole deck is already dealt. No spaces refill and there is no stock.",
                tip: "Removing a pair of column tops exposes two cards. Reserve cards can be useful when the columns stop offering matches.",
                objective: "Discard all 52 cards as equal-rank pairs.",
                moves: &[
                    "Use a column's exposed top or any remaining reserve card.",
                    "Match two cards of the same rank, regardless of suit and position.",
                    "No single card may be removed, and cards never move to vacant columns or reserve spaces.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["equal ranks", "open tableau", "reserves", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: WESTCLIFF,
        factory: westcliff,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Westcliff",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build four suited foundations from ten short columns that accept any run in a gap.",
                layout: "Each column begins with two hidden cards and one open card. Turn a hidden card up as soon as its cover moves.",
                stock: "Draw one of the twenty-two stock cards to waste at a time. There is only one pass.",
                tip: "Save a gap for a move that uncovers a buried card or frees several cards at once.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Build columns down one rank in alternating colors.",
                    "Move any ordered exposed sequence, or use one card from the waste.",
                    "A vacant column accepts any single or legal run, not only Kings.",
                ],
            },
            difficulty: Difficulty::Easy,
            tags: &["ten columns", "alternating colors", "draw one", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: FORTRESS,
        factory: fortress,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TenNumbered),
                ..DesktopProfile::DEFAULT
            },
            name: "Fortress",
            family: Family::Other,
            rules: RuleText {
                summary: "Build suited sequences in either direction across ten open columns.",
                layout: "The first two columns start with six cards each and the other eight start with five. Every card is face up.",
                stock: "The whole deck is already on the table.",
                tip: "Keep an empty column free when you can; a single card of any rank can go there.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Move only the exposed top card of a column.",
                    "On an occupied column, play a card of the same suit exactly one rank higher or lower; Ace and King do not connect.",
                    "Fill a vacant column with any exposed single card.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["castle", "open tableau", "suited neighbors", "no stock"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SIMPLE_PAIRS,
        factory: simple_pairs,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::ThreeByThree),
                ..DesktopProfile::DEFAULT
            },
            name: "Simple Pairs",
            family: Family::Other,
            rules: RuleText {
                summary: "Find two cards of the same rank anywhere in the nine-card grid.",
                layout: "Nine cards start face up, one in each slot. The other 43 form the replacement stock.",
                stock: "The stock fills the empty slots immediately after each pair. It cannot be drawn from manually.",
                tip: "Suits and distance do not matter. Look at all nine cards before giving up.",
                objective: "Discard all 52 cards in pairs.",
                moves: &[
                    "Select any two exposed cards with the same rank to discard them.",
                    "Every card needs a partner, including a King.",
                    "Vacated slots stay empty once their replacements run out.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["jamestown", "same rank", "pair matching", "automatic refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TREFOIL,
        factory: trefoil,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(8)),
                ..DesktopProfile::DEFAULT
            },
            name: "Trefoil",
            family: Family::Other,
            rules: RuleText {
                summary: "Build down in suit across sixteen open fans, starting with the Aces at home.",
                layout: "Each suit starts with its Ace in the foundation. The other cards are dealt into sixteen open fans of three.",
                stock: "No cards are drawn. When no move remains, use Redeal (D) to shuffle and lay out the remaining fan cards, up to twice.",
                tip: "Look for a move that uncovers the next card in a foundation. The foundations are never shuffled.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Move a single top card onto a card exactly one rank higher of the same suit.",
                    "A vacant fan cannot be filled by a move.",
                    "A redeal rebuilds the fans in batches of three, with a shorter final fan when needed.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "open tableau", "aces home", "two redeals"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SIR_TOMMY,
        factory: sir_tommy,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::ReserveAndHomes),
                ..DesktopProfile::DEFAULT
            },
            name: "Sir Tommy",
            family: Family::Other,
            rules: RuleText {
                summary: "Place the next card in one of four parking piles or send it straight home.",
                layout: "One card is visible in the feed. Four parking piles and four foundations start empty.",
                stock: "The next card is revealed when the feed card moves. There is no manual draw, skip or redeal.",
                tip: "When parking cards, leave the lower ranks accessible so they can get to the foundations first.",
                objective: "Move all 52 cards to the four foundations, building Ace to King regardless of suit.",
                moves: &[
                    "Put the feed card on any parking pile or a foundation that accepts its rank.",
                    "Only the top card of a parking pile can go to a foundation; cards never move between parking piles.",
                    "Each foundation starts with an Ace and grows one rank at a time, even across different suits.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["parking", "mixed foundations", "one-pass feed"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DEUCES,
        factory: deuces,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Deuces",
            family: Family::Other,
            rules: RuleText {
                summary: "Build eight suited foundations from Two through King, then Ace.",
                layout: "Two decks. Each suit has two home piles, each seeded with a Two. Ten tableau columns start with one card each.",
                stock: "Draw one card at a time to the waste. Its top card is playable and there is no redeal.",
                tip: "There are two home piles for each suit. Both are available when they show the same next rank.",
                objective: "Move all 104 cards to the eight foundations, ending each with an Ace.",
                moves: &[
                    "Move one top card at a time. On the tableau, build down one rank in the same suit.",
                    "Any exposed single card can fill an empty column.",
                    "On each foundation, build up in suit from Two through King, and place the Ace last.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["le deux", "two decks", "twos home", "draw one", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CRUEL,
        factory: cruel,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(6)),
                ..DesktopProfile::DEFAULT
            },
            name: "Cruel",
            family: Family::Other,
            rules: RuleText {
                summary: "Build down in suit, and redeal the twelve fans without changing the order of the cards.",
                layout: "The Aces start at home, and the other cards form twelve open fans of four.",
                stock: "Redeal (D) whenever it would change the fans. There is no shuffle, draw pile or limit on redeals.",
                tip: "Removing a top card changes how the next redeal breaks the remaining cards into groups of four.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Move one top card onto a card exactly one rank higher of the same suit.",
                    "Empty fans cannot be filled by a move.",
                    "A redeal reads each fan from the top, working left to right, then repartitions that sequence into fans of four.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "open tableau", "aces home", "ordered redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: LIMITED,
        factory: limited,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(12)), ..DesktopProfile::DEFAULT },
            name: "Limited",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down on the tableau in the same suit and build suited foundations.",
                layout: "Twelve columns of three open cards.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Keep spare columns open to break apart short sequences.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move one exposed card at a time; the destination card must be one rank higher and in the same suit.",
                    "An empty column accepts any exposed single card.",
                    "Only the top waste card can be played. Cards at home stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: LUCAS,
        factory: lucas,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(13)), ..DesktopProfile::DEFAULT },
            name: "Lucas",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down on the tableau in the same suit and build suited foundations.",
                layout: "Thirteen columns of three open cards; all eight Aces start at home.",
                stock: "Draw one card at a time; the waste can be turned over once.",
                tip: "The extra pass lets you revisit waste cards you could not place on the first pass.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move a single card or a suited descending run onto a card one rank higher of the same suit.",
                    "An empty column accepts any single card or legal run.",
                    "Only the top waste card can be played. Cards at home stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: MARIA,
        factory: maria,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
            name: "Maria",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down on the tableau of the opposite colour and build suited foundations.",
                layout: "Nine columns of four open cards.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Spare columns let you move a linked stack when every card could make the trip separately.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move one exposed card at a time; the destination card must be one rank higher and of the opposite colour.",
                    "An empty column accepts any exposed single card.",
                    "Only the top waste card can be played. Cards at home stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: NAPOLEONS_SHOULDER,
        factory: napoleons_shoulder,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::WideStock(12)),
                ..DesktopProfile::DEFAULT
            },
            name: "Napoleon's Shoulder",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by rank and reserve empty columns for cards from the waste.",
                layout: "Twelve columns start with four open cards each.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Clearing a column gives the next hard-to-place waste card somewhere to go.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move one exposed card onto a card exactly one rank higher, regardless of suit.",
                    "Only the top waste card can fill an empty column.",
                    "Play to the foundations in suit; cards at home stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DIPLOMAT,
        factory: diplomat,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCompact), ..DesktopProfile::DEFAULT },
            name: "Diplomat",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down on the tableau of any suit or colour and build suited foundations.",
                layout: "Eight columns of four open cards.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Save a vacant column for a card that blocks a foundation play.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move one exposed card at a time; the destination card must be one rank higher and of any suit or colour.",
                    "An empty column accepts any exposed single card.",
                    "Only the top waste card can be played. Cards at home stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: THUMB_AND_POUCH,
        factory: thumb_and_pouch,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Thumb and Pouch",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build descending runs across different suits, even when their colours match.",
                layout: "Seven columns start with one through seven cards, only the uppermost card showing. The other 24 are in the stock.",
                stock: "Draw one card at a time onto the waste. Play the top waste card. There is no recycle.",
                tip: "A gap makes room for a useful sequence even when you have no King.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build downward one rank at a time: neighbouring cards must have different suits.",
                    "An empty column accepts any legal exposed run or single card.",
                    "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
                    "You can bring the top card of a foundation back if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "different suits", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BLIND_ALLEYS,
        factory: blind_alleys,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SixSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Blind Alleys",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Work through short columns with one chance to recycle the stock.",
                layout: "Six columns start with two hidden cards and one open card each. The stock holds the other 34.",
                stock: "Draw one card at a time onto the waste. Play its top card. You can recycle the waste once.",
                tip: "A gap can take a run of any starting rank. Try to clear a column before using up your recycle.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    "An empty column accepts any legal exposed run or single card.",
                    "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
                    "You can bring the top card of a foundation back if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "six columns", "one redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EASTCLIFF,
        factory: eastcliff,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Eastcliff",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Uncover seven short columns with no second pass through the stock.",
                layout: "Each of the seven columns starts with two hidden cards and one open card. There are 31 cards in the stock.",
                stock: "Draw one to the waste at a time and play only the top waste card. There is no recycle.",
                tip: "Use a gap to uncover another card while you still have stock to work with.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    "An empty column accepts any legal exposed run or single card.",
                    "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
                    "You can bring the top card of a foundation back if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "short columns", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BIG_HARP,
        factory: big_harp,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::WideStock(10)),
                ..DesktopProfile::DEFAULT
            },
            name: "Big Harp",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Work through a ten-column staircase with two decks and flexible gaps.",
                layout: "Ten columns begin with one through ten cards, only the uppermost card showing. There are 49 cards in the stock.",
                stock: "Draw one to the waste at a time and play its top card. There is no recycle.",
                tip: "Clear the shallow columns to open gaps before trying to move the longest stacks.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    ALTERNATE,
                    "An empty column accepts any legal exposed run or single card.",
                    "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
                    "You can bring the top card of a foundation back if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "two decks", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: AUNT_MARY,
        factory: aunt_mary,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SixSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Aunt Mary",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Read an uneven pattern of exposed cards across six equally deep columns.",
                layout: "Each of six columns holds six cards. From left to right, the exposed counts are six, five, four, three, two and one. The stock holds 16 cards.",
                stock: "Draw one card to the waste at a time. Only the top waste card is playable, and there is no recycle.",
                tip: "Play from the open columns when it helps uncover the deeper hidden cards on the right.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    KINGS,
                    "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
                    "You can bring the top card of a foundation back if it fits a column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "six columns", "single pass"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BLACK_WIDOW,
        factory: black_widow,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Black Widow",
            family: Family::Spider,
            rules: RuleText {
                summary: "Transfer a descending run in any mix of suits, but finish in suit.",
                layout: "With two decks, the first four columns hold six cards each and the other six hold five each. Only the top cards show.",
                stock: "Deal one card to every column when none is empty. The stock starts with 50 cards and cannot be recycled.",
                tip: "Mixed runs can move together, so save your empty columns for separating suits.",
                objective: "Clear eight suited King-to-Ace runs.",
                moves: &[
                    "Place a card one rank lower on any suit; Kings can only go into empty columns.",
                    "Move an exposed descending group without regard to suit.",
                    "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
                    "A complete King-to-Ace run in one suit clears automatically.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["runs", "two decks", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TARANTULA,
        factory: tarantula,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Tarantula",
            family: Family::Spider,
            rules: RuleText {
                summary: "Carry descending runs in one colour even when both suits appear.",
                layout: "Two decks form four columns of six cards and six columns of five. Each initially shows just its top card.",
                stock: "Deal one card onto each column when all ten are occupied. There are 50 stock cards and no redeals.",
                tip: "A mixed red or black group moves easily, but sort it by suit before completing the run.",
                objective: "Clear eight suited King-to-Ace runs.",
                moves: &[
                    "Place a card one rank lower on any suit; Kings can only go into empty columns.",
                    "Move an exposed descending group if every card in it is red, or every card is black.",
                    "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
                    "A complete King-to-Ace run in one suit clears automatically.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["runs", "two decks", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RELAXED_SPIDER,
        factory: relaxed_spider,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Relaxed Spider",
            family: Family::Spider,
            rules: RuleText {
                summary: "Keep normal suited runs, but deal a row without filling the gaps first.",
                layout: "Two decks form ten columns, the first four with six cards and the rest with five. Only the top card of each shows.",
                stock: "Deal one card onto each column, including empty ones. The stock starts with 50 cards and has no redeal.",
                tip: "An empty column can help sort a run, so consider using it before a deal fills it.",
                objective: "Clear eight suited King-to-Ace runs.",
                moves: &[
                    "Place a card one rank lower on any suit; Kings can only go into empty columns.",
                    "Move a single card or an exposed descending group of one suit.",
                    "You can move a mixed descending sequence when enough spare empty columns are available.",
                    "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
                    "A complete King-to-Ace run in one suit clears automatically.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["runs", "two decks", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: WILL_O_THE_WISP,
        factory: will_o_the_wisp,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenRuns),
                ..DesktopProfile::DEFAULT
            },
            name: "Will o’ the Wisp",
            family: Family::Spider,
            rules: RuleText {
                summary: "Make four suited runs from seven equally deep columns.",
                layout: "Start with one deck; each column gets two face-down cards and one face-up card. There are 31 cards in stock.",
                stock: "Each column must hold a card to deal. Add four full rows of seven, then the final three cards on the left. No redeal.",
                tip: "With a short opening in every column, clearing one early gives you space to sort groups.",
                objective: "Clear four suited King-to-Ace runs.",
                moves: &[
                    "Place a card one rank lower on any suit; Kings can only go into empty columns.",
                    "Move a single card or an exposed descending group of one suit.",
                    "You can move a mixed descending sequence when enough spare empty columns are available.",
                    "Any movable card or group may go into a gap. Turn up hidden cards left uncovered.",
                    "A complete King-to-Ace run in one suit clears automatically.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["runs", "one deck", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: GROUNDS_FOR_A_DIVORCE,
        factory: grounds_for_a_divorce,
        metadata: Metadata {
            desktop: DesktopProfile::DEFAULT,
            name: "Grounds for a Divorce",
            family: Family::Spider,
            rules: RuleText {
                summary: "Wrap ranks through Ace and King, and deal to occupied columns only.",
                layout: "Two decks; all five cards in each of the ten columns start face up. The other 54 make up the stock.",
                stock: "Deal a card to each occupied column from left to right, or just to the first column if all are empty. Stop when the stock runs out. No redeal.",
                tip: "Keep a gap available for sorting; dealing does not fill it when another column holds a card.",
                objective: "Clear eight complete suited 13-card runs; any starting rank is allowed.",
                moves: &[
                    "Build down regardless of suit, including King on Ace. Ordinary group moves take exposed cards in one suit.",
                    "Move a mixed-suit descending sequence, including King on Ace, when spare columns let you move its suited packets separately.",
                    "Use a movable card or suited group to fill a gap.",
                    "A continuous 13-card run in one suit clears automatically, even if it wraps.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["runs", "two decks", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BELEAGUERED_CASTLE,
        factory: beleaguered_castle,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::CastleHomes(8)),
                ..DesktopProfile::DEFAULT
            },
            name: "Beleaguered Castle",
            family: Family::Other,
            rules: RuleText {
                summary: "The four Aces start at home, leaving a fully open board.",
                layout: "Four suited foundations start with their Aces. The other 48 cards form eight columns of six, all face up.",
                stock: "Every card is already on the board. There is no stock or redeal.",
                tip: "An empty column gives you room to set aside a card that blocks a useful sequence.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build down by one rank, regardless of suit. An ordinary move takes one exposed top card.",
                    "Any available single card can fill an empty column.",
                    "Drag a linked stack if there is a separate empty column to park each top card.",
                    "Build each foundation up from Ace to King in its own suit.",
                    "Foundation cards cannot return to the columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CITADEL,
        factory: citadel,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::CastleHomes(8)),
                ..DesktopProfile::DEFAULT
            },
            name: "Citadel",
            family: Family::Other,
            rules: RuleText {
                summary: "The opening deal sends cards straight home whenever their suit is ready.",
                layout: "The four Aces begin in suited foundations. Deal the remaining cards in rows of eight; each next suited rank goes straight home instead of filling its column seat.",
                stock: "There is no stock after the opening deal.",
                tip: "Check the foundations first: the opening can leave different ranks showing in each suit.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build down by one rank, regardless of suit. An ordinary move takes one exposed top card.",
                    "Any available single card can fill an empty column.",
                    "Drag a linked stack if there is a separate empty column to park each top card.",
                    "Build each foundation up from Ace to King in its own suit.",
                    "Foundation cards cannot return to the columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CHESSBOARD,
        factory: chessboard,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::CastleHomes(10)),
                ..DesktopProfile::DEFAULT
            },
            name: "Chessboard",
            family: Family::Other,
            rules: RuleText {
                summary: "Choose the first foundation rank and build round the ends of the ranks.",
                layout: "Ten fully exposed columns start with six cards in each of the first two and five in each of the others. All four foundations are empty.",
                stock: "All 52 cards are in the columns. There is no stock or redeal.",
                tip: "Pick a common foundation start that is within reach in several suits.",
                objective: "Build four suited 13-card foundations, all starting at the same chosen rank.",
                moves: &[
                    "Build up or down by one rank in the same suit. Ace and King are neighbours in either direction.",
                    "Any available single card can fill an empty column.",
                    "Drag a linked stack if there is a separate empty column to park each top card.",
                    "The first card sent home sets the start for every suit. Build each home up in suit, wrapping from King to Ace.",
                    "Foundation cards cannot return to the columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CASTLES_IN_SPAIN,
        factory: castles_in_spain,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::ThirteenHomes),
                ..DesktopProfile::DEFAULT
            },
            name: "Castles in Spain",
            family: Family::Other,
            rules: RuleText {
                summary: "Uncover thirteen short columns while building in alternating colours.",
                layout: "Each column starts with three hidden cards and one open card. The four suited foundations are empty.",
                stock: "All 52 cards have been dealt; there is no stock or redeal.",
                tip: "Use an empty column to expose another covered card, even when the card you can move is not a King.",
                objective: FOUNDATIONS,
                moves: &[
                    "An ordinary move takes one exposed top card, building down by one rank in alternating colours. Turn up a card when uncovered.",
                    "Any available single card can fill an empty column.",
                    "Drag a linked stack if there is a separate empty column to park each top card.",
                    "Build each foundation up from Ace to King in its own suit.",
                    "Foundation cards cannot return to the columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "hidden tableau", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: STRONGHOLD,
        factory: stronghold,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::CastleCell),
                ..DesktopProfile::DEFAULT
            },
            name: "Stronghold",
            family: Family::Other,
            rules: RuleText {
                summary: "Use a single holding cell to open up a fully visible game.",
                layout: "The first four columns start with seven cards and the other four with six. All cards are face up; the cell and foundations are empty.",
                stock: "There is no stock or redeal.",
                tip: "Keep the cell free until a single held card can unlock a useful move.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build down by one rank, ignoring suit. The cell holds one card, which can later play to a column or foundation. The cell does not count as a spare column.",
                    "Any available single card can fill an empty column.",
                    "Drag a linked stack if there is a separate empty column to park each top card.",
                    "Build each foundation up from Ace to King in its own suit.",
                    "Foundation cards cannot return to the columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open tableau", "one cell"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: LA_BELLE_LUCIE,
        factory: la_belle_lucie,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "La Belle Lucie",
            family: Family::Other,
            rules: RuleText {
                summary: "Uncover Aces from eighteen open fans and shuffle the remaining fans when stuck.",
                layout: "Seventeen fans have three face-up cards and the last fan has one; all four foundations start empty.",
                stock: "When no card move remains, use Redeal (D) to shuffle the fan cards. You can redeal twice.",
                tip: "Try clearing the easiest path to an Ace before using a redeal.",
                objective: FOUNDATIONS,
                moves: &[
                    "A fan accepts a single exposed card exactly one rank lower in the same suit.",
                    "Empty fans cannot take cards. The suited homes are permanent, from Ace to King.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "two redeals", "suited building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SCOTCH_PATIENCE,
        factory: scotch_patience,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "Scotch Patience",
            family: Family::Other,
            rules: RuleText {
                summary: "Build down by rank in the fans and switch colours as you build up at home.",
                layout: "Seventeen fans have three face-up cards and the last fan has one; all four foundations start empty.",
                stock: "There is no stock or redeal.",
                tip: "Look one card deeper in a fan before taking a card home so you keep useful ranks in play.",
                objective: "Fill the four alternating-colour foundations from Ace through King.",
                moves: &[
                    "Move a single top card onto a card exactly one rank higher, of any suit.",
                    "Only an Ace can start an empty foundation. Each subsequent card needs the next higher rank in the opposite colour.",
                    "Empty fans stay empty. Cards cannot leave foundations.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "alternating homes", "single card"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SUPER_FLOWER_GARDEN,
        factory: super_flower_garden,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "Super Flower Garden",
            family: Family::Other,
            rules: RuleText {
                summary: "Build down in any suit across open fans; shuffle them when you run out of moves.",
                layout: "Seventeen fans have three face-up cards and the last fan has one. The four suited foundations start empty.",
                stock: "When no card move remains, use Redeal (D). You can reshuffle the remaining fan cards twice.",
                tip: "Use the flexibility of mixed suits to free a card whose own foundation is ready.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move only the top card of a fan. Build down by one rank, regardless of suit.",
                    "Empty fans cannot receive cards. Cards put into suited Ace-to-King foundations stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "mixed suits", "two redeals"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BEAR_RIVER,
        factory: bear_river,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "Bear River",
            family: Family::Other,
            rules: RuleText {
                summary: "Build in both directions in shallow suited fans; the dealt home card sets your starting rank.",
                layout: "Fifteen fans have three face-up cards and the last three have two. The last dealt card goes in its suit's foundation.",
                stock: "There is no stock or redeal.",
                tip: "The three short starting fans are your only reusable gaps. Save one for a blocked suit.",
                objective: "Move all 52 cards home by building up in each suit for one full rank cycle.",
                moves: &[
                    "A fan holds at most three cards. An ordinary move takes one top card up or down by one in its suit; King and Ace are neighbours.",
                    "Any single card can fill an empty fan that began with two cards. The other empty fans stay closed.",
                    "Drag a linked stack if each top card can park in its own empty short fan and the destination has room.",
                    "Each empty home starts at the same rank as the dealt home card. The suited sequence wraps from King to Ace.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "three-card capacity", "dealt base"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: THREE_SHUFFLES_AND_A_DRAW,
        factory: three_shuffles_and_a_draw,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::Fans(9)),
                ..DesktopProfile::DEFAULT
            },
            name: "Three Shuffles and a Draw",
            family: Family::Other,
            rules: RuleText {
                summary: "Play the open fans and use one draw to free a buried card.",
                layout: "Seventeen fans have three face-up cards and the last fan starts with one. All four foundations start empty.",
                stock: "When no ordinary move remains, use Redeal (D) to shuffle the fan cards. You can redeal twice.",
                tip: "Save your one draw for a buried card that opens several plays. A redeal does not restore it.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one top card at a time. Build down by one rank in the same suit. Empty fans cannot take cards.",
                    "Once per game, select any buried face-up card, then select a legal destination in another fan or a foundation. The covering cards stay put.",
                    "Build each foundation up from Ace to King in its own suit. Foundation cards cannot return to fans.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "two redeals", "buried-card draw"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ODESSA,
        factory: odessa,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Odessa",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Uncover cards from a mirrored tableau by moving exposed tails in the same suit.",
                layout: "Each column starts with three hidden cards. The two outside columns have three open cards; each middle column has five.",
                stock: "There is no stock or redeal.",
                tip: "Choose a move that clears the whole visible tail when you need the hidden card beneath it.",
                objective: FOUNDATIONS,
                moves: &[
                    "A fully face-up tail can travel even when its own cards are out of sequence.",
                    "The tail's bottom card must sit one rank below a card of its own suit, or be a King to fill a gap.",
                    "Only a top card can go home. Home cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "suit building", "mirrored opening"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DOUBLE_YUKON,
        factory: double_yukon,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::WideStock(10)),
                ..DesktopProfile::DEFAULT
            },
            name: "Double Yukon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Free the hidden cards across ten columns in a two-deck Yukon deal.",
                layout: "Each column starts with six open cards; hidden cards form a staircase from zero through eight, with eight in both rightmost columns.",
                stock: "There is no stock or redeal.",
                tip: "The two rightmost columns hide the most cards. Try to free a useful tail from either side.",
                objective: "Move all 104 cards home in eight suited Ace-to-King piles, two per suit.",
                moves: &[
                    "Carry any face-up tail even when its cards do not make a sequence.",
                    "Build down in alternating colours, or lead an empty column with a King.",
                    "Only a top card can go home. Home cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "two decks", "ten columns"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: YUKON_CELLS,
        factory: yukon_cells,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TwoCellsSeven),
                ..DesktopProfile::DEFAULT
            },
            name: "Yukon Cells",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Give a trapped top card a temporary home in one of two cells.",
                layout: "The seven columns use the regular Yukon deal. The two cells and four foundations start empty.",
                stock: "There is no stock or redeal.",
                tip: "Keep a cell free when you need to lift the top card to expose a useful tail.",
                objective: FOUNDATIONS,
                moves: &[
                    "Each cell holds one card. A card from a cell can go to a column, an empty cell or a foundation.",
                    "A face-up tail can move between columns even if unsorted. Match down a rank in the opposite colour or lead a gap with a King.",
                    "A free cell does not limit the size of a face-up tail. Home cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "two cells", "open suffix"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RUSSIAN_POINT,
        factory: russian_point,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Russian Point",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Open a pointed layout by mixing same-suit tail moves with four stock rounds.",
                layout: "Seven columns start at heights 1, 3, 5, 7, 5, 3 and 1. Only each column's top card is face up. The stock holds the other 27 cards.",
                stock: "Deal one card face up per column, including gaps. The last row contains only six cards. There is no redeal.",
                tip: "Try moving useful tails before a fresh row covers them.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move any face-up tail onto a card exactly one rank higher of the same suit.",
                    "Only a King-led tail can fill a gap in an ordinary move. A stock row may deal into gaps.",
                    "Only a top card can go home. Home cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "suited building", "partial last row"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: HAWAIIAN,
        factory: hawaiian,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::TenReserve),
                ..DesktopProfile::DEFAULT
            },
            name: "Hawaiian",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Work through an open reserve while building ten columns from two decks.",
                layout: "Ten columns receive five open cards each. A single open reserve holds the other 54 cards, with eight empty foundations.",
                stock: "There is no stock or redeal. Play the reserve's top card rather than drawing from it.",
                tip: "An open column is a useful parking place for the next reserve card.",
                objective: "Move all 104 cards home in eight suited Ace-to-King piles, two per suit.",
                moves: &[
                    "Carry any face-up tail onto a card one rank higher of the opposite colour, even when the tail is out of order.",
                    "Any tail or reserve top card can fill an empty column. Nothing can be placed back in the reserve.",
                    "Only one exposed top card travels to a foundation. Home cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "two decks", "reserve"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CONGRESS,
        factory: congress,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Congress",
            family: Family::Other,
            rules: RuleText {
                summary: "Keep eight single-card starts moving as the supply repairs gaps.",
                layout: "Two decks deal one card to each tableau pile and one to the waste. Eight suited foundations start empty.",
                stock: "Draw one card to the waste. There is no redeal.",
                tip: "The next refill takes the waste top before touching the stock.",
                objective: "Build all 104 cards home in eight suited Ace-to-King piles.",
                moves: &[
                    "Move one card at a time down by rank in any suit.",
                    "When a tableau pile empties, fill it automatically from waste, or from the stock if the waste is empty.",
                    "You cannot use a gap to park a card; a card placed in a foundation stays there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "priority refill", "single moves"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CARPET,
        factory: carpet,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Carpet",
            family: Family::Other,
            rules: RuleText {
                summary: "Use twenty single-card pockets to uncover cards for the foundations.",
                layout: "Four Aces start at home, twenty open cards make a four-by-five carpet, and the waste starts with one card.",
                stock: "Draw one card to the waste. There is no redeal.",
                tip: "A hole stays open until you choose to repair it with the waste card.",
                objective: FOUNDATIONS,
                moves: &[
                    "Play a reserve card or the waste top to its suited foundation.",
                    "Put the waste top in any empty reserve position. There is no building, no reserve-to-reserve move and no automatic refill.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["reserve grid", "single cards", "manual refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ROYAL_EAST,
        factory: royal_east,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Royal East",
            family: Family::Other,
            rules: RuleText {
                summary: "Use a cross of five piles and read the dealt rank on the homes.",
                layout: "The first card dealt sets the shared starting rank. Five tableau piles and the waste each start with one card.",
                stock: "Draw one card to the waste at a time. There is no redeal.",
                tip: "An empty pile can hold any card. Save it when you need to get around a blocked rank.",
                objective: "Build all 52 cards home in four suited rank cycles.",
                moves: &[
                    "Move one card at a time downward by rank in any suit. King may be played on Ace.",
                    "Build the foundations upward in their own suits from the shared starting rank. Ace can follow King.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["cross layout", "shared base", "rank wrap"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EAGLE_WING,
        factory: eagle_wing,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 160 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Eagle Wing",
            family: Family::Other,
            rules: RuleText {
                summary: "Refill the wings from a hidden reserve while you build home around a dealt rank.",
                layout: "One card sets the shared foundation rank. Eight wing piles have one open card each, the waste starts with one, and thirteen reserve cards start face down.",
                stock: "Draw one card to the waste. Up to two recycles are allowed.",
                tip: "You can turn the reserve only when its last card remains.",
                objective: "Build all 52 cards home in four suited rank cycles.",
                moves: &[
                    "Move one card at a time down in the same suit, wrapping from Ace to King. A wing holds at most three cards.",
                    "A gap is filled immediately from the reserve if possible. Refill turns only the card it moves, not the next reserve card.",
                    "Select the reserve at one card remaining to turn it face up. It can then play to a wing or a suited home.",
                    "Foundations start at the shared base rank, build up in suit and wrap from King to Ace.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["hidden reserve", "three-card capacity", "two recycles"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: AULD_LANG_SYNE,
        factory: auld_lang_syne,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Auld Lang Syne",
            family: Family::Other,
            rules: RuleText {
                summary: "Choose homes for top cards before each new row covers them.",
                layout: "Four Aces start in the foundations. Each of four tableau piles starts with one open card.",
                stock: "Deal four more cards at a time, one to each tableau including gaps. There are eleven rows and no redeal.",
                tip: "Choose which available home gets the next rank. Suits do not matter there.",
                objective: "Reach King in all four foundations.",
                moves: &[
                    "Only the top card of a tableau pile can move to a foundation.",
                    "Foundations build up by rank even when suits differ. Cards cannot move between, or back to, tableau piles.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["four rows", "rank-only homes", "no tableau building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CALCULATION,
        factory: calculation,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }), ..DesktopProfile::DEFAULT },
            name: "Calculation",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four arithmetic progressions while managing four holding piles.",
                layout: "The four foundations start at A, 2, 3 and 4. Four holding piles begin empty and one stock card starts face up.",
                stock: "Use the open waste card before turning over another. There is no redeal.",
                tip: "Watch the next rank in each progression before placing the open card in a holding pile.",
                objective: "Build the four foundations to thirteen cards each, ending at King.",
                moves: &[
                    "From left to right, the foundations add 1, 2, 3 or 4 to the top rank. Subtract 13 if the sum passes King. Suits do not matter.",
                    "The open waste card can go to a foundation or any holding pile. Only a holding pile's top card can move and it must go to a foundation.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["arithmetic", "holding piles", "one deck"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BETSY_ROSS,
        factory: betsy_ross,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }), ..DesktopProfile::DEFAULT },
            name: "Betsy Ross",
            family: Family::Other,
            rules: RuleText {
                summary: "Use the waste to complete four progressions with no holding piles.",
                layout: "The immovable A, 2, 3 and 4 mark each foundation's step. The four playable foundations begin at 2, 4, 6 and 8.",
                stock: "Turn one card at a time onto the waste. Recycle the remaining waste at most twice.",
                tip: "Check all four needs before turning the next card over.",
                objective: "Reach King in all four playable foundations, with twelve cards in each. Leave the indicators in place.",
                moves: &[
                    "Only the waste's top card can move. Build the foundations by 1, 2, 3 and 4 from left to right, wrapping past King.",
                    "Ignore suit. The indicator cards are not playable cards.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["arithmetic", "two redeals", "one deck"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ACES_AND_KINGS,
        factory: aces_and_kings,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 362 }), ..DesktopProfile::DEFAULT },
            name: "Aces and Kings",
            family: Family::Other,
            rules: RuleText {
                summary: "Move compatible top cards between foundations that grow in opposite directions.",
                layout: "Eight foundations start empty. The two open reserves hold thirteen cards each, and four temporary slots start with a single card each.",
                stock: "Turn one card at a time onto the waste. The stock also fills empty temporary slots immediately while it lasts. There is no redeal.",
                tip: "When two progressions meet, shifting a top card from one foundation to another can open a needed rank.",
                objective: "Move all 104 cards to the eight foundations.",
                moves: &[
                    "The four left foundations build up from Ace; the four right foundations build down from King. Suit does not matter.",
                    "Play one top card from the reserves, slots, waste or another foundation. A temporary slot never stacks and can take any available card after the stock empties.",
                ],
            },
            difficulty: Difficulty::Hard,
            tags: &["two decks", "bidirectional homes", "foundation transfers"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ODD_AND_EVEN,
        factory: odd_and_even,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }), ..DesktopProfile::DEFAULT },
            name: "Odd and Even",
            family: Family::Other,
            rules: RuleText {
                summary: "Build suited foundations in two-rank jumps, feeding them from nine open reserves.",
                layout: "Nine reserve slots each start with one open card. Each suit has an Ace-start and a Two-start foundation.",
                stock: "Turn one card at a time to the waste, with one recycle. A vacated reserve slot takes a card from the waste first, otherwise it takes from stock.",
                tip: "Moving a reserve card can pull the current waste card into its place.",
                objective: "Move all 104 cards to their suited foundations.",
                moves: &[
                    "Advance by two ranks in suit: King goes to Two and Queen goes to Ace. Ace-start homes end at Queen; Two-start homes end at King.",
                    "Play top cards from the reserve or waste. Reserve slots do not stack.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "rank steps", "reserve refill"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: INTERREGNUM,
        factory: interregnum,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 280 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Interregnum",
            family: Family::Other,
            rules: RuleText {
                summary: "Each foundation follows the rank of the indicator above it.",
                layout: "Eight open indicators sit above eight empty foundations. Eight tableau columns each start with one open card.",
                stock: "Deal one open card to each tableau column, including gaps. There are eleven rows, no waste and no redeal.",
                tip: "Several foundations can need the same rank, but only their own indicators can complete them.",
                objective: "Complete each thirteen-card foundation with its paired indicator.",
                moves: &[
                    "Start with the rank above the indicator: a King indicator starts at Ace. Build upward by rank without regard to suit, wrapping through Ace.",
                    "Only tableau tops can supply the first twelve cards. The exact indicator above that foundation is the only legal thirteenth card.",
                    "Never move cards between tableau columns. A gap stays open until the next stock row.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "paired foundations", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KING_ONLY_BAKERS,
        factory: king_only_bakers,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::Cells),
                ..DesktopProfile::DEFAULT
            },
            name: "King Only Baker’s Game",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build suited runs and save empty columns for Kings.",
                layout: "Eight open columns receive seven or six cards each; all four cells and foundations start empty.",
                stock: "There is no stock or redeal.",
                tip: "The number of empty cells, plus one, is your longest carry. Empty columns don't increase it.",
                objective: FOUNDATIONS,
                moves: &[
                    "A valid tail descends in a single suit. It can land on the next higher card of that suit.",
                    "Only a King or a tail starting with a King can fill an empty column.",
                    "Each cell holds a single card. Cards can leave cells for the tableau or a foundation.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["suited building", "King-only gaps", "four cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FOUR_COLOURS,
        factory: four_colours,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Four Colours",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Start with the suits separated, then build across colours.",
                layout: "Each suit begins in its own open column of thirteen cards. Three other columns and four suit-marked cells start empty.",
                stock: "There is no stock or redeal.",
                tip: "An empty column can take a full legal tail; use cells to hold individual cards in their own suit.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build columns down in alternating colours, even on a column that started with only one suit.",
                    "Move any correctly ordered tail; empty cells do not limit how many cards you can move.",
                    "A cell holds one card and accepts only its marked suit.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["suit opening", "suit cells", "no transport limit"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: HEADQUARTERS,
        factory: headquarters,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::LayeredCells),
                ..DesktopProfile::DEFAULT
            },
            name: "Headquarters",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Park whole alternating runs in six holding fans.",
                layout: "Two decks start open in eight columns of thirteen. Six holding fans and eight foundations are empty.",
                stock: "There is no stock or redeal.",
                tip: "Keep a spare holding fan: an empty tableau column cannot be refilled by a move.",
                objective: "Build all 104 cards home in eight suited Ace-to-King piles.",
                moves: &[
                    "Move descending, alternating-colour tails between occupied tableau columns.",
                    "An empty holding fan accepts an entire valid tail. An occupied one cannot receive cards.",
                    "Pick a card depth in a holding fan to move that card and all cards above it. Only the top card can go home.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "multi-card cells", "closed gaps"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CLINK,
        factory: clink,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Clink",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build red-black alternation at home as well as on the tableau.",
                layout: "Eight open columns receive six cards each. Two single-card cells are filled and the homes start with one red Ace and one black Ace.",
                stock: "There is no stock or redeal.",
                tip: "A home continues from King to Ace only if the colours alternate.",
                objective: "Build two 26-card homes, each covering two ascending rank cycles with alternating colours.",
                moves: &[
                    "Move any descending, alternating-colour tail. Any valid tail may fill a vacant column.",
                    "A cell holds only one card; each home takes a single top card.",
                    "Home ranks ascend and wrap while the next card must have the opposite colour.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["alternating homes", "two rank cycles", "two cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FOOTLING,
        factory: footling,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Footling",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Send all four cards of a rank home before advancing to the next rank.",
                layout: "Eight open columns receive seven or six cards each. Four cells and one home begin empty.",
                stock: "There is no stock or redeal.",
                tip: "Free the missing card of the current rank before you send home a higher one.",
                objective: "Move all 52 cards into one home, four of each rank from Ace through King.",
                moves: &[
                    "Build down in alternating colours; any correctly ordered tail may fill a gap.",
                    "A cell holds one card, and only a top card can go home.",
                    "Suit does not matter at home. The current rank remains required until all four copies arrive.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["four of each rank", "one foundation", "four cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SEVEN_BY_FOUR,
        factory: seven_by_four,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 210 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Seven by Four",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Play with seven columns and four temporary cells.",
                layout: "Deal eight cards to each of the first three columns and seven to each of the remaining four. All are face up; four cells start empty.",
                stock: "All 52 cards are dealt at the start; there is no stock or waste.",
                tip: "Keep spaces available so you can carry longer sequences.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    "Each free cell holds a single card. Any card may fill an empty column.",
                    "Move a sequence only if you have enough empty cells and spare columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open information", "temporary cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SEVEN_BY_FIVE,
        factory: seven_by_five,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 210 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Seven by Five",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Play with seven columns and five temporary cells.",
                layout: "Deal eight cards to each of the first three columns and seven to each of the remaining four. All are face up; five cells start empty.",
                stock: "All 52 cards are dealt at the start; there is no stock or waste.",
                tip: "Keep spaces available so you can carry longer sequences.",
                objective: FOUNDATIONS,
                moves: &[
                    ALTERNATE,
                    "Each free cell holds a single card. Any card may fill an empty column.",
                    "Move a sequence only if you have enough empty cells and spare columns.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundations", "open information", "temporary cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DOUBLE_FREECELL_TRADITIONAL,
        factory: double_freecell_traditional,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 225 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Double FreeCell (Traditional)",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Play FreeCell with two decks, eight cells and two homes per suit.",
                layout: "Deal eleven cards to each of the first four columns and ten to each of the other six. Every card is face up. The eight cells and eight foundations start empty.",
                stock: "All 104 cards are dealt; there is no stock or waste.",
                tip: "Leave cells open to carry longer alternating runs.",
                objective: "Build each of the eight foundations from Ace to King in suit.",
                moves: &[
                    ALTERNATE,
                    "Each free cell holds a single card. Any card may fill an empty column.",
                    "Use free cells and spare columns to move longer sequences.",
                    "Once one foundation is full, use the other foundation of that suit.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "open information", "eight cells"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: STEPS,
        factory: steps,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 230 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Steps",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build eight foundations from a seven-column staircase and two decks.",
                layout: "The seven columns start with one through seven cards. Only the top card of each column is face up. The other 76 cards form the stock.",
                stock: "Draw one card at a time; when the stock runs out, recycle the waste once.",
                tip: "An empty column can hold any exposed card or valid run, so uncover short columns early.",
                objective: "Build eight foundations from Ace through King, two in each suit.",
                moves: &[
                    ALTERNATE,
                    "Carry an exposed descending run in alternating colours, or play the top card of the waste.",
                    "Any exposed card or valid run may fill a vacant column.",
                    "Start an empty foundation with any Ace, then build up in that suit.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "one redeal", "open vacancies"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: MOOSEHIDE,
        factory: moosehide,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::SevenSuited),
                ..DesktopProfile::DEFAULT
            },
            name: "Moosehide",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Carry exposed tails as in Yukon, but build on a different suit.",
                layout: "Seven columns start with 1, 6, 7, 8, 9, 10 and 11 cards. The first is open; the other columns show five cards each.",
                stock: "The whole deck is on the table; there is no stock or redeal.",
                tip: "Same-colour cards of different suits can connect. Use that extra freedom to expose a hidden card.",
                objective: FOUNDATIONS,
                moves: &[
                    "A face-up tail can travel intact even when its own cards are out of sequence.",
                    "The first card in the tail must be one rank below the destination and of a different suit. Only a King can fill an empty column.",
                    "Only a top card can go to a foundation. Cards sent there stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["yukon family", "different suits", "mixed tails"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: INTERCHANGE,
        factory: interchange,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Interchange",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build eight foundations from two decks and seven partly hidden columns.",
                layout: "Seven columns receive seven cards each. Cards two, four and six are face down. The other 55 cards form the stock.",
                stock: "Draw one card at a time onto the waste. There is no redeal.",
                tip: "Free a hidden card by clearing the visible cards above it.",
                objective: "Build eight foundations from Ace through King, two in each suit.",
                moves: &[
                    "Build down by rank in the same suit. Move an exposed descending run in one suit.",
                    "Only a King or a run headed by a King can fill an empty column.",
                    "Play only the top of the waste. Cards sent to the foundations stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating facing", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BREAKWATER,
        factory: breakwater,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Breakwater",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build eight foundations from two decks and seven partly hidden columns.",
                layout: "Seven columns receive seven cards each. Cards two, four and six are face down. The other 55 cards form the stock.",
                stock: "Draw one card at a time onto the waste. There is no redeal.",
                tip: "Free a hidden card by clearing the visible cards above it.",
                objective: "Build eight foundations from Ace through King, two in each suit.",
                moves: &[
                    "Build down by rank regardless of suit or colour. Move any exposed descending run.",
                    "Any card or valid run can fill an empty column.",
                    "Play only the top of the waste. Cards sent to the foundations stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating facing", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: ALTERNATIONS,
        factory: alternations,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Alternations",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build eight foundations from two decks and seven partly hidden columns.",
                layout: "Seven columns receive seven cards each. Cards two, four and six are face down. The other 55 cards form the stock.",
                stock: "Draw one card at a time onto the waste. There is no redeal.",
                tip: "Free a hidden card by clearing the visible cards above it.",
                objective: "Build eight foundations from Ace through King, two in each suit.",
                moves: &[
                    "Build down in alternating colours. Move an exposed descending run in alternating colours.",
                    "Any card or valid run can fill an empty column.",
                    "Play only the top of the waste. Cards sent to the foundations stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating facing", "no redeal"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: VERTICAL,
        factory: vertical,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Grid(Grid::StockLattice { fan_height: 240 }),
                ..DesktopProfile::DEFAULT
            },
            name: "Vertical",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Clear the table by removing equal ranks in pairs.",
                layout: "Seven open columns hold six cards each except the seven-card middle column. Nine single-card reserves are open.",
                stock: "Cards cannot be drawn or redealt by hand.",
                tip: "Pair cards to reveal the ranks buried deepest in the columns.",
                objective: "Remove all 52 cards in matching pairs.",
                moves: &[
                    "Pair two equal ranks from exposed column ends or the reserves. Reserve cards never refill.",
                    "Suits do not matter when two exposed ranks match.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["equal-rank pairs", "no manual draws"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: PATIENT_PAIRS,
        factory: patient_pairs,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::PairingColumns { columns: 13, refill: false }),
                ..DesktopProfile::DEFAULT
            },
            name: "Patient Pairs",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Clear the table by removing equal ranks in pairs.",
                layout: "Thirteen columns start with four face-up cards each. There are no reserve cards.",
                stock: "Cards cannot be drawn or redealt by hand.",
                tip: "Pair cards to reveal the ranks buried deepest in the columns.",
                objective: "Remove all 52 cards in matching pairs.",
                moves: &[
                    "Pair equal ranks from two exposed column ends. Vacant columns stay empty.",
                    "Suits do not matter when two exposed ranks match.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["equal-rank pairs", "no manual draws"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DOUBLETS,
        factory: doublets,
        metadata: Metadata {
            desktop: DesktopProfile {
                board: BoardProfile::Columns(Strip::PairingColumns { columns: 12, refill: true }),
                ..DesktopProfile::DEFAULT
            },
            name: "Doublets",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Clear the table by removing equal ranks in pairs.",
                layout: "Twelve columns contain four cards each and only their tops are visible. Four cards start in a hidden refill pile.",
                stock: "Cards cannot be drawn or redealt by hand.",
                tip: "Pair cards to reveal the ranks buried deepest in the columns.",
                objective: "Remove all 52 cards in matching pairs.",
                moves: &[
                    "Pair equal ranks at column ends. Removing a pair turns up the newly exposed cards. An emptied column takes one card from the hidden supply if any remain.",
                    "Suits do not matter when two exposed ranks match.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["equal-rank pairs", "no manual draws"],
            navigation: Navigation::Piles,
        },
    },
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
    Definition {
        id: BRISBANE,
        factory: brisbane,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
            name: "Brisbane",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move any exposed tail onto the next higher rank.",
                layout: "Seven columns start with 5, 6, 7, 7, 8, 9 and 10 cards. Five are open in the first three columns and four in each of the others.",
                stock: "The whole deck is on the table; there is no stock or redeal.",
                tip: "Look past the top card when choosing a tail; the whole visible tail can travel.",
                objective: FOUNDATIONS,
                moves: &[
                    "The bottom card of a moved tail must be one rank below the target, regardless of suit and colour.",
                    "Only a King-led tail fills a vacancy in an ordinary move.",
                    "Only the top card can go to a foundation; foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "mixed exposed tails"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: QUEENIE,
        factory: queenie,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
            name: "Queenie",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move Yukon tails and decide when to deal another stock row.",
                layout: "The seven columns start fully open at heights one through seven. The other 24 cards form the stock.",
                stock: "Deal a card face up to every column, even empty ones. The fourth row has only three cards. There is no redeal.",
                tip: "Look past the top card when choosing a tail; the whole visible tail can travel.",
                objective: FOUNDATIONS,
                moves: &[
                    "The bottom card of a moved tail must be one rank below the target and of the opposite colour.",
                    "Only a King-led tail fills a vacancy in an ordinary move.",
                    "Only the top card can go to a foundation; foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["Yukon", "mixed exposed tails"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FLORADORA,
        factory: floradora,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Floradora",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down with single cards and send the Kings to their own home.",
                layout: "Six columns of six open cards; 68 cards in the stock.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Clear a column to make space for a difficult top card.",
                objective: "Build eight suited Ace-to-Queen foundations and place all eight Kings together.",
                moves: &["Move one card onto the next higher rank in any suit, or into an empty column.", "Only the top waste card can be played. Foundation cards stay where they are."],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: NAPOLEONS_SQUARE,
        factory: napoleons_square,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(12)), ..DesktopProfile::DEFAULT },
            name: "Napoleon's Square",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down with suited runs and build up suited foundations.",
                layout: "Twelve columns of four open cards; 56 cards in the stock.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Keep suited sequences together to move several cards in one turn.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &["Place a single card or descending suited run on the next higher card of that suit, or in an empty column.", "Only the top waste card can be played. Foundation cards stay where they are."],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BUSY_ACES,
        factory: busy_aces,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(12)), ..DesktopProfile::DEFAULT },
            name: "Busy Aces",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down with single cards and build eight suited foundations.",
                layout: "12 columns start with 1 open card each; 92 cards remain in the stock.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Keep an empty column available for a waste card that does not fit elsewhere.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move a single card onto the next higher card of the same suit.",
                    "Any single playable card fills a vacant column.",
                    "Only the top waste card can be played. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FAMOUS_FIFTY,
        factory: famous_fifty,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
            name: "Famous Fifty",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down with single cards and build eight suited foundations.",
                layout: "10 columns start with 5 open cards each; 54 cards remain in the stock.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Keep an empty column available for a waste card that does not fit elsewhere.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move a single card onto the next higher card of the same suit.",
                    "Any single playable card fills a vacant column.",
                    "Only the top waste card can be played. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: STREETS,
        factory: streets,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
            name: "Streets",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down with single cards and build eight suited foundations.",
                layout: "10 columns start with 4 open cards each; 64 cards remain in the stock.",
                stock: "Draw one card at a time; the waste cannot be turned over.",
                tip: "Keep an empty column available for a waste card that does not fit elsewhere.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move a single card onto the next higher card of the opposite colour.",
                    "Any single playable card fills a vacant column.",
                    "Only the top waste card can be played. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: TRIGON,
        factory: trigon,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
            name: "Trigon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down in suit and carry suited sequences together.",
                layout: "7 columns start with a staircase from one to 7 cards, with only each top card exposed. The remaining 24 cards form the stock.",
                stock: "Draw one to the waste. When the stock is empty, the waste can be recycled without limit.",
                tip: "Protect vacant columns for Kings and King-led runs.",
                objective: "Build 4 suited foundations from Ace through King.",
                moves: &[
                    "Move a card or suited descending run onto the next higher card of the same suit.",
                    "Only a King or King-led suited run can fill a vacancy.",
                    "Play only the top waste card. Turn an exposed hidden card face up. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["suited sequences", "draw one", "unlimited redeals"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: DOUBLE_TRIGON,
        factory: double_trigon,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::NineCompact), ..DesktopProfile::DEFAULT },
            name: "Double Trigon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down in suit and carry suited sequences together.",
                layout: "9 columns start with a staircase from one to 9 cards, with only each top card exposed. The remaining 59 cards form the stock.",
                stock: "Draw one to the waste. When the stock is empty, the waste can be recycled without limit.",
                tip: "Protect vacant columns for Kings and King-led runs.",
                objective: "Build 8 suited foundations from Ace through King.",
                moves: &[
                    "Move a card or suited descending run onto the next higher card of the same suit.",
                    "Only a King or King-led suited run can fill a vacancy.",
                    "Play only the top waste card. Turn an exposed hidden card face up. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["suited sequences", "draw one", "unlimited redeals"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EIGHT_SAGES,
        factory: eight_sages,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCompact), ..DesktopProfile::DEFAULT },
            name: "Eight Sages",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down from the waste only; tableau tops may go to foundations.",
                layout: "Eight columns and the waste start with one open card each; 95 are left in the stock.",
                stock: "Draw one card at a time; the waste can be recycled once.",
                tip: "Avoid burying a useful card under a waste card that will not soon go home.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Play the top waste card onto the next higher tableau card of the opposite colour or into any vacancy.",
                    "Move top cards from the tableau or waste to suited foundations. No moves between columns or back from foundations.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "draw one", "one redeal", "waste only"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: LEXINGTON_HARP,
        factory: lexington_harp,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Lexington Harp",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move exposed tails and add more cards a row at a time.",
                layout: "8 columns have one through 8 cards, with only their top cards open. The stock has 68 cards.",
                stock: "Deal one open card to each column, even vacant ones. The final row deals 4 cards from the left. No redeal.",
                tip: "Use vacancies to uncover more cards before dealing another row.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move any exposed tail; its bottom card must fit on the next higher rank of the opposite colour.",
                    "Any exposed tail can fill a vacancy, and newly exposed hidden cards turn up.",
                    "Only a single top card goes home; foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "Yukon", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BRUNSWICK,
        factory: brunswick,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Brunswick",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move exposed tails and add more cards a row at a time.",
                layout: "8 columns have one through 8 cards, with every card open. The stock has 68 cards.",
                stock: "Deal one open card to each column, even vacant ones. The final row deals 4 cards from the left. No redeal.",
                tip: "Use vacancies to uncover more cards before dealing another row.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move any exposed tail; its bottom card must fit on the next higher rank of the opposite colour.",
                    "Any exposed tail can fill a vacancy, and newly exposed hidden cards turn up.",
                    "Only a single top card goes home; foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "Yukon", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: MISSISSIPPI,
        factory: mississippi,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Mississippi",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move exposed tails and add more cards a row at a time.",
                layout: "7 columns have one through 7 cards, with only their top cards open. The stock has 76 cards.",
                stock: "Deal one open card to each column, even vacant ones. The final row deals 6 cards from the left. No redeal.",
                tip: "Use vacancies to uncover more cards before dealing another row.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move any exposed tail; its bottom card must fit on the next higher rank of the opposite colour.",
                    "Any exposed tail can fill a vacancy, and newly exposed hidden cards turn up.",
                    "Only a single top card goes home; foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "Yukon", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: GRIFFON,
        factory: griffon,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Griffon",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Move exposed tails and add more cards a row at a time.",
                layout: "7 columns have one through 7 cards, with every card open. The stock has 76 cards.",
                stock: "Deal one open card to each column, even vacant ones. The final row deals 6 cards from the left. No redeal.",
                tip: "Use vacancies to uncover more cards before dealing another row.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move any exposed tail; its bottom card must fit on the next higher rank of the opposite colour.",
                    "Any exposed tail can fill a vacancy, and newly exposed hidden cards turn up.",
                    "Only a single top card goes home; foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "Yukon", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: GYPSY,
        factory: gypsy,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Gypsy",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build alternating-colour runs and deal rows from the stock.",
                layout: "Eight columns each start with two hidden and one exposed card. The other 80 cards form the stock.",
                stock: "Deal one open card to every column, even vacant ones. No redeal.",
                tip: "Uncover cards and make vacancies before dealing another row.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move a single card or alternating-colour descending run onto the next higher card of the opposite colour, or into a vacancy.",
                    "Foundation tops can return to a legal column or move to the other foundation of their suit when accepted.",

                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating colours", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: YEAST_DOUGH,
        factory: yeast_dough,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Yeast Dough",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build alternating-colour runs and deal rows from the stock.",
                layout: "Eight columns each start with three open cards. The other 80 cards form the stock.",
                stock: "Deal one open card to every column, even vacant ones. No redeal.",
                tip: "Uncover cards and make vacancies before dealing another row.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move a single card or alternating-colour descending run onto the next higher card of the opposite colour, or into a vacancy.",
                    "Foundation tops can return to a legal column or move to the other foundation of their suit when accepted.",

                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating colours", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: NOMAD,
        factory: nomad,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Nomad",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build alternating-colour runs and deal rows from the stock.",
                layout: "Eight columns each start with four open cards. A single-card cell starts empty. The other 72 cards form the stock.",
                stock: "Deal one open card to every column, even vacant ones. No redeal.",
                tip: "Use the cell to set a card aside while uncovering the next useful rank.",
                objective: "Build eight suited foundations from Ace through King.",
                moves: &[
                    "Move a single card or alternating-colour descending run onto the next higher card of the opposite colour, or into a vacancy.",
                    "Foundation tops can return to a legal column or move to the other foundation of their suit when accepted.",
                    "The cell can hold a single tableau or foundation top; play its card to a legal tableau or foundation.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["two decks", "alternating colours", "stock rows"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: PORTUGUESE_SOLITAIRE,
        factory: portuguese_solitaire,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::ThirteenHomes), ..DesktopProfile::DEFAULT },
            name: "Portuguese Solitaire",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by rank and reserve vacancies for Kings.",
                layout: "Thirteen open columns of four cards, dealt without rearranging Kings.",
                stock: "All cards start on the table; there is no stock.",
                tip: "An empty column gives an exposed King somewhere to go.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card onto a card exactly one rank higher, regardless of suit or colour.",
                    "Only a King fills an empty column.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["open tableau", "one card at a time"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: REALM,
        factory: realm,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Realm",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build in both directions and send cards to either end of each suit.",
                layout: "Four open columns of seven cards followed by four open columns of six.",
                stock: "All cards start on the table; there is no stock.",
                tip: "A middle rank can fit either home as the two ends of its suit approach.",
                objective: "Move all 52 cards to the eight suited foundations, four rising from Ace and four falling from King.",
                moves: &[
                    "Move one card onto an adjacent rank of the opposite colour, up or down. Ace and King do not touch.",
                    "A vacant column cannot be refilled.",
                    "The first four foundations start at Ace and build up in suit. The last four start at King and build down in suit. Foundation cards stay there.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["open tableau", "two foundation directions"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KING_ALBERT,
        factory: king_albert,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "King Albert",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down on the tableau with a reserve that can only be used once.",
                layout: "Nine open columns of one through nine cards and seven single-card reserves.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Use a reserve card only when it creates a useful destination or goes home.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time onto the next higher card of the opposite colour.",
                    "Any otherwise movable card or run can fill a vacant column; no card can return to a reserve spot.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["one-way reserve", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: RAGLAN,
        factory: raglan,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Raglan",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down on the tableau with a reserve that can only be used once.",
                layout: "Nine open columns of one through seven cards, then two more of seven. Six cards sit in single-card reserves. Aces start at home.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Use a reserve card only when it creates a useful destination or goes home.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time onto the next higher card of the opposite colour.",
                    "Any otherwise movable card or run can fill a vacant column; no card can return to a reserve spot.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["one-way reserve", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BRIGADE,
        factory: brigade,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Brigade",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down on the tableau with a reserve that can only be used once.",
                layout: "Seven open columns of five and thirteen single-card reserves. Aces start at home.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Use a reserve card only when it creates a useful destination or goes home.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time onto the next higher rank in any suit or colour.",
                    "Any otherwise movable card or run can fill a vacant column; no card can return to a reserve spot.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["one-way reserve", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: STONEWALL,
        factory: stonewall,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveRows), ..DesktopProfile::DEFAULT },
            name: "Stonewall",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down on the tableau with a reserve that can only be used once.",
                layout: "Six columns of six cards, alternating face down and face up, plus sixteen open single-card reserves.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Use a reserve card only when it creates a useful destination or goes home.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move a card or packed descending alternating-colour run onto the next higher card of the opposite colour. Turn newly exposed cards up.",
                    "Any otherwise movable card or run can fill a vacant column; no card can return to a reserve spot.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["one-way reserve", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: NEEDLE,
        factory: needle,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Needle",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down by alternating colour with one stacked reserve.",
                layout: "Nine open columns of 8, 8, 4, 2, 0, 2, 4, 8 and 8 cards. An eight-card reserve sits above them.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Only the top reserve card can move.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time onto the next higher card of the opposite colour or to an empty column.",
                    "A top card from a column or foundation can be parked in the reserve until it reaches eighteen cards.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["stacked reserve", "alternating colours"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: HAYSTACK,
        factory: haystack,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Haystack",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down by alternating colour with one stacked reserve.",
                layout: "Nine open columns of 8, 8, 4, 2, 0, 2, 4, 8 and 8 cards. An eight-card reserve sits above them.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Only the top reserve card can move.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time onto the next higher card of the opposite colour or to an empty column.",
                    "A top card from a column or foundation can be parked in the reserve only while it holds fewer than eight cards.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["stacked reserve", "alternating colours"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: PITCHFORK,
        factory: pitchfork,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Pitchfork",
            family: Family::Klondike,
            rules: RuleText {
                summary: "Build down by alternating colour with one stacked reserve.",
                layout: "Nine open columns of 8, 8, 4, 2, 0, 2, 4, 8 and 8 cards. An eight-card reserve sits above them.",
                stock: "All cards start on the board; there is no stock.",
                tip: "Only the top reserve card can move.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move one card at a time onto the next higher card of the opposite colour or to an empty column.",
                    "The reserve is one way: no card may be parked in it.",
                    "Build up in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["stacked reserve", "alternating colours"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BOX_FAN,
        factory: box_fan,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 128 }), ..DesktopProfile::DEFAULT },
            name: "Box Fan",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four suited foundations from the exposed fans.",
                layout: "Sixteen open fans of three cards form a square. All four Aces start at home.",
                stock: "All cards start on the board; there is no stock or redeal.",
                tip: "Save a vacant fan for a King.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move a single card onto the next higher rank of the opposite colour.",
                    "Only a King or a legal King-led run may fill a vacant fan.",
                    "Build up in suit from Ace. A foundation top can return to a legal fan.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CEILING_FAN,
        factory: ceiling_fan,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Fans(9)), ..DesktopProfile::DEFAULT },
            name: "Ceiling Fan",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four suited foundations from the exposed fans.",
                layout: "Seventeen open fans of three cards plus a final one-card fan. Foundations start empty.",
                stock: "All cards start on the board; there is no stock or redeal.",
                tip: "Save a vacant fan for a King.",
                objective: FOUNDATIONS,
                moves: &[
                    "Move a single card onto the next higher rank of the opposite colour.",
                    "Only a King or a legal King-led run may fill a vacant fan.",
                    "Build up in suit from Ace. A foundation top can return to a legal fan.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FREE_FAN,
        factory: free_fan,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 155 }), ..DesktopProfile::DEFAULT },
            name: "Free Fan",
            family: Family::Other,
            rules: RuleText {
                summary: "Build four suited foundations from the exposed fans.",
                layout: "Seventeen open fans of three cards, one final single card, and two empty cells.",
                stock: "All cards start on the board; there is no stock or redeal.",
                tip: "Save a vacant fan for a King.",
                objective: FOUNDATIONS,
                moves: &[
                    "Build down in suit. Move one card plus one per empty cell as a suited run; vacant fans do not add capacity.",
                    "Only a King or a legal King-led run may fill a vacant fan.",
                    "Build up in suit from Ace. A foundation top can return to a legal fan.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["fans", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SIMPLE_CARLO,
        factory: simple_carlo,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::FiveByFive), ..DesktopProfile::DEFAULT },
            name: "Simple Carlo",
            family: Family::Pyramid,
            rules: RuleText {
                summary: "Pair equal ranks anywhere on the board.",
                layout: "Twenty-five open cards form a five-by-five grid; twenty-seven more are in stock.",
                stock: "After each pair, the remaining cards slide forward in reading order and stock cards fill the trailing spaces automatically.",
                tip: "There is no need to wait for matching cards to touch.",
                objective: "Discard all 52 cards in matching pairs.",
                moves: &[
                    "Select or drag together two different cards of the same rank, regardless of location or suit.",
                    "The grid keeps sliding forward after the stock empties. There is no separate Fill action or redeal.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["equal ranks", "grid", "pairs"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: BOARD_PATIENCE,
        factory: board_patience,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Board Patience",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build up or down by alternating colour; all homes start on the opening rank.",
                layout: "The first card is dealt to its suited home. The first column holds six open cards; nine more hold five each.",
                stock: "All cards start on the table; there is no stock.",
                tip: "Look for moves between King and Ace in either direction.",
                objective: "Move all 52 cards to the four suited foundations.",
                moves: &[
                    "Move one card to the next higher or lower rank of the opposite colour, wrapping between King and Ace.",
                    "Any single playable card fills a vacancy, including from a foundation.",
                    "An empty home accepts its own suit at the opening rank, even if all homes are empty. Then build up in suit, wrapping from King to Ace.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["open tableau", "wrapping ranks", "seeded foundation"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: CASTLE_OF_INDOLENCE,
        factory: castle_of_indolence,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 260 }), ..DesktopProfile::DEFAULT },
            name: "Castle of Indolence",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by rank and work through four reserves.",
                layout: "Eight open columns of seven, seven, seven, seven, six, six, six and six cards. Four open reserves hold thirteen cards each.",
                stock: "There is no stock or redeal.",
                tip: "Play an exposed reserve card to uncover the next one.",
                objective: "Move all 104 cards to the eight Ace-to-King foundations.",
                moves: &[
                    "Move a top column or reserve card onto the next higher rank in any suit, or to a vacant column.",
                    "Play only the top card of a reserve. No card may return to a reserve.",
                    "Any Ace starts a home. Build up by rank without regard to suit. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundation building", "single cards"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: FOUR_SEASONS,
        factory: four_seasons,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 128 }), ..DesktopProfile::DEFAULT },
            name: "Four Seasons",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down around the centre and up from the initial rank at the corners.",
                layout: "Five open piles form a cross. One card starts in its matching foundation and one is already in the waste.",
                stock: "Draw one card at a time. The 45 stock cards get one pass.",
                tip: "An empty centre or arm can park a difficult waste card.",
                objective: "Move all 52 cards to the four suited foundations.",
                moves: &[
                    "Move a top card onto the next higher rank of any suit, wrapping between King and Ace.",
                    "Any single playable card fills a vacancy. Only the top waste card can move.",
                    "Build suited foundations up from the opening rank, wrapping from King to Ace. Foundation cards stay where they are.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundation building", "single cards"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: INDIAN,
        factory: indian,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::WideStock(10)), ..DesktopProfile::DEFAULT },
            name: "Indian",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down across different suits and clear the hidden cards.",
                layout: "Ten columns start with a hidden card under two open cards. One open card starts in the waste.",
                stock: "Draw one card at a time. The 73 stock cards get one pass.",
                tip: "A card of the same colour can fit, provided its suit is different.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move one top card onto the next higher rank of a different suit or into a vacancy.",
                    "Turn newly exposed cards up. Only the top waste card can move.",
                    "Start each suited foundation with an Ace. A foundation top can return to a legal column or move to the other foundation of its suit if it fits.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["foundation building", "single cards"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: EIGHT_TIMES_EIGHT,
        factory: eight_times_eight,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Columns(Strip::EightCompact), ..DesktopProfile::DEFAULT },
            name: "8 × 8",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down with alternating colours across eight columns.",
                layout: "Eight open columns of eight cards with one open waste card.",
                stock: "Draw one at a time from the 39 stock cards. The waste may be recycled without limit.",
                tip: "Use a vacant column to move a long run out of the way.",
                objective: "Move all 104 cards to the eight suited Ace-to-King foundations.",
                moves: &[
                    "Move a top card or a descending alternating-colour sequence onto the next higher rank of the opposite colour.",
                    "Any single playable card or valid run can fill a vacancy. Only the top waste card can move.",
                    "Build each home in suit from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["packed runs", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: SINGLE_RAIL,
        factory: single_rail,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "Single Rail",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down by rank on four columns.",
                layout: "Four columns start with one open card each; the waste already holds one card.",
                stock: "Draw one card at a time from the 47 stock cards. There is no redeal.",
                tip: "Keep a vacancy free for the next waste card or a descending run.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Move one top card or a descending run onto the next higher rank, regardless of suit and colour.",
                    "Any single playable card or valid run fills a vacancy. Only the top waste card can move.",
                    "Build suited homes from Ace. A foundation top can return to a legal column.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["packed runs", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
    Definition {
        id: KING_CELL,
        factory: king_cell,
        metadata: Metadata {
            desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
            name: "KingCell",
            family: Family::FreeCell,
            rules: RuleText {
                summary: "Build down regardless of suit and colour, keeping cells free for longer runs.",
                layout: "Eight exposed columns hold 7, 7, 7, 7, 6, 6, 6 and 6 cards. Four cells and four homes start empty.",
                stock: "All cards are dealt; there is no stock.",
                tip: "Keep cells empty when you need to move several cards together.",
                objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
                moves: &[
                    "Build down one rank at a time in any suits or colours. A run can move up to one card plus one per empty cell.",
                    "Only a King or a legal King-led run can fill a vacancy. Empty columns do not add to run capacity.",
                    "Each cell holds one card and each home builds up in suit from Ace. A foundation top can return to a legal column or cell.",
                ],
            },
            difficulty: Difficulty::Moderate,
            tags: &["packed runs", "foundation building"],
            navigation: Navigation::Piles,
        },
    },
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

/// Resolve the built-in spec for an engine game ID.
pub fn lookup(id: &GameId) -> Option<&'static Entry> {
    lookup_str(id.as_str())
}

/// Resolve a stored string exactly, without interpreting a native codec key.
pub fn lookup_str(id: &str) -> Option<&'static Entry> {
    entries().iter().find(|entry| entry.id().as_str() == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Game as _, ZoneRole};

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
            forty_thieves(),
            copper_gate(),
            evening_star(),
            turning_mill(),
            twin_falls(),
            sun_vault(),
            hidden_brook(),
            garden_maze(),
            echo_chamber(),
            archipelago(),
            royal_fountain(),
            spring_well(),
            autumn_loop(),
            dawn_chorus(),
            river_junction(),
            slate_quarry(),
            spiral_court(),
            kings_ferry(),
            stone_orchard(),
            crosscurrent(),
            sunrise_ridge(),
            rainfall(),
            amber_lock(),
            north_wind(),
            redwood_trail(),
            crown_relay(),
            silver_spire(),
            three_keys(),
            lantern_walk(),
            glass_arcade(),
            kingfisher(),
            pocket_parade(),
            mirror_hall(),
            snow_bridge(),
            harbor_lights(),
            high_meadow(),
            tidal_ring(),
            painted_steps(),
            moon_ladder(),
            switchback(),
            silk_road(),
            canfield(),
            accordion(),
            clock(),
            streets_and_alleys(),
            simple_simon(),
            australian_patience(),
            alaska(),
            double_klondike(),
            thirteens(),
            emperor(),
            links(),
            rank_and_file(),
            corner_suite(),
            scorpion(),
            golf_rush(),
            fourteen_out(),
            batsford(),
            black_hole(),
            forty_and_eight(),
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
            westcliff(),
            giza(),
            gaps(),
            fortress(),
            simple_pairs(),
            trefoil(),
            sir_tommy(),
            deuces(),
            cruel(),
            limited(),
            lucas(),
            maria(),
            napoleons_shoulder(),
            diplomat(),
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
            interchange(),
            breakwater(),
            alternations(),
            vertical(),
            patient_pairs(),
            doublets(),
            acme(),
            chameleon(),
            brisbane(),
            queenie(),
            floradora(),
            napoleons_square(),
            busy_aces(),
            famous_fifty(),
            streets(),
            trigon(),
            double_trigon(),
            eight_sages(),
            lexington_harp(),
            brunswick(),
            mississippi(),
            griffon(),
            gypsy(),
            yeast_dough(),
            nomad(),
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
            indian(),
            eight_times_eight(),
            single_rail(),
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
