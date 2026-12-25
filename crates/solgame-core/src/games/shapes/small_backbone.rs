use super::backbone::with_bones;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("small-backbone", "Small Backbone", None);

pub fn small_backbone() -> Arc<GameSpec> {
    with_bones(IDENTITY, 9)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, small_backbone, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Backbone with four cards fewer in the bone.",
        layout: "Two rows of nine open cards form the backbone, and one more card lies across the end of both. Eight columns start with one open card each. The other 77 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns down in suit, one card at a time. An empty column takes any card.",
            "Play the card across the backbone first. After that the last card of each row can go to a column or a foundation.",
            "Nothing is put on the backbone.",
        ],
        tip: "Four cards moved from the backbone to the stock, so the waste is what fills up here. Keep a column empty for it.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
});
