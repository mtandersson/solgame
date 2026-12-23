use std::sync::Arc;

use super::classic::forty_thieves;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, ZoneRole};
use crate::games::large::{columns, enlarge, finish, REST};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("marie-rose", "Marie Rose", None);

pub fn marie_rose() -> Arc<GameSpec> {
    let mut spec = enlarge(forty_thieves(), IDENTITY, 3, 12);
    spec.deal = vec![columns(vec![5; 12], 5), REST];
    for rule in &mut spec.rules {
        if rule.from == ZoneRole::Tableau && rule.to == ZoneRole::Tableau {
            rule.run = rule.onto;
            rule.max_run = MaxRun::Unlimited;
        }
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, marie_rose, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Sixty Thieves, except that whole runs in suit can move.",
        layout: "Twelve columns of five open cards. The other 96 cards form the stock.",
        stock: "Turn one card at a time onto the waste. There is no redeal.",
        tip: "Join short runs whenever you can, since a joined run still moves as one.",
        objective: "Move all 156 cards home: twelve foundations from Ace to King, three in each suit.",
        moves: &[
            "Build columns downward in the same suit, moving any ordered part of a run.",
            "Any card or run can fill an empty column.",
            "Only the top card of the waste can be played.",
            "Start a foundation with any Ace and build it up in that suit. Cards at home stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["three decks", "same suit", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
