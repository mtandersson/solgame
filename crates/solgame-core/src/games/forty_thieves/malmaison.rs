use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, MaxRun, ZoneRole};
use crate::games::large::{columns, enlarge};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("malmaison", "Malmaison", None);

/// Politaire describes this as four-deck Eighty Thieves with movable runs, but its
/// table inherits three decks and would repeat Marie Rose. This follows the description.
pub fn malmaison() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 4, 10);
    spec.deal = vec![columns(vec![8; 10], 8), DealStep::REST];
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
    malmaison,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FortyThieves,
        rules: RuleText {
            summary: "Eighty Thieves, except that whole runs in suit can move.",
            layout: "Ten columns of eight open cards. The other 128 cards form the stock.",
            tip: "Pick one deep column to dig out and build runs elsewhere while you do.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Hard,
        tags: &["four decks", "same suit", "draw one", "no redeal"],
        navigation: Navigation::Piles,
    },
);
