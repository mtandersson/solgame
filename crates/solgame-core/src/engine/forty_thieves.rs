//! Stock and waste games on ten columns, with foundations and optional cells.

use std::sync::Arc;

use super::spec::*;
use crate::games::forty_thieves::builders::{build_table, Supply, TableRules};
use crate::Rank;

// Keep the existing public paths while declarations move to the games catalog.
pub use crate::games::forty_thieves::alternations::{alternations, ALTERNATIONS};
pub use crate::games::forty_thieves::amber_lock::{amber_lock, AMBER_LOCK};
pub use crate::games::forty_thieves::autumn_loop::{autumn_loop, AUTUMN_LOOP};
pub use crate::games::forty_thieves::breakwater::{breakwater, BREAKWATER};
pub use crate::games::forty_thieves::busy_aces::{busy_aces, BUSY_ACES};
pub use crate::games::forty_thieves::classic::{forty_thieves, FORTY_THIEVES};
pub use crate::games::forty_thieves::copper_gate::{copper_gate, COPPER_GATE};
pub use crate::games::forty_thieves::crosscurrent::{crosscurrent, CROSSCURRENT};
pub use crate::games::forty_thieves::crown_relay::{crown_relay, CROWN_RELAY};
pub use crate::games::forty_thieves::dawn_chorus::{dawn_chorus, DAWN_CHORUS};
pub use crate::games::forty_thieves::deuces::{deuces, DEUCES};
pub use crate::games::forty_thieves::diplomat::{diplomat, DIPLOMAT};
pub use crate::games::forty_thieves::eight_sages::{eight_sages, EIGHT_SAGES};
pub use crate::games::forty_thieves::eight_x_eight::{eight_x_eight, EIGHT_X_EIGHT};
pub use crate::games::forty_thieves::emperor::{emperor, EMPEROR};
pub use crate::games::forty_thieves::famous_fifty::{famous_fifty, FAMOUS_FIFTY};
pub use crate::games::forty_thieves::floradora::{floradora, FLORADORA};
pub use crate::games::forty_thieves::forty_and_eight::{forty_and_eight, FORTY_AND_EIGHT};
pub use crate::games::forty_thieves::glass_arcade::{glass_arcade, GLASS_ARCADE};
pub use crate::games::forty_thieves::gypsy::{gypsy, GYPSY};
pub use crate::games::forty_thieves::harbor_lights::{harbor_lights, HARBOR_LIGHTS};
pub use crate::games::forty_thieves::high_meadow::{high_meadow, HIGH_MEADOW};
pub use crate::games::forty_thieves::indian::{indian, INDIAN};
pub use crate::games::forty_thieves::interchange::{interchange, INTERCHANGE};
pub use crate::games::forty_thieves::kingfisher::{kingfisher, KINGFISHER};
pub use crate::games::forty_thieves::kings_ferry::{kings_ferry, KINGS_FERRY};
pub use crate::games::forty_thieves::lantern_walk::{lantern_walk, LANTERN_WALK};
pub use crate::games::forty_thieves::limited::{limited, LIMITED};
pub use crate::games::forty_thieves::lucas::{lucas, LUCAS};
pub use crate::games::forty_thieves::maria::{maria, MARIA};
pub use crate::games::forty_thieves::mirror_hall::{mirror_hall, MIRROR_HALL};
pub use crate::games::forty_thieves::moon_ladder::{moon_ladder, MOON_LADDER};
pub use crate::games::forty_thieves::napoleons_shoulder::{napoleons_shoulder, NAPOLEONS_SHOULDER};
pub use crate::games::forty_thieves::napoleons_square::{napoleons_square, NAPOLEONS_SQUARE};
pub use crate::games::forty_thieves::nomad::{nomad, NOMAD};
pub use crate::games::forty_thieves::north_wind::{north_wind, NORTH_WIND};
pub use crate::games::forty_thieves::painted_steps::{painted_steps, PAINTED_STEPS};
pub use crate::games::forty_thieves::pocket_parade::{pocket_parade, POCKET_PARADE};
pub use crate::games::forty_thieves::rainfall::{rainfall, RAINFALL};
pub use crate::games::forty_thieves::rank_and_file::{rank_and_file, RANK_AND_FILE};
pub use crate::games::forty_thieves::redwood_trail::{redwood_trail, REDWOOD_TRAIL};
pub use crate::games::forty_thieves::river_junction::{river_junction, RIVER_JUNCTION};
pub use crate::games::forty_thieves::silk_road::{silk_road, SILK_ROAD};
pub use crate::games::forty_thieves::silver_spire::{silver_spire, SILVER_SPIRE};
pub use crate::games::forty_thieves::single_rail::{single_rail, SINGLE_RAIL};
pub use crate::games::forty_thieves::slate_quarry::{slate_quarry, SLATE_QUARRY};
pub use crate::games::forty_thieves::snow_bridge::{snow_bridge, SNOW_BRIDGE};
pub use crate::games::forty_thieves::spiral_court::{spiral_court, SPIRAL_COURT};
pub use crate::games::forty_thieves::stone_orchard::{stone_orchard, STONE_ORCHARD};
pub use crate::games::forty_thieves::streets::{streets, STREETS};
pub use crate::games::forty_thieves::sunrise_ridge::{sunrise_ridge, SUNRISE_RIDGE};
pub use crate::games::forty_thieves::switchback::{switchback, SWITCHBACK};
pub use crate::games::forty_thieves::three_keys::{three_keys, THREE_KEYS};
pub use crate::games::forty_thieves::tidal_ring::{tidal_ring, TIDAL_RING};
pub use crate::games::forty_thieves::westcliff::{westcliff, WESTCLIFF};
pub use crate::games::forty_thieves::yeast_dough::{yeast_dough, YEAST_DOUGH};

