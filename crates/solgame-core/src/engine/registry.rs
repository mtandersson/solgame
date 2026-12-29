//! Built-in generic specs and catalog metadata, in native catalog order.
//! These IDs belong to the rules engine, not the native storage codecs.

use std::sync::{Arc, LazyLock};

use super::{rule_text, GameId, GameSpec, RuleGame, SpecError};

/// The group a game is listed under in the library. Most follow the folders in
/// `games`; a game goes where a player would look for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Thirteen short columns of open cards and no stock.
    BakersDozen,
    /// Foundations that follow their own arithmetic, fed from holding piles.
    Calculation,
    /// A face-down or stacked reserve and foundations that start on a dealt rank.
    Canfield,
    /// Open rows beside the foundations, one card at a time and no stock.
    Castles,
    /// One deck with both holding cells and a stock.
    CellsAndStock,
    Fans,
    FortyThieves,
    FreeCell,
    Golf,
    Klondike,
    /// Rows of cards count as hands of poker or cribbage.
    Hands,
    /// All cards lie in one row that closes up.
    Row,
    /// Single cards that move into the gaps of a grid.
    Gaps,
    /// Find pairs among hidden cards.
    Memory,
    /// Remove cards of equal rank.
    Pairs,
    /// Open reserve cards that can be played but not put back.
    Reserves,
    /// A few short piles, kept going from the stock and waste.
    ShortPiles,
    Spider,
    /// Remove cards that add up to a number: Pyramid, Elevens.
    Pyramid,
    /// Move any face-up card together with everything on top of it.
    Yukon,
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
    StockLattice {
        fan_height: u16,
    },
    /// Three- and four-deck tables: the app derives the rows and the card size
    /// from the piles the game has.
    Large,
    LayeredCells,
    ReserveRows,
    PyramidWithSides,
    ReserveStrip,
    FourByThirteen,
    ReserveAndHomes,
    ThreeByThree,
    FiveByFive,
    FiveAcross,
    /// Single cards in even rows, as large as the window allows (memory games and
    /// squares of poker hands).
    Even,
    ReserveColumns,
    /// Columns whose first cards overlap like a wall, each row on the one before.
    Layers,
    PackedRows,
    Dial,
    Peaks,
    /// Twelve foundations round a clock face, with the columns beside it.
    ClockFace,
    /// Sixteen or so columns in an arc that opens upwards, around the foundations.
    Crescent,
    /// Three rows of small piles over a row of reserves, with the stock at the right.
    Gallery,
    /// Every pile has a place of its own: [`ZoneSpec::grid`](super::ZoneSpec::grid)
    /// counts half cards across and quarters of a card down.
    Placed,
    /// Pyramids of any size, also upside down or side by side.
    Pyramids,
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
}

impl DesktopProfile {
    pub const DEFAULT: Self = Self {
        board: BoardProfile::Automatic,
        activation: Activation::Automatic,
        focus: FocusPolicy::Automatic,
        fan_all: false,
        safe_home: false,
    };

    /// The defaults on this grid.
    pub(crate) const fn grid(grid: Grid) -> Self {
        Self {
            board: BoardProfile::Grid(grid),
            ..Self::DEFAULT
        }
    }

