use std::sync::Arc;

use super::builders::{finish, with_decks};
use super::classic::canfield;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{EmptyAccepts, GameSpec, Redeals, StockPolicy, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("american-toad", "American Toad", None);

pub fn american_toad() -> Arc<GameSpec> {
    let mut spec = with_decks(canfield(), IDENTITY, 2, 8, 20);
    // Once the reserve is gone, only the waste starts a column.
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau && rule.from != ZoneRole::Waste {
            rule.empty = EmptyAccepts::None;
        }
    }
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(1),
    });
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    american_toad,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Canfield,
        rules: RuleText {
            summary: "A friendly two-deck Canfield with eight columns and two passes, one card at a time.",
            layout: "Twenty cards form the reserve with only the top one open. One card starts the first foundation, and eight columns start with one card each. The other 75 cards are the stock.",
            tip: "After the reserve, an empty column takes only the waste card, so keep columns open for cards that the waste is hiding.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Easy,
        tags: &["two decks", "reserve", "draw one", "one redeal"],
        navigation: Navigation::Piles,
    },
);