fn refill_table(source: ZoneRole, id: &str, title: &str, table: TableRules) -> Arc<GameSpec> {
    let mut spec = build_table(id, title, table);
    Arc::make_mut(&mut spec).refill = Some(RefillRule {
        from: source,
        to: ZoneRole::Tableau,
        fallback: None,
    });
    spec.validate().expect("valid automatic refill");
    spec
}

pub const SPRING_WELL: &str = "spring-well";
pub fn spring_well() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        SPRING_WELL,
        "Spring Well",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 4, 3, 2, 1, 2, 3],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const ROYAL_FOUNTAIN: &str = "royal-fountain";
pub fn royal_fountain() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        ROYAL_FOUNTAIN,
        "Royal Fountain",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 1, 2, 3, 4, 5, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const ARCHIPELAGO: &str = "archipelago";
pub fn archipelago() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        ARCHIPELAGO,
        "Archipelago",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 5, 1, 5, 1, 5, 1, 5, 1, 5],
            visible: 1,
            supply: Supply::Waste {
                draw: 2,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const ECHO_CHAMBER: &str = "echo-chamber";
pub fn echo_chamber() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        ECHO_CHAMBER,
        "Echo Chamber",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::One,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [5, 4, 3, 2, 1, 1, 2, 3, 4, 5],
            visible: 5,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const GARDEN_MAZE: &str = "garden-maze";
pub fn garden_maze() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Waste,
        GARDEN_MAZE,
        "Garden Maze",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::None,
            heights: [3, 3, 1, 1, 3, 3, 1, 1, 3, 3],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 0,
            },
            reverse: true,
        },
    )
}

pub const HIDDEN_BROOK: &str = "hidden-brook";
pub fn hidden_brook() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        HIDDEN_BROOK,
        "Hidden Brook",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 4, 3, 4, 3, 2, 1],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 0,
            },
            reverse: false,
        },
    )
}

pub const SUN_VAULT: &str = "sun-vault";
pub fn sun_vault() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        SUN_VAULT,
        "Sun Vault",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [1, 4, 2, 3, 1, 4, 2, 3, 1, 4],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 1,
            },
            reverse: true,
        },
    )
}

pub const TWIN_FALLS: &str = "twin-falls";
pub fn twin_falls() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        TWIN_FALLS,
        "Twin Falls",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 4, 3, 2, 1, 2],
            visible: 2,
            supply: Supply::Waste {
                draw: 3,
                redeals: 1,
            },
            reverse: false,
        },
    )
}

pub const TURNING_MILL: &str = "turning-mill";
pub fn turning_mill() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        TURNING_MILL,
        "Turning Mill",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [3, 2, 1, 2, 3, 4, 5, 4, 3, 2],
            visible: 1,
            supply: Supply::Waste {
                draw: 1,
                redeals: 2,
            },
            reverse: false,
        },
    )
}

pub const EVENING_STAR: &str = "evening-star";
pub fn evening_star() -> Arc<GameSpec> {
    refill_table(
        ZoneRole::Stock,
        EVENING_STAR,
        "Evening Star",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 3, 2, 1, 4, 3, 2],
            visible: 2,
            supply: Supply::Waste {
                draw: 2,
                redeals: 0,
            },
            reverse: true,
        },
    )
}
