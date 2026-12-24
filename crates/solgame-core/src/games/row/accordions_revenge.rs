use super::builders::folded;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("accordions-revenge", "Accordion’s Revenge", None);

pub fn accordions_revenge() -> Arc<GameSpec> {
    folded(IDENTITY, |spec| spec.names_last_card = true)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, accordions_revenge, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::PackedRows), ..DesktopProfile::DEFAULT },
    family: Family::Row,
    rules: RuleText {
        summary: "Accordion with a card named at the start that must end on top.",
        layout: "All 52 cards lie face up in a row, one per pile. There is no stock. One of them is marked: it is the card that must come last.",
        objective: "Combine every card into one pile with the marked card on top.",
        moves: &[
            "Move a pile onto the pile immediately to its left or three piles to its left.",
            "The top cards must match in rank or suit.",
            "Never cover the marked card, because it must still lie on top at the end.",
            "Gaps close up, so the next pile along becomes the neighbour.",
        ],
        tip: "Keep cards of the marked card's rank and suit in front of it, so that it has somewhere to go.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["matching", "single pile", "named card"],
    navigation: Navigation::Piles,
});
