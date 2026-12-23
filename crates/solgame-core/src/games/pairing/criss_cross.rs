use std::sync::Arc;

use super::refill_pairs::refill_pairs;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, GameSpec, Layout, PairMatch, Redeals, SingleRemoval, StockPolicy, ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("criss-cross", "Criss Cross", None);

pub fn criss_cross() -> Arc<GameSpec> {
    let mut game = refill_pairs(
        IDENTITY,
        4,
        |index| (index, 1),
        PairMatch::EqualRank,
        SingleRemoval::Never,
        52,
    );
    let spec = Arc::make_mut(&mut game);
    spec.zones.push(ZoneSpec::new(
        "waste",
        ZoneRole::Waste,
        Layout::Pile,
        (1, 0),
    ));
    let [.., DealStep::Rest { face_up, .. }] = &mut spec.deal[..] else {
        unreachable!("the stock is dealt last")
    };
    *face_up = true;
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Limited(0),
    });
    spec.pair
        .as_mut()
        .expect("equal ranks")
        .from
        .extend([ZoneRole::Waste, ZoneRole::Stock]);
    spec.validate()
        .expect("built-in Criss Cross rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, criss_cross, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Pair equal ranks from four cards, the stock and the waste, once through the deck.",
        layout: "Four open cards lie in a row. The other 48 are the stock, which lies face up.",
        tip: "Before you turn a card, see whether the top of the stock pairs with something. A card buried in the waste may never come back.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["same rank", "single pass", "open stock"],
    navigation: Navigation::Piles,
});
