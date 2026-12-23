use std::sync::Arc;

use super::builders::{builds, checked, game, homes, piles, stock_rest, suited, supply, up, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Layout, Link, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("four-seasons", "Four Seasons", None);
pub const FOUR_SEASONS: &str = IDENTITY.key;

pub fn four_seasons() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau, Waste};
    let mut spec = game(IDENTITY, 1);
    spec.zones = supply((3, 0), (4, 0));
    spec.zones
        .extend(homes([(2, 1), (6, 1), (2, 3), (6, 3)], true));
    spec.zones.extend(
        piles(
            Tableau,
            "tableau",
            [(4, 1), (3, 2), (4, 2), (5, 2), (4, 3)],
            None,
        )
        .map(|mut zone| {
            zone.layout = Layout::Pile;
            zone
        }),
    );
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
        EmptyAccepts::InitialFoundationBase,
    ));
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, four_seasons, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 128 }), ..DesktopProfile::DEFAULT },
    family: Family::ShortPiles,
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
});
