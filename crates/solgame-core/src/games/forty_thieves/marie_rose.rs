use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, MaxRun, ZoneRole};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("marie-rose", "Marie Rose", None);

pub fn marie_rose() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 3, 12);
    spec.deal = vec![columns(vec![5; 12], 5), DealStep::REST];
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.run = rule.onto;
            rule.max_run = MaxRun::Unlimited;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    marie_rose,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Sixty Thieves, except that whole runs in suit can move.",
            layout: "Twelve columns of five open cards. The other 96 cards form the stock.",
            tip: "Join short runs whenever you can, since a joined run still moves as one.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["three decks", "same suit", "draw one", "no redeal"],
        navigation: Navigation::Piles,
    },
);
