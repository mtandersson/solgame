use super::aces_up::aces_up;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("russian-aces", "Russian Aces", None);

pub fn russian_aces() -> Arc<GameSpec> {
    let mut spec = GameSpec {
        deal_row: Some(DealRowRule {
            to: ZoneRole::Tableau,
            require_no_empty: false,
            width: DealRowWidth::EmptyFirst,
            per_pile: 1,
            redeals: 0,
        }),
        ..aces_up().as_ref().clone()
    };
    spec.rename(IDENTITY);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, russian_aces, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::FourDiscard),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Aces Up in which the stock fills the empty columns before all others.",
        layout: "Four open cards start the columns. The other 48 cards are the stock.",
        objective: "Discard 48 cards so only the four Aces remain.",
        stock: "Press the stock to deal. If any columns are empty, only those get a card each. Otherwise every column gets one. There is no redeal.",
        moves: &[
            "Discard a top card if another top card of its suit ranks higher. Ace ranks above King.",
            "Select a card and then the discard pile, or drag it there. No card is discarded automatically.",
            "Move a single top card to an empty column if you want to free the card below it. You cannot build onto an occupied column.",
        ],
        tip: "Empty columns are worth more here, because a deal then buries fewer cards. Discard all you can before each deal.",
    },
    difficulty: Difficulty::Hard,
    tags: &["same suit", "discard", "ace high"],
    navigation: Navigation::Piles,
});
