use std::sync::Arc;

use super::builders::{tableau_rules, validated};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip, ALTERNATE,
};
use crate::engine::{
    EmptyAccepts, GameId, GameSpec, Layout, MaxRun, MoveRule, Redeals, StockPolicy, ZoneRole,
    ZoneSpec,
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
    let takeback = tableau_rules(&mut spec)
        .find(|rule| rule.from == ZoneRole::Tableau)
        .expect("tableau rule");
    let takeback = MoveRule {
        from: ZoneRole::Foundation,
        max_run: MaxRun::One,
        ..*takeback
    };
    spec.rules.push(takeback);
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
        stock: "Draw one to the waste at a time and play its top card. There is no recycle.",
        tip: "Clear the shallow columns to open gaps before trying to move the longest stacks.",
        objective: "Build eight suited foundations from Ace through King.",
        moves: &[
            ALTERNATE,
            "An empty column accepts any legal exposed run or single card.",
            "Move an ordered, exposed run between columns. Turn up any hidden card you uncover.",
            "You can bring the top card of a foundation back if it fits a column.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "two decks", "single pass"],
    navigation: Navigation::Piles,
});
