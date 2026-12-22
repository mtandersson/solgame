//! Stock and waste games on ten columns, with foundations and optional cells.

use std::sync::Arc;

use super::spec::*;
use crate::games::forty_thieves::builders::{build_table, classic_stock_game, Supply, TableRules};
use crate::{Rank, Suit};

// Keep the existing public paths while declarations move to the games catalog.
pub use crate::games::forty_thieves::alternations::{alternations, ALTERNATIONS};
pub use crate::games::forty_thieves::amber_lock::{amber_lock, AMBER_LOCK};
pub use crate::games::forty_thieves::breakwater::{breakwater, BREAKWATER};
pub use crate::games::forty_thieves::busy_aces::{busy_aces, BUSY_ACES};
pub use crate::games::forty_thieves::classic::{forty_thieves, FORTY_THIEVES};
pub use crate::games::forty_thieves::copper_gate::{copper_gate, COPPER_GATE};
pub use crate::games::forty_thieves::crown_relay::{crown_relay, CROWN_RELAY};
pub use crate::games::forty_thieves::deuces::{deuces, DEUCES};
pub use crate::games::forty_thieves::diplomat::{diplomat, DIPLOMAT};
pub use crate::games::forty_thieves::eight_sages::{eight_sages, EIGHT_SAGES};
pub use crate::games::forty_thieves::eight_x_eight::{eight_x_eight, EIGHT_X_EIGHT};
pub use crate::games::forty_thieves::emperor::{emperor, EMPEROR};
pub use crate::games::forty_thieves::famous_fifty::{famous_fifty, FAMOUS_FIFTY};
pub use crate::games::forty_thieves::floradora::{floradora, FLORADORA};
pub use crate::games::forty_thieves::forty_and_eight::{forty_and_eight, FORTY_AND_EIGHT};
pub use crate::games::forty_thieves::glass_arcade::{glass_arcade, GLASS_ARCADE};
pub use crate::games::forty_thieves::harbor_lights::{harbor_lights, HARBOR_LIGHTS};
pub use crate::games::forty_thieves::high_meadow::{high_meadow, HIGH_MEADOW};
pub use crate::games::forty_thieves::indian::{indian, INDIAN};
pub use crate::games::forty_thieves::interchange::{interchange, INTERCHANGE};
pub use crate::games::forty_thieves::kingfisher::{kingfisher, KINGFISHER};
pub use crate::games::forty_thieves::lantern_walk::{lantern_walk, LANTERN_WALK};
pub use crate::games::forty_thieves::limited::{limited, LIMITED};
pub use crate::games::forty_thieves::lucas::{lucas, LUCAS};
pub use crate::games::forty_thieves::maria::{maria, MARIA};
pub use crate::games::forty_thieves::mirror_hall::{mirror_hall, MIRROR_HALL};
pub use crate::games::forty_thieves::moon_ladder::{moon_ladder, MOON_LADDER};
pub use crate::games::forty_thieves::napoleons_shoulder::{napoleons_shoulder, NAPOLEONS_SHOULDER};
pub use crate::games::forty_thieves::napoleons_square::{napoleons_square, NAPOLEONS_SQUARE};
pub use crate::games::forty_thieves::north_wind::{north_wind, NORTH_WIND};
pub use crate::games::forty_thieves::painted_steps::{painted_steps, PAINTED_STEPS};
pub use crate::games::forty_thieves::pocket_parade::{pocket_parade, POCKET_PARADE};
pub use crate::games::forty_thieves::rank_and_file::{rank_and_file, RANK_AND_FILE};
pub use crate::games::forty_thieves::redwood_trail::{redwood_trail, REDWOOD_TRAIL};
pub use crate::games::forty_thieves::silk_road::{silk_road, SILK_ROAD};
pub use crate::games::forty_thieves::silver_spire::{silver_spire, SILVER_SPIRE};
pub use crate::games::forty_thieves::single_rail::{single_rail, SINGLE_RAIL};
pub use crate::games::forty_thieves::snow_bridge::{snow_bridge, SNOW_BRIDGE};
pub use crate::games::forty_thieves::streets::{streets, STREETS};
pub use crate::games::forty_thieves::switchback::{switchback, SWITCHBACK};
pub use crate::games::forty_thieves::three_keys::{three_keys, THREE_KEYS};
pub use crate::games::forty_thieves::tidal_ring::{tidal_ring, TIDAL_RING};
pub use crate::games::forty_thieves::westcliff::{westcliff, WESTCLIFF};

