use super::same_rank::same_rank;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quads", "Quads", None);

pub fn quads() -> Arc<GameSpec> {
    let deal = vec![DealStep::PilesWithoutRank {
        role: ZoneRole::Tableau,
        size: 4,
        rank: Rank::Ace,
    }];
    same_rank(IDENTITY, 13, 1, Some(4), EmptyAccepts::Any, deal).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quads, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Gather cards of the same rank on thirteen short columns.",
        layout: "The deck is dealt to thirteen open columns of four. Each Ace goes to its foundation instead, so some columns start shorter.",
        tip: "An empty column takes any card, but it holds four at most. Dig for the Twos first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["same rank", "columns of four", "aces home"],
    navigation: Navigation::Piles,
});
