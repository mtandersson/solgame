use std::sync::Arc;

use super::beleaguered_castle::beleaguered_castle;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{ColourRule, GameSpec, Link, MaxRun, RankStep, SuitRule, ZoneRole};
use crate::games::large::{columns, enlarge, finish, start_with_aces};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("castle-mount", "Castle Mount", None);

pub fn castle_mount() -> Arc<GameSpec> {
    let mut spec = enlarge(beleaguered_castle(), IDENTITY, 3, 12);
    spec.deal = vec![columns(vec![12; 12], 12)];
    start_with_aces(&mut spec);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.max_run = MaxRun::UnlimitedWithEmptyBuffers;
            rule.run = Link {
                rank: RankStep::Descending,
                colour: ColourRule::Any,
                suit: SuitRule::Same,
            };
        }
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, castle_mount, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Castles,
    rules: RuleText {
        summary: "Beleaguered Castle with three decks and twelve deep columns.",
        layout: "The twelve Aces start the foundations. The other cards form twelve columns of twelve, all open.",
        tip: "Kings only move to empty columns, so start with a column that has none in the way.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "open tableau", "movable runs"],
    navigation: Navigation::Piles,
});
