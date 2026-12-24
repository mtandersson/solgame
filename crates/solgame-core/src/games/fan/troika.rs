use super::same_rank::same_rank;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("troika", "Troika", None);

pub fn troika() -> Arc<GameSpec> {
    let deal = vec![DealStep::PilesWithoutRank {
        role: ZoneRole::Tableau,
        size: 3,
        rank: Rank::Ace,
    }];
    same_rank(IDENTITY, 18, 2, Some(3), EmptyAccepts::None, deal).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, troika, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Gather cards of the same rank on eighteen fans of three.",
        layout: "The deck is dealt to eighteen open fans of three, the last one with a single card. Each Ace goes to its foundation instead, so some fans start shorter.",
        tip: "A fan holds three cards at most, so only a fan with room can help you. Fill it with cards that you need late.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["fans", "same rank", "aces home"],
    navigation: Navigation::Piles,
});
