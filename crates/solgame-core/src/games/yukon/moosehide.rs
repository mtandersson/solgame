use super::builders::renamed;
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("moosehide", "Moosehide", None);
pub const MOOSEHIDE: &str = IDENTITY.key;

pub fn moosehide() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.onto = Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Different,
            };
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, moosehide, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Carry exposed tails as in Yukon, but build on a different suit.",
        layout: "Seven columns start with 1, 6, 7, 8, 9, 10 and 11 cards. The first is open; the other columns show five cards each.",
        tip: "Same-colour cards of different suits can connect. Use that extra freedom to expose a hidden card.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "different suits", "mixed tails"],
    navigation: Navigation::Piles,
});
