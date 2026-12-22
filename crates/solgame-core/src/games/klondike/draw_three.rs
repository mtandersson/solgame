use super::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE, FOUNDATIONS, KINGS,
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
        stock: "Turn up to three cards onto the waste. Only its top card may be played. When the stock is empty, the waste can be recycled.",
        tip: "Notice which cards a waste move will expose on the next pass.",
        objective: FOUNDATIONS,
        moves: &[
            ALTERNATE,
            KINGS,
            "Move an ordered, exposed run between columns. Turn over any card you uncover.",
            "You may bring a foundation’s top card back down if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "alternating colors", "draw three"],
    navigation: Navigation::Piles,
});
