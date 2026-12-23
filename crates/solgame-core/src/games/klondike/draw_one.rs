use super::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};

pub(super) const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("klondike-draw1", "Klondike", Some("Klondike · Draw 1"));
pub const KLONDIKE_DRAW1: &str = IDENTITY.key;

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, || klondike(1), CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), safe_home: true, ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Turn over the stock one card at a time.",
        layout: "Seven columns hold one through seven cards. Only the top card of each starts face up. The rest make the stock.",
        tip: "Uncover hidden cards before building a long run on a column that already has none.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["foundations", "alternating colors", "draw one"],
    navigation: Navigation::Piles,
});
