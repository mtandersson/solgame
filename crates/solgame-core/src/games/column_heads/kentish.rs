use super::builders::all_dealt;
use crate::games::klondike::table::ANY_SUIT;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("kentish", "Kentish", None);

pub fn kentish() -> Arc<GameSpec> {
    all_dealt(
        IDENTITY,
        DealStep::PilesByRank {
            role: ZoneRole::Tableau,
            rank: Rank::Ace,
            homes: None,
        },
        Some(ANY_SUIT),
        13,
    )
    .finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, kentish, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Each Ace ends a column, so no Ace is ever buried.",
        layout: "The whole deck lies open in eight columns. A column ends with each Ace that turns up, so some are long and some are very short.",
        objective: "Build eight foundations up from Ace to King. Suits do not matter.",
        moves: &[
            "Build the columns down, whatever the suits. Runs move together.",
            "An empty column takes any card or run.",
        ],
        tip: "Empty the short columns first. The long ones need the room.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "any suit", "open", "no stock"],
    navigation: Navigation::Piles,
});