pub const RAINFALL: &str = "rainfall";
pub fn rainfall() -> Arc<GameSpec> {
    build_table(
        RAINFALL,
        "Rainfall",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [2, 2, 2, 2, 2, 2, 2, 2, 2, 2],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const SUNRISE_RIDGE: &str = "sunrise-ridge";
pub fn sunrise_ridge() -> Arc<GameSpec> {
    build_table(
        SUNRISE_RIDGE,
        "Sunrise Ridge",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [1, 2, 3, 4, 5, 5, 4, 3, 2, 1],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: true,
        },
    )
}

pub const CROSSCURRENT: &str = "crosscurrent";
pub fn crosscurrent() -> Arc<GameSpec> {
    build_table(
        CROSSCURRENT,
        "Crosscurrent",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [3, 1, 2, 4, 3, 1, 2, 4, 3, 1],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const STONE_ORCHARD: &str = "stone-orchard";
pub fn stone_orchard() -> Arc<GameSpec> {
    build_table(
        STONE_ORCHARD,
        "Stone Orchard",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 4,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::King),
            heights: [3, 3, 3, 3, 3, 3, 3, 3, 3, 3],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const KINGS_FERRY: &str = "kings-ferry";
pub fn kings_ferry() -> Arc<GameSpec> {
    build_table(
        KINGS_FERRY,
        "Kings Ferry",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Rank(Rank::Ace),
            heights: [4, 3, 2, 1, 1, 2, 1, 2, 3, 4],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: true,
        },
    )
}

pub const SPIRAL_COURT: &str = "spiral-court";
pub fn spiral_court() -> Arc<GameSpec> {
    build_table(
        SPIRAL_COURT,
        "Spiral Court",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 3,
            runs: MaxRun::Unlimited,
            empty: EmptyAccepts::Any,
            heights: [2, 2, 2, 3, 3, 3, 3, 2, 2, 2],
            visible: 3,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: false,
        },
    )
}

pub const SLATE_QUARRY: &str = "slate-quarry";
pub fn slate_quarry() -> Arc<GameSpec> {
    build_table(
        SLATE_QUARRY,
        "Slate Quarry",
        TableRules {
            build: Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            },
            cells: 4,
            runs: MaxRun::One,
            empty: EmptyAccepts::None,
            heights: [4, 4, 4, 4, 2, 2, 4, 4, 4, 4],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: false,
        },
    )
}

pub const RIVER_JUNCTION: &str = "river-junction";
pub fn river_junction() -> Arc<GameSpec> {
    build_table(
        RIVER_JUNCTION,
        "River Junction",
        TableRules {
            build: Link {
                rank: RankStep::Adjacent,
                colour: ColourRule::Any,
                suit: SuitRule::Any,
            },
            cells: 1,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [1, 1, 2, 2, 3, 3, 2, 2, 1, 1],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: true,
        },
    )
}

pub const DAWN_CHORUS: &str = "dawn-chorus";
pub fn dawn_chorus() -> Arc<GameSpec> {
    build_table(
        DAWN_CHORUS,
        "Dawn Chorus",
        TableRules {
            build: Link {
                rank: RankStep::Ascending,
                colour: ColourRule::Same,
                suit: SuitRule::Any,
            },
            cells: 3,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [2, 3, 2, 3, 2, 3, 2, 3, 2, 3],
            visible: 1,
            supply: Supply::Rows {
                fill_gaps_first: false,
            },
            reverse: true,
        },
    )
}

pub const AUTUMN_LOOP: &str = "autumn-loop";
pub fn autumn_loop() -> Arc<GameSpec> {
    build_table(
        AUTUMN_LOOP,
        "Autumn Loop",
        TableRules {
            build: Link {
                rank: RankStep::DescendingWrap,
                colour: ColourRule::Alternating,
                suit: SuitRule::Any,
            },
            cells: 2,
            runs: MaxRun::OneWithEmptyBuffers,
            empty: EmptyAccepts::Any,
            heights: [3, 4, 5, 4, 3, 3, 4, 5, 4, 3],
            visible: 2,
            supply: Supply::Rows {
                fill_gaps_first: true,
            },
            reverse: false,
        },
    )
}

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

pub const GYPSY: &str = "gypsy";
pub const YEAST_DOUGH: &str = "yeast-dough";
pub const NOMAD: &str = "nomad";

pub fn gypsy() -> Arc<GameSpec> {
    packed_stock_rows(GYPSY, "Gypsy", 3, 1, false)
}

pub fn yeast_dough() -> Arc<GameSpec> {
    packed_stock_rows(YEAST_DOUGH, "Yeast Dough", 3, 3, false)
}

pub fn nomad() -> Arc<GameSpec> {
    packed_stock_rows(NOMAD, "Nomad", 4, 4, true)
}

fn packed_stock_rows(id: &str, title: &str, height: u8, open: u8, cell: bool) -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Stock, Tableau};
    let descending = Link {
        rank: RankStep::Descending,
        colour: ColourRule::Alternating,
        suit: SuitRule::Any,
    };
    let ascending = Link {
        rank: RankStep::Ascending,
        colour: ColourRule::Any,
        suit: SuitRule::Same,
    };
    let mut game = classic_stock_game(id, title, (8, height), descending, MaxRun::Unlimited, false);
    let spec = Arc::make_mut(&mut game);
    spec.stock = None;
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
    });
    spec.flip_exposed = true;
    spec.zones.retain(|zone| zone.role != ZoneRole::Waste);
    spec.rules.retain(|rule| rule.from != ZoneRole::Waste);
    for (i, zone) in spec
        .zones
        .iter_mut()
        .filter(|zone| zone.role == Foundation)
        .enumerate()
    {
        zone.fixed_suit = Some(Suit::ALL[i / 2]);
    }
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![height; 8],
            face_up_tail: open,
        },
        DealStep::Rest {
            role: Stock,
            face_up: false,
        },
    ];
    let single = |from, to, onto, empty| MoveRule {
        from,
        to,
        max_run: MaxRun::One,
        run: descending,
        onto,
        empty,
    };
    spec.rules.extend([
        single(Foundation, Tableau, descending, EmptyAccepts::Any),
        single(
            Foundation,
            Foundation,
            ascending,
            EmptyAccepts::Rank(Rank::Ace),
        ),
    ]);
    if cell {
        let any = Link {
            rank: RankStep::Any,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        };
        spec.zones
            .push(ZoneSpec::new("cell", Cell, Layout::Pile, (1, 0)).capacity(1));
        spec.rules.extend([
            single(Foundation, Cell, any, EmptyAccepts::Any),
            single(Tableau, Cell, any, EmptyAccepts::Any),
            single(Cell, Tableau, descending, EmptyAccepts::Any),
            single(Cell, Foundation, ascending, EmptyAccepts::Rank(Rank::Ace)),
        ]);
    }
    spec.validate().expect("valid packed stock row game");
    game
}
