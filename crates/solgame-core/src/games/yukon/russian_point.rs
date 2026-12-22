use std::sync::Arc;

use super::builders::{checked, opening, renamed};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{DealRowRule, DealRowWidth, DealStep, GameSpec, Layout, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("russian-point", "Russian Point", None);
pub const RUSSIAN_POINT: &str = IDENTITY.key;

pub fn russian_point() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::russian(), IDENTITY);
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.deal = vec![
        opening([(1, 1), (3, 1), (5, 1), (7, 1), (5, 1), (3, 1), (1, 1)]),
        DealStep::Rest {
            role: ZoneRole::Stock,
            face_up: false,
        },
    ];
    spec.deal_row = Some(DealRowRule {
        to: ZoneRole::Tableau,
        require_no_empty: false,
        width: DealRowWidth::AllowFinalPartial,
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, russian_point, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Open a pointed layout by mixing same-suit tail moves with four stock rounds.",
        layout: "Seven columns start at heights 1, 3, 5, 7, 5, 3 and 1. Only each column's top card is face up. The stock holds the other 27 cards.",
        stock: "Deal one card face up per column, including gaps. The last row contains only six cards. There is no redeal.",
        tip: "Try moving useful tails before a fresh row covers them.",
        objective: FOUNDATIONS,
        moves: &[
            "Move any face-up tail onto a card exactly one rank higher of the same suit.",
            "Only a King-led tail can fill a gap in an ordinary move. A stock row may deal into gaps.",
            "Only a top card can go home. Home cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "suited building", "partial last row"],
    navigation: Navigation::Piles,
});
