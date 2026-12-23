use std::sync::Arc;

use super::builders::{checked, row_stock_yukon};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, ZoneRole};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("milligan-yukon", "Milligan Yukon", None);

pub fn milligan_yukon() -> Arc<GameSpec> {
    let mut spec = GameSpec::clone(&row_stock_yukon(IDENTITY, 8, false));
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.empty = EmptyAccepts::Rank(Rank::King);
        }
    }
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, milligan_yukon, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }), ..DesktopProfile::DEFAULT },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Lexington Harp with empty columns for Kings only.",
        layout: "Eight columns hold one to eight cards, each with only its last card open. The other 68 cards are the stock.",
        tip: "Turn up the longest columns first. Each deal hides their last open cards under one more.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "Yukon", "stock rows"],
    navigation: Navigation::Piles,
});
