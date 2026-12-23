use std::sync::Arc;

use super::builders::{tableau_rules, validated};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{
    EmptyAccepts, GameId, GameSpec, Layout, Redeals, StockPolicy, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-harp", "Big Harp", None);
pub const BIG_HARP: &str = IDENTITY.key;

pub fn big_harp() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(crate::engine::double_klondike::double_klondike());
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.zones.push(ZoneSpec::new(
        "tableau10",
        ZoneRole::Tableau,
        Layout::FanDown,
        (9, 1),
    ));
    for rule in tableau_rules(&mut spec) {
        rule.empty = EmptyAccepts::Any;
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_harp, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::WideStock(10)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Work through a ten-column staircase with two decks and flexible gaps.",
        layout: "Ten columns begin with one through ten cards, only the uppermost card showing. There are 49 cards in the stock.",
        tip: "Clear the shallow columns to open gaps before trying to move the longest stacks.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "two decks", "single pass"],
    navigation: Navigation::Piles,
});