    /// The defaults on this strip of columns.
    pub(crate) const fn columns(strip: Strip) -> Self {
        Self {
            board: BoardProfile::Columns(strip),
            ..Self::DEFAULT
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub desktop: DesktopProfile,
    pub name: &'static str,
    /// What else players call this game; the Game Library finds it by these too.
    pub other_names: &'static [&'static str],
    pub family: Family,
    pub rules: RuleText,
    /// What the game itself says, before its rules fill in the rest.
    pub(super) written: RuleText,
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

impl RuleText {
    /// For the parts that a game leaves to its rules: `objective`, `stock` and
    /// `moves` are then written from the [`GameSpec`].
    pub(crate) const FROM_SPEC: Self = Self {
        summary: "",
        layout: "",
        objective: "",
        stock: "",
        tip: "",
        moves: &[],
    };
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
}

#[derive(Clone, Copy)]
pub(crate) struct Definition {
    identity: BuiltinIdentity,
    factory: fn() -> Arc<GameSpec>,
    metadata: Metadata,
}

impl Definition {
    pub(crate) const fn from_identity(
        identity: BuiltinIdentity,
        factory: fn() -> Arc<GameSpec>,
        details: CatalogDetails,
    ) -> Self {
        Self {
            identity,
            factory,
            metadata: Metadata {
                desktop: details.desktop,
                name: identity.catalog_name(),
                other_names: &[],
                family: details.family,
                rules: details.rules,
                written: details.rules,
                difficulty: details.difficulty,
                tags: details.tags,
                navigation: Navigation::Piles,
            },
        }
    }

    /// Left and Right stop at every open card instead of every pile.
    pub(crate) const fn exposed_cards(mut self) -> Self {
        self.metadata.navigation = Navigation::ExposedCards;
        self
    }

    /// Other names of exactly this game, not of its variants.
    pub(crate) const fn also_called(mut self, names: &'static [&'static str]) -> Self {
        self.metadata.other_names = names;
        self
    }
}

static DEFINITIONS: &[Definition] = &[
    crate::games::klondike::draw_one::DEFINITION,
    crate::games::klondike::draw_three::DEFINITION,
    crate::games::freecell::classic::DEFINITION,
    crate::games::spider::one_suit::DEFINITION,
    crate::games::removal::pyramid::DEFINITION,
    crate::games::golf::classic::DEFINITION,
    crate::games::golf::tripeaks::DEFINITION,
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
    crate::games::canfield::classic::DEFINITION,
    crate::games::other::accordion::DEFINITION,
    crate::games::other::clock::DEFINITION,
    crate::games::streets_and_alleys::classic::DEFINITION,
    crate::games::spider::simple_simon::DEFINITION,
    crate::games::yukon::australian_patience::DEFINITION,
    crate::games::klondike::alaska::DEFINITION,
    crate::games::klondike::double_klondike::DEFINITION,
    crate::games::pairing::thirteens::DEFINITION,
    crate::games::forty_thieves::emperor::DEFINITION,
    crate::games::removal::links::DEFINITION,
    crate::games::forty_thieves::rank_and_file::DEFINITION,
    crate::games::other::corner_suite::DEFINITION,
    crate::games::spider::scorpion::DEFINITION,
    crate::games::golf::golf_rush::DEFINITION,
    crate::games::pairing::fourteen_out::DEFINITION,
    crate::games::klondike::batsford::DEFINITION,
    crate::games::golf::black_hole::DEFINITION,
    crate::games::forty_thieves::forty_and_eight::DEFINITION,
    crate::games::golf::robert::DEFINITION,
    crate::games::flower_garden::classic::DEFINITION,
    crate::games::removal::aces_up::DEFINITION,
    crate::games::fan::classic::DEFINITION,
    crate::games::fan::shamrocks::DEFINITION,
    crate::games::flower_garden::wildflower::DEFINITION,
    crate::games::removal::five_piles::DEFINITION,
    crate::games::bakers_dozen::classic::DEFINITION,
    crate::games::freecell::forecell::DEFINITION,
    crate::games::pairing::monte_carlo::DEFINITION,
    crate::games::pairing::aces_square::DEFINITION,
    crate::games::pairing::neighbour::DEFINITION,
    crate::games::pairing::elevens::DEFINITION,
    crate::games::pairing::tens::DEFINITION,
    crate::games::pairing::fifteens::DEFINITION,
    crate::games::other::trusty_twelve::DEFINITION,
    crate::games::other::bristol::DEFINITION,
    crate::games::pairing::nestor::DEFINITION,
    crate::games::forty_thieves::westcliff::DEFINITION,
    crate::games::removal::giza::DEFINITION,
    crate::games::gap_rows::gaps::DEFINITION,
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
    crate::games::canfield::acme::DEFINITION,
    crate::games::canfield::chameleon::DEFINITION,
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
    crate::games::klondike::pantagruel::DEFINITION,
    crate::games::klondike::harp::DEFINITION,
    crate::games::klondike::endless_harp::DEFINITION,
    crate::games::klondike::carlton::DEFINITION,
    crate::games::klondike::double_easthaven::DEFINITION,
    crate::games::klondike::somerset::DEFINITION,
    crate::games::klondike::morehead::DEFINITION,
    crate::games::klondike::pas_seul::DEFINITION,
    crate::games::klondike::motley::DEFINITION,
    crate::games::klondike::smokey::DEFINITION,
    crate::games::klondike::athena::DEFINITION,
    crate::games::klondike::gold_mine::DEFINITION,
    crate::games::klondike::whitehorse::DEFINITION,
    crate::games::klondike::spike::DEFINITION,
    crate::games::klondike::steve::DEFINITION,
    crate::games::klondike::batsford_again::DEFINITION,
    crate::games::klondike::lanes::DEFINITION,
    crate::games::klondike::eternal_triangle::DEFINITION,
    crate::games::klondike::suit_triangle::DEFINITION,
    crate::games::klondike::brazilian::DEFINITION,
    crate::games::klondike::irmgard::DEFINITION,
    crate::games::klondike::lady_jane::DEFINITION,
    crate::games::klondike::inquisitor::DEFINITION,
    crate::games::klondike::agnes_sorel::DEFINITION,
    crate::games::klondike::triple_klondike::DEFINITION,
    crate::games::klondike::quadruple_klondike::DEFINITION,
    crate::games::klondike::quadruple_trigon::DEFINITION,
    crate::games::klondike::triple_easthaven::DEFINITION,
    crate::games::yukon::triple_yukon::DEFINITION,
    crate::games::yukon::quadruple_yukon::DEFINITION,
    crate::games::yukon::triple_russian::DEFINITION,
    crate::games::forty_thieves::sixty_thieves::DEFINITION,
    crate::games::forty_thieves::eighty_thieves::DEFINITION,
    crate::games::forty_thieves::double_limited::DEFINITION,
    crate::games::forty_thieves::marie_rose::DEFINITION,
    crate::games::forty_thieves::malmaison::DEFINITION,
    crate::games::forty_thieves::triple_interchange::DEFINITION,
    crate::games::forty_thieves::quadruple_interchange::DEFINITION,
    crate::games::freecell::triple_freecell::DEFINITION,
    crate::games::freecell::freecell_three_deck::DEFINITION,
    crate::games::freecell::freecell_four_deck::DEFINITION,
    crate::games::spider::spider_three_deck::DEFINITION,
    crate::games::spider::big_spider::DEFINITION,
    crate::games::spider::huge_spider::DEFINITION,
    crate::games::spider::triple_scorpion::DEFINITION,
    crate::games::canfield::triple_canfield::DEFINITION,
    crate::games::canfield::quadruple_canfield::DEFINITION,
    crate::games::foundation_routes::racing_aces::DEFINITION,
    crate::games::foundation_routes::double_aces_and_kings::DEFINITION,
    crate::games::supply::leap_year::DEFINITION,
    crate::games::streets_and_alleys::castle_mount::DEFINITION,
    crate::games::pairing::triple_fourteens::DEFINITION,
    crate::games::freecell::bakers_two_deck::DEFINITION,
    crate::games::freecell::bath::DEFINITION,
    crate::games::freecell::challenge_freecell::DEFINITION,
    crate::games::freecell::super_challenge_freecell::DEFINITION,
    crate::games::freecell::chinese_freecell::DEFINITION,
    crate::games::freecell::double_freecell::DEFINITION,
    crate::games::freecell::double_sea_towers::DEFINITION,
    crate::games::freecell::eight_on::DEFINITION,
    crate::games::freecell::four_by_ten::DEFINITION,
    crate::games::freecell::halfcell::DEFINITION,
    crate::games::freecell::repair::DEFINITION,
    crate::games::freecell::selective_freecell::DEFINITION,
    crate::games::freecell::six_by_four::DEFINITION,
    crate::games::freecell::two_cell::DEFINITION,
    crate::games::freecell::three_cell::DEFINITION,
    crate::games::freecell::ten_by_one::DEFINITION,
    crate::games::freecell::tuxedo::DEFINITION,
    crate::games::freecell::penguin::DEFINITION,
    crate::games::freecell::opus::DEFINITION,
    crate::games::freecell::freecell_duplex::DEFINITION,
    crate::games::spider::beetle::DEFINITION,
    crate::games::spider::fair_maids::DEFINITION,
    crate::games::spider::trillium::DEFINITION,
    crate::games::spider::lily::DEFINITION,
    crate::games::spider::chinese_spider::DEFINITION,
    crate::games::spider::freds_spider::DEFINITION,
    crate::games::spider::incompatibility::DEFINITION,
    crate::games::spider::spidike::DEFINITION,
    crate::games::spider::simon_jester::DEFINITION,
    crate::games::spider::mrs_mop::DEFINITION,
    crate::games::spider::wasp::DEFINITION,
    crate::games::spider::scorpion_tail::DEFINITION,
    crate::games::spider::scorpion_head::DEFINITION,
    crate::games::spider::double_scorpion::DEFINITION,
    crate::games::spider::applegate::DEFINITION,
    crate::games::spider::three_blind_mice::DEFINITION,
    crate::games::spider::farmers_wife::DEFINITION,
    crate::games::spider::how_they_run::DEFINITION,
    crate::games::yukon::chinese_solitaire::DEFINITION,
    crate::games::yukon::dragon::DEFINITION,
    crate::games::yukon::double_russian::DEFINITION,
    crate::games::yukon::russian_cell::DEFINITION,
    crate::games::yukon::ten_across::DEFINITION,
    crate::games::yukon::yukon_one_suit::DEFINITION,
    crate::games::yukon::outback::DEFINITION,
    crate::games::yukon::adelaide::DEFINITION,
    crate::games::forty_thieves::number_ten::DEFINITION,
    crate::games::forty_thieves::little_forty::DEFINITION,
    crate::games::forty_thieves::big_forty::DEFINITION,
    crate::games::forty_thieves::ali_baba::DEFINITION,
    crate::games::forty_thieves::cassim::DEFINITION,
    crate::games::forty_thieves::roosevelt::DEFINITION,
    crate::games::forty_thieves::san_juan_hill::DEFINITION,
    crate::games::forty_thieves::waning_moon::DEFINITION,
    crate::games::forty_thieves::lucas_leaps::DEFINITION,
    crate::games::forty_thieves::thirty_nine_steps::DEFINITION,
    crate::games::forty_thieves::eclipse::DEFINITION,
    crate::games::forty_thieves::waxing_moon::DEFINITION,
    crate::games::forty_thieves::thieves_of_egypt::DEFINITION,
    crate::games::forty_thieves::cleopatra::DEFINITION,
    crate::games::forty_thieves::red_and_black::DEFINITION,
    crate::games::forty_thieves::three_pirates::DEFINITION,
    crate::games::forty_thieves::mamy_susan::DEFINITION,
    crate::games::forty_thieves::little_napoleon::DEFINITION,
    crate::games::forty_thieves::mcclellan::DEFINITION,
    crate::games::forty_thieves::waterloo::DEFINITION,
    crate::games::forty_thieves::double_rail::DEFINITION,
    crate::games::forty_thieves::forty_nine::DEFINITION,
    crate::games::forty_thieves::lower_48::DEFINITION,
    crate::games::forty_thieves::midshipman::DEFINITION,
    crate::games::forty_thieves::unlimited::DEFINITION,
    crate::games::forty_thieves::single_interchange::DEFINITION,
    crate::games::forty_thieves::elba::DEFINITION,
    crate::games::forty_thieves::robie::DEFINITION,
    crate::games::forty_thieves::fortunes_favor::DEFINITION,
    crate::games::forty_thieves::preference::DEFINITION,
    crate::games::forty_thieves::stages::DEFINITION,
    crate::games::forty_thieves::courtyard::DEFINITION,
    crate::games::forty_thieves::dimes::DEFINITION,
    crate::games::forty_thieves::fours_up::DEFINITION,
    crate::games::forty_thieves::jacks_in_the_box::DEFINITION,
    crate::games::forty_thieves::threes_company::DEFINITION,
    crate::games::forty_thieves::eights_down::DEFINITION,
    crate::games::forty_thieves::penta::DEFINITION,
    crate::games::forty_thieves::cast_out_nines::DEFINITION,
    crate::games::forty_thieves::parliament::DEFINITION,
    crate::games::forty_thieves::rows_of_four::DEFINITION,
    crate::games::forty_thieves::lady_palk::DEFINITION,
    crate::games::forty_thieves::corona::DEFINITION,
    crate::games::forty_thieves::quadrangle::DEFINITION,
    crate::games::streets_and_alleys::bastion::DEFINITION,
    crate::games::streets_and_alleys::selective_castle::DEFINITION,
    crate::games::streets_and_alleys::penelopes_web::DEFINITION,
    crate::games::streets_and_alleys::private_lane::DEFINITION,
    crate::games::streets_and_alleys::lasker::DEFINITION,
    crate::games::streets_and_alleys::exiled_kings::DEFINITION,
    crate::games::streets_and_alleys::beleaguered_fortress::DEFINITION,
    crate::games::streets_and_alleys::canister::DEFINITION,
    crate::games::streets_and_alleys::american_canister::DEFINITION,
    crate::games::streets_and_alleys::british_canister::DEFINITION,
    crate::games::bakers_dozen::stewart::DEFINITION,
    crate::games::bakers_dozen::good_measure::DEFINITION,
    crate::games::bakers_dozen::spanish::DEFINITION,
    crate::games::bakers_dozen::vineyard::DEFINITION,
    crate::games::bakers_dozen::winery::DEFINITION,
    crate::games::klondike::queen_victoria::DEFINITION,
    crate::games::klondike::muse::DEFINITION,
    crate::games::klondike::big_bertha::DEFINITION,
    crate::games::klondike::trevi_garden::DEFINITION,
    crate::games::bakers_dozen::bisley::DEFINITION,
    crate::games::canfield::three_demons::DEFINITION,
    crate::games::golf::all_in_a_row::DEFINITION,
    crate::games::golf::putt_putt::DEFINITION,
    crate::games::golf::panther_creek::DEFINITION,
    crate::games::golf::lincoln_greens::DEFINITION,
    crate::games::golf::binary_star::DEFINITION,
    crate::games::golf::eliminator::DEFINITION,
    crate::games::golf::ants::DEFINITION,
    crate::games::golf::escalator::DEFINITION,
    crate::games::removal::double_pyramid::DEFINITION,
    crate::games::removal::king_tut::DEFINITION,
    crate::games::removal::triangle::DEFINITION,
    crate::games::removal::eleven_triangle::DEFINITION,
    crate::games::removal::cheops::DEFINITION,
    crate::games::removal::pharaohs::DEFINITION,
    crate::games::removal::pyramid_dozen::DEFINITION,
    crate::games::removal::dark_pyramid::DEFINITION,
    crate::games::klondike::agnes_bernauer::DEFINITION,
    crate::games::klondike::usk::DEFINITION,
    crate::games::klondike::swiss::DEFINITION,
    crate::games::klondike::bureau::DEFINITION,
    crate::games::freecell::cicely::DEFINITION,
    crate::games::freecell::tournament::DEFINITION,
    crate::games::klondike::kingsdown_eights::DEFINITION,
    crate::games::freecell::seven_by_seven::DEFINITION,
    crate::games::freecell::stalactites::DEFINITION,
    crate::games::freecell::stalactites_by_twos::DEFINITION,
    crate::games::freecell::spidercells::DEFINITION,
    crate::games::freecell::simon_says::DEFINITION,
    crate::games::yukon::yukon_kings::DEFINITION,
    crate::games::spider::chelicera::DEFINITION,
    crate::games::pairing::tens_out::DEFINITION,
    crate::games::pairing::double_fourteens::DEFINITION,
    crate::games::pairing::juvenile::DEFINITION,
    crate::games::pairing::eighteens::DEFINITION,
    crate::games::pairing::beehive::DEFINITION,
    crate::games::pairing::gay_gordons::DEFINITION,
    crate::games::pairing::nines::DEFINITION,
    crate::games::pairing::block_ten::DEFINITION,
    crate::games::pairing::suits_up::DEFINITION,
    crate::games::pairing::suit_elevens::DEFINITION,
    crate::games::pairing::neptune::DEFINITION,
    crate::games::pairing::shuffle::DEFINITION,
    crate::games::pairing::friday::DEFINITION,
    crate::games::pairing::criss_cross::DEFINITION,
    crate::games::canfield::rainbow::DEFINITION,
    crate::games::canfield::kansas::DEFINITION,
    crate::games::canfield::coyote::DEFINITION,
    crate::games::canfield::canfield_rush::DEFINITION,
    crate::games::canfield::superior_canfield::DEFINITION,
    crate::games::canfield::countess::DEFINITION,
    crate::games::canfield::double_canfield::DEFINITION,
    crate::games::canfield::two_demons::DEFINITION,
    crate::games::canfield::variegated_canfield::DEFINITION,
    crate::games::canfield::american_toad::DEFINITION,
    crate::games::canfield::lafayette::DEFINITION,
    crate::games::canfield::minerva::DEFINITION,
    crate::games::canfield::munger::DEFINITION,
    crate::games::canfield::mystique::DEFINITION,
    crate::games::canfield::double_minerva::DEFINITION,
    crate::games::canfield::storehouse::DEFINITION,
    crate::games::klondike::gold_rush::DEFINITION,
    crate::games::forty_thieves::thieves_rush::DEFINITION,
    crate::games::milligan::miss_milligan::DEFINITION,
    crate::games::milligan::imperial_guards::DEFINITION,
    crate::games::milligan::giant::DEFINITION,
    crate::games::milligan::millie::DEFINITION,
    crate::games::milligan::titan::DEFINITION,
    crate::games::milligan::little_milligan::DEFINITION,
    crate::games::milligan::little_giant::DEFINITION,
    crate::games::milligan::milligan_cell::DEFINITION,
    crate::games::yukon::milligan_yukon::DEFINITION,
    crate::games::supply::lady_betty::DEFINITION,
    crate::games::supply::alternate::DEFINITION,
    crate::games::supply::fly::DEFINITION,
    crate::games::supply::frog::DEFINITION,
    crate::games::supply::colorado::DEFINITION,
    crate::games::supply::acquaintance::DEFINITION,
    crate::games::supply::assembly::DEFINITION,
    crate::games::supply::blockade::DEFINITION,
    crate::games::supply::barricade_a::DEFINITION,
    crate::games::supply::barricade_b::DEFINITION,
    crate::games::supply::little_billie::DEFINITION,
    crate::games::supply::buffalo_bill::DEFINITION,
    crate::games::supply::corners::DEFINITION,
    crate::games::supply::czarina::DEFINITION,
    crate::games::terrace::signora::DEFINITION,
    crate::games::terrace::falling_star::DEFINITION,
    crate::games::terrace::blondes_and_brunettes::DEFINITION,
    crate::games::terrace::colonel::DEFINITION,
    crate::games::terrace::roman::DEFINITION,
    crate::games::terrace::double_signora::DEFINITION,
    crate::games::terrace::wood::DEFINITION,
    crate::games::terrace::balcony::DEFINITION,
    crate::games::fan::crescent::DEFINITION,
    crate::games::fan::crescent_four::DEFINITION,
    crate::games::foundation_routes::sixes_and_sevens::DEFINITION,
    crate::games::foundation_routes::captive_queens::DEFINITION,
    crate::games::foundation_routes::contradance::DEFINITION,
    crate::games::foundation_routes::dorothy::DEFINITION,
    crate::games::foundation_routes::boulevard::DEFINITION,
    crate::games::foundation_routes::even_and_odd::DEFINITION,
    crate::games::foundation_routes::royal_cotillion::DEFINITION,
    crate::games::foundation_routes::royal_rendezvous::DEFINITION,
    crate::games::foundation_routes::twenty::DEFINITION,
    crate::games::foundation_routes::mount_olympus::DEFINITION,
    crate::games::foundation_routes::double_dot::DEFINITION,
    crate::games::foundation_routes::box_kite::DEFINITION,
    crate::games::foundation_routes::clover_leaf::DEFINITION,
    crate::games::foundation_routes::alternative::DEFINITION,
    crate::games::foundation_routes::acey_and_kingsley::DEFINITION,
    crate::games::foundation_routes::deuces_and_queens::DEFINITION,
    crate::games::foundation_routes::fifteen::DEFINITION,
    crate::games::foundation_routes::grandfather::DEFINITION,
    crate::games::foundation_routes::father::DEFINITION,
    crate::games::foundation_routes::gilbert::DEFINITION,
    crate::games::klondike::joker_klondike::DEFINITION,
    crate::games::freecell::joker_freecell::DEFINITION,
    crate::games::spider::joker_scorpion::DEFINITION,
    crate::games::fan::linus::DEFINITION,
    crate::games::fan::lucky_fan::DEFINITION,
    crate::games::fan::intelligence::DEFINITION,
    crate::games::fan::ripple_fan::DEFINITION,
    crate::games::fan::unusual::DEFINITION,
    crate::games::fan::perseverance::DEFINITION,
    crate::games::fan::perseverance_by_rows::DEFINITION,
    crate::games::fan::demon_fan::DEFINITION,
    crate::games::flower_garden::arizona::DEFINITION,
    crate::games::flower_garden::phoenix::DEFINITION,
    crate::games::flower_garden::northwest_territory::DEFINITION,
    crate::games::flower_garden::klondike_territory::DEFINITION,
    crate::games::pairing::the_wish::DEFINITION,
    crate::games::klondike::strata::DEFINITION,
    crate::games::forty_thieves::junction::DEFINITION,
    crate::games::memory::concentration::DEFINITION,
    crate::games::memory::concentration_any_colour::DEFINITION,
    crate::games::memory::zebra::DEFINITION,
    crate::games::memory::double_concentration::DEFINITION,
    crate::games::memory::little_concentration::DEFINITION,
    crate::games::klondike::kingsley::DEFINITION,
    crate::games::freecell::inverted_freecell::DEFINITION,
    crate::games::spider::inverted_one_suit::DEFINITION,
    crate::games::spider::inverted_two_suits::DEFINITION,
    crate::games::spider::inverted_four_suits::DEFINITION,
    crate::games::fan::royal_family::DEFINITION,
    crate::games::fan::indefatigable::DEFINITION,
    crate::games::fan::rainbow_fan::DEFINITION,
    crate::games::fan::midnight_clover::DEFINITION,
    crate::games::bakers_dozen::martha::DEFINITION,
    crate::games::streets_and_alleys::chateau::DEFINITION,
    crate::games::streets_and_alleys::castles_end::DEFINITION,
    crate::games::forty_thieves::napoleons_quadrilateral::DEFINITION,
    crate::games::forty_thieves::dieppe::DEFINITION,
    crate::games::removal::apophis::DEFINITION,
    crate::games::removal::anubis::DEFINITION,
    crate::games::canfield::demons_and_thieves::DEFINITION,
    crate::games::foundation_routes::carousel::DEFINITION,
    crate::games::forty_thieves::big_courtyard::DEFINITION,
    crate::games::forty_thieves::big_streets::DEFINITION,
    crate::games::forty_thieves::delivery::DEFINITION,
    crate::games::forty_thieves::express::DEFINITION,
    crate::games::forty_thieves::foothold::DEFINITION,
    crate::games::forty_thieves::kilowatt::DEFINITION,
    crate::games::forty_thieves::the_spark::DEFINITION,
    crate::games::forty_thieves::mumbai::DEFINITION,
    crate::games::forty_thieves::napoleons_exile::DEFINITION,
    crate::games::forty_thieves::number_twelve::DEFINITION,
    crate::games::forty_thieves::octagon::DEFINITION,
    crate::games::forty_thieves::pluto::DEFINITION,
    crate::games::forty_thieves::squadron::DEFINITION,
    crate::games::forty_thieves::triple_line::DEFINITION,
    crate::games::forty_thieves::triple_rail::DEFINITION,
    crate::games::forty_thieves::twin_queens::DEFINITION,
    crate::games::forty_thieves::wheatsheaf::DEFINITION,
    crate::games::forty_thieves::rueil::DEFINITION,
    crate::games::forty_thieves::crossroads::DEFINITION,
    crate::games::forty_thieves::soother::DEFINITION,
    crate::games::forty_thieves::cornelius::DEFINITION,
    crate::games::forty_thieves::qc::DEFINITION,
    crate::games::osmosis::classic::DEFINITION,
    crate::games::osmosis::peek::DEFINITION,
    crate::games::osmosis::open_peek::DEFINITION,
    crate::games::osmosis::osmium::DEFINITION,
    crate::games::osmosis::open_osmium::DEFINITION,
    crate::games::osmosis::bridesmaids::DEFINITION,
    crate::games::osmosis::genesis::DEFINITION,
    crate::games::osmosis::genesis_plus::DEFINITION,
    crate::games::foundation_routes::grandfathers_clock::DEFINITION,
    crate::games::spider::spider_four_deck::DEFINITION,
    crate::games::spider::spider_3x3::DEFINITION,
    crate::games::spider::york::DEFINITION,
    crate::games::spider::big_york::DEFINITION,
    crate::games::spider::big_divorce::DEFINITION,
    crate::games::spider::very_big_divorce::DEFINITION,
    crate::games::spider::freds_spider_three_deck::DEFINITION,
    crate::games::spider::grandmothers_game::DEFINITION,
    crate::games::spider::brush::DEFINITION,
    crate::games::spider::brown_recluse::DEFINITION,
    crate::games::spider::short_tail::DEFINITION,
    crate::games::spider::wake_robin::DEFINITION,
    crate::games::spider::wake_robin_three_deck::DEFINITION,
    crate::games::spider::fechters_game::DEFINITION,
    crate::games::spider::double_russian_spider::DEFINITION,
    crate::games::foundation_routes::windmill::DEFINITION,
    crate::games::foundation_routes::patriarchs::DEFINITION,
    crate::games::foundation_routes::picture_patience::DEFINITION,
    crate::games::foundation_routes::khedive::DEFINITION,
    crate::games::foundation_routes::desert_island::DEFINITION,
    crate::games::foundation_routes::toni::DEFINITION,
    crate::games::foundation_routes::two_rings::DEFINITION,
    crate::games::foundation_routes::idle_aces::DEFINITION,
    crate::games::foundation_routes::boudoir::DEFINITION,
    crate::games::foundation_routes::s_patience::DEFINITION,
    crate::games::foundation_routes::kingdom::DEFINITION,
    crate::games::foundation_routes::royal_aids::DEFINITION,
    crate::games::foundation_routes::thirty_two_cards::DEFINITION,
    crate::games::spider::curds_and_whey::DEFINITION,
    crate::games::spider::miss_muffet::DEFINITION,
    crate::games::spider::nordic::DEFINITION,
    crate::games::spider::wave_motion::DEFINITION,
    crate::games::spider::wading_pool::DEFINITION,
    crate::games::spider::flow::DEFINITION,
    crate::games::spider::flourish::DEFINITION,
    crate::games::spider::ukrainian_solitaire::DEFINITION,
    crate::games::spider::kiev::DEFINITION,
    crate::games::spider::dnieper::DEFINITION,
    crate::games::spider::sevastopol::DEFINITION,
    crate::games::spider::rachel::DEFINITION,
    crate::games::spider::baby_spiderette::DEFINITION,
    crate::games::spider::long_tail::DEFINITION,
    crate::games::spider::spider_web::DEFINITION,
    crate::games::spider::scorpion_ii::DEFINITION,
    crate::games::spider::scorpion_towers::DEFINITION,
    crate::games::spider::four_stacks::DEFINITION,
    crate::games::spider::tabby_cat::DEFINITION,
    crate::games::spider::manx::DEFINITION,
    crate::games::spider::daddy_longlegs::DEFINITION,
    crate::games::yukon::rushdike::DEFINITION,
    crate::games::yukon::queensland::DEFINITION,
    crate::games::yukon::geoffrey::DEFINITION,
    crate::games::yukon::roslin::DEFINITION,
    crate::games::yukon::panopticon::DEFINITION,
    crate::games::yukon::yukonic_plague::DEFINITION,
    crate::games::yukon::tvetes_grandfather::DEFINITION,
    crate::games::yukon::abacus::DEFINITION,
    crate::games::yukon::raw_prawn::DEFINITION,
    crate::games::yukon::canberra::DEFINITION,
    crate::games::yukon::tasmanian_patience::DEFINITION,
    crate::games::yukon::ace_of_hearts::DEFINITION,
    crate::games::klondike::cascade::DEFINITION,
    crate::games::klondike::thirty_six::DEFINITION,
    crate::games::klondike::six_by_six::DEFINITION,
    crate::games::forty_thieves::following::DEFINITION,
    crate::games::klondike::doorway::DEFINITION,
    crate::games::klondike::legion::DEFINITION,
    crate::games::klondike::nine_across::DEFINITION,
    crate::games::klondike::westhaven::DEFINITION,
    crate::games::klondike::small_triangle::DEFINITION,
    crate::games::klondike::dumfries::DEFINITION,
    crate::games::klondike::galloway::DEFINITION,
    crate::games::klondike::robin::DEFINITION,
    crate::games::supply::strategy::DEFINITION,
    crate::games::supply::strategy_plus::DEFINITION,
    crate::games::supply::strategerie::DEFINITION,
    crate::games::supply::last_chance::DEFINITION,
    crate::games::supply::measure::DEFINITION,
    crate::games::supply::circle_nine::DEFINITION,
    crate::games::supply::gnat::DEFINITION,
    crate::games::supply::housefly::DEFINITION,
    crate::games::supply::gloaming::DEFINITION,
    crate::games::supply::chamberlain::DEFINITION,
    crate::games::supply::old_fashioned::DEFINITION,
    crate::games::supply::tam_o_shanter::DEFINITION,
    crate::games::supply::scuffle::DEFINITION,
    crate::games::supply::shifting::DEFINITION,
    crate::games::supply::puss_in_the_corner::DEFINITION,
    crate::games::supply::phalanx::DEFINITION,
    crate::games::supply::vague::DEFINITION,
    crate::games::supply::aglet::DEFINITION,
    crate::games::foundation_routes::one234::DEFINITION,
    crate::games::foundation_routes::appreciate::DEFINITION,
    crate::games::foundation_routes::napoleons_tomb::DEFINITION,
    crate::games::foundation_routes::dimensions::DEFINITION,
    crate::games::foundation_routes::anno_domini::DEFINITION,
    crate::games::golf::striptease::DEFINITION,
    crate::games::golf::dolphin::DEFINITION,
    crate::games::golf::flake::DEFINITION,
    crate::games::golf::four_leaf_clovers::DEFINITION,
    crate::games::golf::wasatch::DEFINITION,
    crate::games::golf::uintah::DEFINITION,
    crate::games::golf::bobby::DEFINITION,
    crate::games::golf::ricochet::DEFINITION,
    crate::games::golf::elevator::DEFINITION,
    crate::games::golf::all_in_a_row_ii::DEFINITION,
    crate::games::golf::sticko::DEFINITION,
    crate::games::fan::quads::DEFINITION,
    crate::games::fan::quads_plus::DEFINITION,
    crate::games::fan::troika::DEFINITION,
    crate::games::fan::roaming_proils::DEFINITION,
    crate::games::fan::school::DEFINITION,
    crate::games::pairing::pile_on::DEFINITION,
    crate::games::pairing::simplex::DEFINITION,
    crate::games::pairing::perpetual_motion::DEFINITION,
    crate::games::pairing::quartets::DEFINITION,
    crate::games::pairing::foursome::DEFINITION,
    crate::games::canfield::dutchess::DEFINITION,
    crate::games::canfield::duke::DEFINITION,
    crate::games::canfield::gate::DEFINITION,
    crate::games::canfield::little_gate::DEFINITION,
    crate::games::klondike::can_can::DEFINITION,
    crate::games::klondike::jane::DEFINITION,
    crate::games::freecell::petal::DEFINITION,
    crate::games::freecell::flipper::DEFINITION,
    crate::games::freecell::german_freecell::DEFINITION,
    crate::games::streets_and_alleys::siegecraft::DEFINITION,
    crate::games::streets_and_alleys::morphy::DEFINITION,
    crate::games::bakers_dozen::mancunian::DEFINITION,
    crate::games::other::vincent::DEFINITION,
    crate::games::other::belvedere::DEFINITION,
    crate::games::fan::lucky_thirteen::DEFINITION,
    crate::games::fan::lucky_piles::DEFINITION,
    crate::games::fan::fascination_fan::DEFINITION,
    crate::games::supply::turncoats::DEFINITION,
    crate::games::supply::simplicity::DEFINITION,
    crate::games::hands::poker_squares::DEFINITION,
    crate::games::hands::poker_shuffle::DEFINITION,
    crate::games::hands::maverick::DEFINITION,
    crate::games::hands::cribbage_square::DEFINITION,
    crate::games::hands::cribbage_shuffle::DEFINITION,
    crate::games::hands::cribbage_patience::DEFINITION,
    crate::games::row::push_pin::DEFINITION,
    crate::games::row::royal_marriage::DEFINITION,
    crate::games::row::decade::DEFINITION,
    crate::games::row::seven_up::DEFINITION,
    crate::games::row::bayan::DEFINITION,
    crate::games::row::twenty_three_skidoo::DEFINITION,
    crate::games::row::accordions_revenge::DEFINITION,
    crate::games::pairing::cover::DEFINITION,
    crate::games::pairing::quatorze::DEFINITION,
    crate::games::pairing::weddings::DEFINITION,
    crate::games::pairing::hurricane::DEFINITION,
    crate::games::pairing::triple_alliance::DEFINITION,
    crate::games::pairing::camelot::DEFINITION,
    crate::games::pairing::crispy::DEFINITION,
    crate::games::pairing::eight_cards::DEFINITION,
    crate::games::removal::russian_aces::DEFINITION,
    crate::games::gap_rows::free_parking::DEFINITION,
    crate::games::gap_rows::galary::DEFINITION,
    crate::games::gap_rows::jungle::DEFINITION,
    crate::games::gap_rows::spaces_and_aces::DEFINITION,
    crate::games::gap_rows::maze::DEFINITION,
    crate::games::layers::interlock::DEFINITION,
    crate::games::layers::guardian::DEFINITION,
    crate::games::layers::love_a_duck::DEFINITION,
    crate::games::layers::sarlacc::DEFINITION,
    crate::games::both_ways::der_kleine_napoleon::DEFINITION,
    crate::games::both_ways::napoleon::DEFINITION,
    crate::games::both_ways::master::DEFINITION,
    crate::games::both_ways::the_little_corporal::DEFINITION,
    crate::games::homes::ladies_battle::DEFINITION,
    crate::games::homes::hospital_patience::DEFINITION,
    crate::games::homes::four_winds::DEFINITION,
    crate::games::homes::dial::DEFINITION,
    crate::games::homes::german_clock::DEFINITION,
    crate::games::homes::kings_audience::DEFINITION,
    crate::games::spider::fire_and_ice::DEFINITION,
    crate::games::courses::knockout::DEFINITION,
    crate::games::courses::herz_zu_herz::DEFINITION,
    crate::games::courses::hit_or_miss::DEFINITION,
    crate::games::courses::the_last_monarch::DEFINITION,
    crate::games::courses::the_bogey::DEFINITION,
    crate::games::courses::valentine::DEFINITION,
    crate::games::courses::moojub::DEFINITION,
    crate::games::courses::rosamunds_bower::DEFINITION,
    crate::games::foundation_routes::st_helena::DEFINITION,
    crate::games::foundation_routes::les_quatre_coins::DEFINITION,
    crate::games::foundation_routes::regal_family::DEFINITION,
    crate::games::foundation_routes::precedence::DEFINITION,
    crate::games::foundation_routes::sly_fox::DEFINITION,
    crate::games::foundation_routes::matrimony::DEFINITION,
    crate::games::foundation_routes::parallels::DEFINITION,
    crate::games::foundation_routes::british_blockade::DEFINITION,
    crate::games::foundation_routes::grand_duchess::DEFINITION,
    crate::games::foundation_routes::parisienne::DEFINITION,
    crate::games::foundation_routes::big_ben::DEFINITION,
    crate::games::foundation_routes::great_wheel::DEFINITION,
    crate::games::foundation_routes::greater_wheel::DEFINITION,
    crate::games::foundation_routes::zeus::DEFINITION,
    crate::games::foundation_routes::picture_gallery::DEFINITION,
    crate::games::foundation_routes::big_picture_gallery::DEFINITION,
    crate::games::foundation_routes::huge_picture_gallery::DEFINITION,
    crate::games::foundation_routes::royal_parade::DEFINITION,
    crate::games::foundation_routes::big_parade::DEFINITION,
    crate::games::foundation_routes::virginia_reel::DEFINITION,
    crate::games::foundation_routes::three_up::DEFINITION,
    crate::games::foundation_routes::blue_jacket::DEFINITION,
    crate::games::foundation_routes::devils_grip::DEFINITION,
    crate::games::terrace::classic::DEFINITION,
    crate::games::terrace::queen_of_italy::DEFINITION,
    crate::games::terrace::generals_patience::DEFINITION,
    crate::games::terrace::madame::DEFINITION,
    crate::games::terrace::big_terrace::DEFINITION,
    crate::games::terrace::admirals_patience::DEFINITION,
    crate::games::terrace::empress_of_italy::DEFINITION,
    crate::games::terrace::bastille_day::DEFINITION,
    crate::games::column_heads::salic_law::DEFINITION,
    crate::games::column_heads::faerie_queen::DEFINITION,
    crate::games::column_heads::intrigue::DEFINITION,
    crate::games::column_heads::laggard_lady::DEFINITION,
    crate::games::column_heads::glencoe::DEFINITION,
    crate::games::column_heads::kentish::DEFINITION,
    crate::games::column_heads::xerxes::DEFINITION,
    crate::games::column_heads::zingara::DEFINITION,
    crate::games::foundation_routes::matriarchy::DEFINITION,
    crate::games::courses::laras_game::DEFINITION,
    crate::games::shapes::braid::DEFINITION,
    crate::games::shapes::big_braid::DEFINITION,
    crate::games::shapes::fort::DEFINITION,
    crate::games::shapes::backbone::DEFINITION,
    crate::games::shapes::napoleon_takes_moscow::DEFINITION,
    crate::games::shapes::napoleon_leaves_moscow::DEFINITION,
    crate::games::shapes::carcassonne::DEFINITION,
    crate::games::shapes::casket::DEFINITION,
    crate::games::shapes::sultan::DEFINITION,
    crate::games::shapes::well::DEFINITION,
    crate::games::shapes::step_up::DEFINITION,
    crate::games::shapes::twelve_sleeping_maids::DEFINITION,
    crate::games::shapes::lady_of_the_manor::DEFINITION,
    crate::games::shapes::archway::DEFINITION,
    crate::games::shapes::heads_and_tails::DEFINITION,
    crate::games::reserves::alhambra::DEFINITION,
    crate::games::reserves::granada::DEFINITION,
    crate::games::reserves::grants_reinforcement::DEFINITION,
    crate::games::reserves::big_alhambra::DEFINITION,
    crate::games::reserves::carthage::DEFINITION,
    crate::games::reserves::algiers::DEFINITION,
    crate::games::reserves::algerian_patience::DEFINITION,
    crate::games::reserves::algerian_patience_three_decks::DEFINITION,
    crate::games::reserves::saxony::DEFINITION,
    crate::games::reserves::twilight_zone::DEFINITION,
    crate::games::reserves::gloria::DEFINITION,
    crate::games::forty_thieves::alexandria::DEFINITION,
    crate::games::forty_thieves::carre_napoleon::DEFINITION,
    crate::games::forty_thieves::blind_patience::DEFINITION,
    crate::games::forty_thieves::octave::DEFINITION,
    crate::games::klondike::arabella::DEFINITION,
    crate::games::klondike::double_jane::DEFINITION,
    crate::games::klondike::great_triangle::DEFINITION,
    crate::games::klondike::three_bears::DEFINITION,
    crate::games::klondike::triple_triangle::DEFINITION,
    crate::games::klondike::scarp::DEFINITION,
    crate::games::klondike::big_deal::DEFINITION,
    crate::games::klondike::eight_by_eight::DEFINITION,
    crate::games::klondike::right_triangle::DEFINITION,
    crate::games::klondike::agnes_two::DEFINITION,
    crate::games::klondike::senate::DEFINITION,
    crate::games::klondike::seven_devils::DEFINITION,
    crate::games::klondike::barrier::DEFINITION,
    crate::games::klondike::bad_seven::DEFINITION,
    crate::games::klondike::sally::DEFINITION,
    crate::games::klondike::tripleharp::DEFINITION,
    crate::games::klondike::moving_left::DEFINITION,
    crate::games::klondike::souter::DEFINITION,
    crate::games::klondike::triple_left::DEFINITION,
    crate::games::klondike::trigon_left::DEFINITION,
    crate::games::klondike::darwin::DEFINITION,
    crate::games::klondike::chinese_klondike::DEFINITION,
    crate::games::canfield::triple_minerva::DEFINITION,
    crate::games::two_ways_home::rouge_et_noir::DEFINITION,
    crate::games::two_ways_home::rouge_forty::DEFINITION,
    crate::games::two_ways_home::diavolo::DEFINITION,
    crate::games::two_ways_home::lady_cadogan::DEFINITION,
    crate::games::two_ways_home::forty_devils::DEFINITION,
    crate::games::stock_rows::cone::DEFINITION,
    crate::games::stock_rows::flamenco::DEFINITION,
    crate::games::stock_rows::churchill::DEFINITION,
    crate::games::stock_rows::pitt_the_younger::DEFINITION,
    crate::games::stock_rows::leprechaun::DEFINITION,
    crate::games::stock_rows::surprise::DEFINITION,
    crate::games::stock_rows::trapdoor::DEFINITION,
    crate::games::stock_rows::die_koenigsbergerin::DEFINITION,
    crate::games::stock_rows::phantom_blockade::DEFINITION,
    crate::games::yukon::bim_bom::DEFINITION,
    crate::games::yukon::sanibel::DEFINITION,
    crate::games::both_ways::cringle::DEFINITION,
    crate::games::canfield::double_fives::DEFINITION,
    crate::games::spider::arachnida::DEFINITION,
    crate::games::spider::harvestman::DEFINITION,
    crate::games::spider::trapdoor_spider::DEFINITION,
    crate::games::spider::the_jolly_roger::DEFINITION,
    crate::games::spider::waterfall::DEFINITION,
    crate::games::spider::bebop::DEFINITION,
    crate::games::freecell::cats_tail::DEFINITION,
    crate::games::freecell::snake::DEFINITION,
    crate::games::freecell::retinue::DEFINITION,
    crate::games::freecell::deep::DEFINITION,
    crate::games::freecell::limpopo::DEFINITION,
    crate::games::freecell::big_cell::DEFINITION,
    crate::games::freecell::cell_11::DEFINITION,
    crate::games::freecell::double_footling::DEFINITION,
    crate::games::foundation_routes::nationale::DEFINITION,
    crate::games::foundation_routes::capricieuse::DEFINITION,
    crate::games::foundation_routes::caprice::DEFINITION,
    crate::games::foundation_routes::busy_cards::DEFINITION,
    crate::games::foundation_routes::chequers::DEFINITION,
    crate::games::foundation_routes::double_bisley::DEFINITION,
    crate::games::streets_and_alleys::zerline::DEFINITION,
    crate::games::streets_and_alleys::zerline_three_decks::DEFINITION,
    crate::games::klondike::double_kingsley::DEFINITION,
    crate::games::small_piles::new_york::DEFINITION,
    crate::games::small_piles::gotham::DEFINITION,
    crate::games::small_piles::big_apple::DEFINITION,
    crate::games::small_piles::interment::DEFINITION,
    crate::games::small_piles::dover::DEFINITION,
    crate::games::small_piles::skippy::DEFINITION,
    crate::games::small_piles::grandee::DEFINITION,
    crate::games::small_piles::voracious::DEFINITION,
    crate::games::small_piles::glacier::DEFINITION,
    crate::games::foundation_routes::union_square::DEFINITION,
    crate::games::foundation_routes::boomerang::DEFINITION,
    crate::games::foundation_routes::solid_square::DEFINITION,
    crate::games::foundation_routes::frames::DEFINITION,
    crate::games::foundation_routes::marshal::DEFINITION,
    crate::games::foundation_routes::adela::DEFINITION,
    crate::games::foundation_routes::forest_glade::DEFINITION,
    crate::games::fan::cromwell::DEFINITION,
    crate::games::fan::house_in_the_wood::DEFINITION,
    crate::games::fan::house_on_the_hill::DEFINITION,
    crate::games::foundation_routes::imaginary_thirteen::DEFINITION,
    crate::games::foundation_routes::senior_wrangler::DEFINITION,
    crate::games::foundation_routes::primrose::DEFINITION,
    crate::games::foundation_routes::devils_solitaire::DEFINITION,
    crate::games::foundation_routes::rittenhouse::DEFINITION,
    crate::games::foundation_routes::dutch_solitaire::DEFINITION,
    crate::games::foundation_routes::double_line::DEFINITION,
    crate::games::supply::amphibian::DEFINITION,
    crate::games::supply::fanny::DEFINITION,
    crate::games::supply::numerica_two_decks::DEFINITION,
    crate::games::supply::double_measure::DEFINITION,
    crate::games::supply::double_acquaintance::DEFINITION,
    crate::games::klondike::double_gold_mine::DEFINITION,
    crate::games::small_piles::german_patience::DEFINITION,
    crate::games::small_piles::bavarian_patience::DEFINITION,
    crate::games::small_piles::eight_packs::DEFINITION,
    crate::games::small_piles::four_packs::DEFINITION,
    crate::games::canfield::the_plot::DEFINITION,
    crate::games::golf::double_golf::DEFINITION,
    crate::games::golf::double_putt::DEFINITION,
    crate::games::golf::three_fir_trees::DEFINITION,
    crate::games::golf::kings_way::DEFINITION,
    crate::games::golf::double_dolphin::DEFINITION,
    crate::games::golf::flake_two_decks::DEFINITION,
    crate::games::golf::double_uintah::DEFINITION,
    crate::games::pairing::double_nestor::DEFINITION,
    crate::games::pairing::the_lucky_number::DEFINITION,
    crate::games::pairing::eiffel_tower::DEFINITION,
    crate::games::pairing::right_and_left::DEFINITION,
    crate::games::pairing::triple_alliance_two_decks::DEFINITION,
    crate::games::pairing::monte_carlo_two_decks::DEFINITION,
    crate::games::gap_rows::double_montana::DEFINITION,
    crate::games::gap_rows::double_blue_moon::DEFINITION,
    crate::games::gap_rows::double_red_moon::DEFINITION,
    crate::games::gap_rows::paganini_ii::DEFINITION,
    crate::games::gap_rows::pas_de_deux::DEFINITION,
    crate::games::klondike::boost::DEFINITION,
    crate::games::klondike::half_klondike::DEFINITION,
    crate::games::klondike::taking_silk::DEFINITION,
    crate::games::klondike::willow::DEFINITION,
    crate::games::klondike::single_left::DEFINITION,
    crate::games::klondike::double_gold_rush::DEFINITION,
    crate::games::klondike::quizzie::DEFINITION,
    crate::games::klondike::open_gargantua::DEFINITION,
    crate::games::stock_rows::locked_cards::DEFINITION,
    crate::games::stock_rows::topsy_turvy_queens::DEFINITION,
    crate::games::stock_rows::kings_secrets::DEFINITION,
    crate::games::klondike::thirty::DEFINITION,
    crate::games::forty_thieves::final_battle::DEFINITION,
    crate::games::forty_thieves::single_spark::DEFINITION,
    crate::games::bakers_dozen::bakers_dozen_two_decks::DEFINITION,
    crate::games::streets_and_alleys::fortress_of_mercy::DEFINITION,
    crate::games::flower_garden::artic_garden::DEFINITION,
    crate::games::removal::aces_up_5::DEFINITION,
    crate::games::removal::fortunes::DEFINITION,
    crate::games::removal::two_pyramids::DEFINITION,
    crate::games::removal::up_and_down::DEFINITION,
    crate::games::other::knotty_nines::DEFINITION,
    crate::games::other::sweet_sixteen::DEFINITION,
    crate::games::other::up_and_up::DEFINITION,
    crate::games::other::bunker::DEFINITION,
    crate::games::other::circle_eight::DEFINITION,
    crate::games::spider::maine_coon::DEFINITION,
    crate::games::spider::diamond_mine::DEFINITION,
    crate::games::golf::beacon::DEFINITION,
    crate::games::golf::take_away_8::DEFINITION,
    crate::games::pairing::simple_tens::DEFINITION,
    crate::games::pairing::relaxed_pile_on::DEFINITION,
    crate::games::courses::the_last_monarch_ii::DEFINITION,
    crate::games::courses::ninety_one::DEFINITION,
    crate::games::courses::labyrinth::DEFINITION,
    crate::games::gap_rows::red_moon::DEFINITION,
    crate::games::gap_rows::house_of_commons::DEFINITION,
    crate::games::gap_rows::pretzel::DEFINITION,
    crate::games::gap_rows::paganini::DEFINITION,
    crate::games::shapes::long_braid::DEFINITION,
    crate::games::shapes::small_backbone::DEFINITION,
    crate::games::shapes::catherine_the_great::DEFINITION,
    crate::games::shapes::british_constitution::DEFINITION,
    crate::games::shapes::new_british_constitution::DEFINITION,
    crate::games::shapes::shady_lanes::DEFINITION,
    crate::games::shapes::princess_patience::DEFINITION,
    crate::games::shapes::grandmammas_patience::DEFINITION,
    crate::games::homes::boxing_the_compass::DEFINITION,
    crate::games::reserves::four_reserves::DEFINITION,
    crate::games::supply::florentine_patience::DEFINITION,
    crate::games::both_ways::bonaparte::DEFINITION,
    crate::games::freecell::obstruction::DEFINITION,
    crate::games::freecell::ephemeral_freecell::DEFINITION,
    crate::games::freecell::kings::DEFINITION,
    crate::games::freecell::antares::DEFINITION,
    crate::games::streets_and_alleys::bucket::DEFINITION,
    crate::games::fan::open_proils::DEFINITION,
    crate::games::spider::open_spider::DEFINITION,
    crate::games::spider::simple_simon_ii::DEFINITION,
    crate::games::spider::autumn_leaves::DEFINITION,
    crate::games::spider::astrocyte::DEFINITION,
    crate::games::yukon::wave::DEFINITION,
    crate::games::yukon::yakutat_bay::DEFINITION,
    crate::games::pairing::doublet_cell::DEFINITION,
    crate::games::pairing::fifteen_rush::DEFINITION,
    crate::games::supply::block::DEFINITION,
    crate::games::supply::quadrennial::DEFINITION,
    crate::games::other::castile::DEFINITION,
    crate::games::canfield::double_storehouse::DEFINITION,
    crate::games::klondike::club::DEFINITION,
    crate::games::klondike::wildcards::DEFINITION,
    crate::games::klondike::choice::DEFINITION,
    crate::games::golf::thieves::DEFINITION,
    crate::games::shapes::zodiac::DEFINITION,
];

#[expect(
    clippy::expect_used,
    reason = "fixed recipes, all started by the tests"
)]
static BUILT_INS: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let definitions = DEFINITIONS.iter().copied();
    #[cfg(feature = "contract-fixture")]
    let definitions = definitions.chain([staircase_fixture()]);
    validate(definitions).expect("built-in game registry must be valid")
});

