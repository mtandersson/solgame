use std::sync::Arc;

use super::aces_and_kings::aces_and_kings;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameId, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("acey-and-kingsley", "Acey and Kingsley", None);

pub fn acey_and_kingsley() -> Arc<GameSpec> {
    let mut game = aces_and_kings();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    let mut ranks = vec![Rank::Ace; 4];
    ranks.extend([Rank::King; 4]);
    spec.deal.insert(
        0,
        DealStep::RanksToPiles {
            role: ZoneRole::Foundation,
            ranks,
        },
    );
    // The first card of the stock is turned by the player.
    spec.deal.retain(|step| {
        !matches!(
            step,
            DealStep::OneEach {
                role: ZoneRole::Waste,
                ..
            }
        )
    });
    spec.validate()
        .expect("built-in Acey and Kingsley rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, acey_and_kingsley, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Aces and Kings with a card on every foundation from the start.",
        layout: "Four Aces and four Kings start the foundations. Two open reserves hold thirteen cards each, four columns hold one open card each, and the other 66 cards are the stock.",
        tip: "Where a foundation that goes up meets one that goes down, move the top card across to let another card in.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "foundation transfers"],
    navigation: Navigation::Piles,
});
