use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Link, MaxRun, RankStep, Redeals, ZoneRole};
use crate::games::klondike::table::{equal, validated, Feed, Table, ANY_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("penta", "Penta", None);

pub fn penta() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ANY_SUIT
    };
    let up = Link {
        rank: RankStep::AscendingWrap,
        ..ANY_SUIT
    };
    let table = Table {
        opening: equal(6, 1, 1),
        base: Rank::Five,
        onto: down,
        run: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    };
    let mut spec = table.spec(IDENTITY);
    for (zones, first, last) in [
        (ZoneRole::Foundation, up, down),
        (ZoneRole::Tableau, down, up),
    ] {
        let half = spec.zones_of(zones).len() / 2;
        for (i, id) in spec.zones_of(zones).into_iter().enumerate() {
            let zone = &mut spec.zones[id.index()];
            zone.onto_override = Some(if i < half { first } else { last });
            if zones == ZoneRole::Tableau {
                // Each half stands under its own foundations.
                zone.grid.0 += if i < half { 2 } else { 3 };
            }
        }
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, penta, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Half of the table builds up from Five and the other half builds down.",
        layout: "Six columns hold one open card each. The other 98 cards are the stock.",
        stock: "Draw one card at a time to the waste and play its top card. There is no redeal.",
        tip: "A Five can start either kind of foundation. Pick the side that needs it more.",
        objective: "Build four foundations up from Five to Four and four down from Five to Six, whatever the suits.",
        moves: &[
            "The three left columns build down and the three right columns build up, whatever the suits. King and Ace are neighbours.",
            "The four left foundations build up and the four right foundations build down.",
            "Move single cards only, never a run.",
            "An empty column takes any single card.",
            "Play top cards and the top of the waste to the foundations. Cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "building up and down", "any suit"],
    navigation: Navigation::Piles,
});
