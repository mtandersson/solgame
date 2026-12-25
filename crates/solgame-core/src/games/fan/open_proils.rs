use super::roaming_proils::proils;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("open-proils", "Open Proils", None);

pub fn open_proils() -> Arc<GameSpec> {
    proils(IDENTITY, 3)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, open_proils, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Fans,
    rules: RuleText {
        summary: "Roaming Proils with every card in sight.",
        layout: "Seventeen fans have three open cards each. The last card lies open in the reserve.",
        moves: &[
            "Put the top card of a fan or the reserve card on a card of the same rank. A fan takes no fourth card of a rank in a row.",
            "Empty fans stay empty. Once the reserve is empty, it takes only a King.",
            "The top card of a fan always lies open.",
            "Build the foundations up in suit from Ace to King. Cards stay there.",
        ],
        tip: "You can see where the four cards of each rank lie. Plan which three of them meet, and where.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "same rank", "open tableau"],
});
