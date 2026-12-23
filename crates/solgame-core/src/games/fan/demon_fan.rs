use std::sync::Arc;

use super::redealt::Redealt;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, GatherOrder, GatherRule, ZoneRole};
use crate::games::klondike::table::{validated, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("demon-fan", "Demon Fan", None);

pub fn demon_fan() -> Arc<GameSpec> {
    let heights = [vec![3; 16], vec![2; 2]].concat();
    let columns = vec![DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: heights.clone(),
        face_up_tail: 1,
    }];
    let mut spec = Redealt {
        onto: ALTERNATING,
        aces_home: false,
        ..Redealt::new(1, 18, 2, columns)
    }
    .spec(IDENTITY);
    spec.gather = Some(GatherRule {
        redeals: 6,
        heights,
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        hidden: true,
        first: None,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, demon_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Eighteen small fans with hidden cards and six redeals.",
        layout: "Sixteen fans have three cards and two have two, each with only its last card open.",
        stock: "You may redeal (D) six times, at any time. The columns are gathered from left to right, each from its bottom card, and dealt out again without a shuffle, one card to each of the eighteen columns in turn. Only the last card of each column is open.",
        tip: "A King at the bottom does no harm. Build long columns on the right, so that Kings are dealt early.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["fans", "hidden cards", "six redeals"],
    navigation: Navigation::Piles,
});