#[cfg(any(test, feature = "contract-fixture"))]
fn staircase_fixture() -> Definition {
    use crate::games::golf::golf_rush::{self, golf_rush};
    const IDENTITY: BuiltinIdentity =
        BuiltinIdentity::new("test-staircase", "Test staircase", None);
    Definition {
        identity: IDENTITY,
        factory: || {
            let mut spec = golf_rush();
            let game = Arc::make_mut(&mut spec);
            game.id = GameId::new(IDENTITY.key);
            game.title = IDENTITY.title.into();
            spec
        },
        metadata: Metadata {
            name: IDENTITY.catalog_name(),
            ..golf_rush::DEFINITION.metadata
        },
    }
}

fn validate(definitions: impl IntoIterator<Item = Definition>) -> Result<Vec<Entry>, SpecError> {
    let mut entries: Vec<Entry> = Vec::new();
    for Definition {
        identity,
        factory,
        mut metadata,
    } in definitions
    {
        let id = identity.key;
        let invalid = |reason| SpecError(format!("registry {id}: {reason}"));
        let spec = factory();
        spec.validate()?;
        if id.trim().is_empty() || spec.id.as_str() != id {
            return Err(invalid("factory ID disagrees with registry ID"));
        }
        if spec.title != identity.title {
            return Err(invalid("factory title disagrees with registry title"));
        }
        if entries.iter().any(|entry| entry.id() == &spec.id) {
            return Err(invalid("duplicate game ID"));
        }
        metadata.rules =
            rule_text::complete(metadata.written, &spec, metadata.family).ok_or_else(|| {
                invalid("a rule has no sentence in rule_text.rs; write the text by hand")
            })?;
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

/// Well-known or gentle games to start with, whatever their family.
const FOR_BEGINNERS: &[&str] = &[
    "klondike-draw1",
    "westcliff",
    "spider-1suit",
    "freecell",
    "pyramid-single-pass",
    "golf-non-wrapping",
    "tripeaks-non-wrapping",
    "golf-rush",
    "thirteens",
    "elevens",
    "monte-carlo",
    "simple-pairs",
    "corner-suite",
    "clock",
];

/// Whether a game is in the ready-made selection for new players.
pub fn is_for_beginners(id: &str) -> bool {
    FOR_BEGINNERS.contains(&id)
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
    use crate::engine::golf::{golf, GOLF_NON_WRAPPING, GOLF_RUSH};
    use crate::engine::klondike::{KLONDIKE_DRAW1, KLONDIKE_DRAW3};
    use crate::engine::pyramid::PYRAMID;
    use crate::engine::spider::{SPIDER_1SUIT, SPIDER_2SUIT};
    use crate::engine::{Game as _, ZoneRole};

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
    fn the_beginner_selection_names_real_games_that_are_not_hard() {
        for id in FOR_BEGINNERS {
            let entry = lookup_str(id).unwrap_or_else(|| panic!("{id} is not a game"));
            assert_ne!(entry.metadata().difficulty, Difficulty::Hard, "{id}");
        }
    }

    #[test]
    fn few_games_are_left_without_a_family() {
        let other = entries()
            .iter()
            .filter(|entry| entry.metadata().family == Family::Other)
            .count();
        assert!(other <= 8, "{other} games in Other: give them a group");
    }

    #[test]
    fn every_entry_starts_the_matching_seeded_profile() {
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
        let mut retitled = make();
        retitled.identity.title = "Another title";
        assert!(validate([retitled])
            .unwrap_err()
            .0
            .contains("factory title"));
        // A catalog label may differ from the table title.
        let mut labelled = make();
        labelled.metadata.name = "Another label";
        assert!(validate([labelled]).is_ok());
        let mut empty = make();
        empty.metadata.tags = &[" "];
        assert!(validate([empty]).unwrap_err().0.contains("metadata"));
    }
}
