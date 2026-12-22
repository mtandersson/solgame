use std::sync::Arc;

use super::builders::{checked, opening, renamed};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{DealRowRule, DealRowWidth, DealStep, GameSpec, Layout, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("queenie", "Queenie", None);
pub const QUEENIE: &str = IDENTITY.key;

pub fn queenie() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    spec.zones.push(ZoneSpec::new(
        "stock",
        ZoneRole::Stock,
        Layout::Pile,
        (0, 0),
    ));
    spec.deal = vec![
        opening([(1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7)]),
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, queenie, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Move Yukon tails and decide when to deal another stock row.",
        layout: "The seven columns start fully open at heights one through seven. The other 24 cards form the stock.",
        stock: "Deal a card face up to every column, even empty ones. The fourth row has only three cards. There is no redeal.",
        tip: "Look past the top card when choosing a tail; the whole visible tail can travel.",
        objective: FOUNDATIONS,
        moves: &[
            "The bottom card of a moved tail must be one rank below the target and of the opposite colour.",
            "Only a King-led tail fills a vacancy in an ordinary move.",
            "Only the top card can go to a foundation; foundation cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "mixed exposed tails"],
    navigation: Navigation::Piles,
});
