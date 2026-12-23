use std::sync::Arc;

use super::builders::{builds, checked, game, homes, piles, stock_rest, suited, supply, up, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-east", "Royal East", None);
pub const ROYAL_EAST: &str = IDENTITY.key;

pub fn royal_east() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let mut spec = game(IDENTITY, 1);
    spec.zones = supply((1, 1), (2, 1));
    spec.zones
        .extend(homes([(4, 0), (6, 0), (4, 2), (6, 2)], true));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        [(5, 0), (4, 1), (5, 1), (6, 1), (5, 2)],
        None,
    ));
    spec.deal = vec![
        DealStep::FirstCardToSuitPile { role: Foundation },
        up(Tableau),
        up(Waste),
        stock_rest(),
    ];
    spec.rules = builds(
        [Tableau, Waste],
        Tableau,
        Link {
            rank: RankStep::DescendingWrap,
            ..ANY
        },
        EmptyAccepts::Any,
    );
    spec.rules.extend(builds(
        [Tableau, Waste],
        Foundation,
        suited(RankStep::AscendingWrap),
        EmptyAccepts::SharedFoundationBase,
    ));
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_east, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 120 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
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
});
