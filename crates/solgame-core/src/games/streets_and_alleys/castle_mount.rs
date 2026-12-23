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
            rule.max_run = MaxRun::Unlimited;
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
        stock: "Every card is dealt face up at the start; there is no stock.",
        tip: "Kings only move to empty columns, so start with a column that has none in the way.",
        objective: "Move all 156 cards home: twelve foundations from Ace to King, three in each suit.",
        moves: &[
            "Build columns downward regardless of suit.",
            "Move several cards together only when they form a run in one suit.",
            "Any card or run in suit can fill an empty column.",
            "Build the foundations up in suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "open tableau", "movable runs"],
    navigation: Navigation::Piles,
});
