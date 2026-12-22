use std::sync::Arc;

use super::builders::{checked, renamed};
use crate::engine::klondike;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, FOUNDATIONS,
};
use crate::engine::{ColourRule, DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brisbane", "Brisbane", None);
pub const BRISBANE: &str = IDENTITY.key;

pub fn brisbane() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![0, 1, 2, 3, 4, 5, 6],
            face_up_tail: 0,
        },
        DealStep::Heights {
            role: Tableau,
            heights: vec![5, 5, 5, 4, 4, 4, 4],
            face_up_tail: 5,
        },
    ];
    for rule in &mut spec.rules {
        if rule.from == Tableau && rule.to == Tableau {
            rule.onto.colour = ColourRule::Any;
        }
    }
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, brisbane, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Move any exposed tail onto the next higher rank.",
        layout: "Seven columns start with 5, 6, 7, 7, 8, 9 and 10 cards. Five are open in the first three columns and four in each of the others.",
        stock: "The whole deck is on the table; there is no stock or redeal.",
        tip: "Look past the top card when choosing a tail; the whole visible tail can travel.",
        objective: FOUNDATIONS,
        moves: &[
            "The bottom card of a moved tail must be one rank below the target, regardless of suit and colour.",
            "Only a King-led tail fills a vacancy in an ordinary move.",
            "Only the top card can go to a foundation; foundation cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "mixed exposed tails"],
    navigation: Navigation::Piles,
});
