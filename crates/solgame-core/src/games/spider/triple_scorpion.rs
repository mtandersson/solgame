use std::sync::Arc;

use super::scorpion::scorpion;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::games::large::{enlarge, finish};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("triple-scorpion", "Triple Scorpion", None);

pub fn triple_scorpion() -> Arc<GameSpec> {
    let mut spec = enlarge(scorpion(), IDENTITY, 3, 13);
    spec.zones.retain(|zone| zone.role != ZoneRole::Stock);
    spec.deal_row = None;
    spec.deal = vec![DealStep::OpenTails {
        role: ZoneRole::Tableau,
        columns: [vec![(12, 7); 6], vec![(12, 12); 7]].concat(),
    }];
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, triple_scorpion, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion with three decks and nothing held back in a stock.",
        layout: "Thirteen columns hold twelve cards each. The first six hide their bottom five cards; everything else is open.",
        stock: "Every card is dealt at the start; there is no stock.",
        tip: "Follow the chain before you move: the card you free may be the one you need next.",
        objective: "Complete twelve runs from King down to Ace, each in a single suit.",
        moves: &[
            "Move any open card together with all cards covering it, in whatever order they lie.",
            "The card you lift must be one rank lower than the card it lands on and of the same suit.",
            "Only a King, alone or with the cards covering it, can fill an empty column.",
            "A complete run from King to Ace goes home by itself.",
            "A hidden card turns face up as soon as it is uncovered.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "unordered groups", "same suit", "no stock"],
    navigation: Navigation::Piles,
});
