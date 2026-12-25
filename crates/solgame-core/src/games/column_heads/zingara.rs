use super::builders::all_dealt;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("zingara", "Zingara", None);

pub fn zingara() -> Arc<GameSpec> {
    let mut spec = all_dealt(
        IDENTITY,
        DealStep::PilesByRank {
            role: ZoneRole::Tableau,
            rank: Rank::Seven,
            homes: Some(Rank::Nine),
        },
        None,
        8,
    );
    spec.left_out = vec![Rank::Two, Rank::Three, Rank::Four, Rank::Five, Rank::Six];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, zingara, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Xerxes with the Sevens and Eights in play.",
        layout: "The cards from Two to Six are left out. Each Seven that is dealt goes to a foundation, and the cards after it lie open in the column below. An Eight or a Nine that fits a foundation goes there during the deal.",
        objective: "Build eight foundations up from Seven to King and end each with an Ace. Suits do not matter.",
        moves: &[
            "Only the last card of a column can be played. Nothing is built on the columns.",
            "An empty column takes any one card.",
        ],
        tip: "Suits do not matter, so look which copy of a card frees more before you play it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "short deck", "any suit", "open", "no stock"],
    navigation: Navigation::Piles,
});
