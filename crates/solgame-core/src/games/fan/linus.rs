use std::sync::Arc;

use super::redealt::Redealt;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, GatherOrder, GatherRule, ZoneRole};
use crate::games::klondike::table::{validated, ALTERNATING};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("linus", "Linus", None);

pub fn linus() -> Arc<GameSpec> {
    let heights = [vec![3; 17], vec![1]].concat();
    let columns = vec![DealStep::Heights {
        role: ZoneRole::Tableau,
        heights: heights.clone(),
        face_up_tail: 3,
    }];
    let mut spec = Redealt {
        onto: ALTERNATING,
        aces_home: false,
        ..Redealt::new(1, 18, 2, columns)
    }
    .spec(IDENTITY);
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights,
        order: GatherOrder::Columns,
        cells: false,
        shuffled: true,
        with_stock: false,
        hidden: false,
        first: None,
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, linus, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "La Belle Lucie with fans that build in alternating colours.",
        layout: "Seventeen fans have three open cards and the last fan has one.",
        stock: "You may redeal (D) twice, at any time. The cards in the fans are shuffled together and laid out again three to a fan.",
        tip: "An empty fan is lost until the next redeal, so do not clear one without a reason.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "two redeals", "alternating colours"],
    navigation: Navigation::Piles,
});
