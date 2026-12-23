use super::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};

pub(super) const IDENTITY: BuiltinIdentity = BuiltinIdentity::new(
    "klondike-draw3",
    "Klondike (draw three)",
    Some("Klondike · Draw 3"),
);
pub const KLONDIKE_DRAW3: &str = IDENTITY.key;

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || klondike(3), CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Turn over three stock cards at a time and play the top one.",
        layout: "Seven columns hold one through seven cards, with only each top card initially visible. The rest form the stock.",
        tip: "Notice which cards a waste move will expose on the next pass.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "alternating colors", "draw three"],
    navigation: Navigation::Piles,
});
