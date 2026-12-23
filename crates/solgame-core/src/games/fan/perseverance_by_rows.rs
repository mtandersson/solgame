use std::sync::Arc;

use super::redealt::Redealt;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, GatherOrder, GatherRule, MaxRun, ZoneRole};
use crate::games::klondike::table::{equal, validated};
use crate::Rank;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("perseverance-by-rows", "Perseverance by Rows", None);

pub fn perseverance_by_rows() -> Arc<GameSpec> {
    let kings_down = DealStep::StableRankFirst {
        role: ZoneRole::Tableau,
        rank: Rank::King,
    };
    let columns = [equal(12, 4, 4), vec![kings_down]].concat();
    let mut spec = Redealt {
        max_run: MaxRun::Unlimited,
        ..Redealt::new(1, 12, 2, columns)
    }
    .spec(IDENTITY);
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: vec![4; 12],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        hidden: false,
        first: Some(Rank::King),
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, perseverance_by_rows, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Perseverance with two redeals that spread the cards widely.",
        layout: "The Aces start the foundations. The other cards form twelve open columns of four, with every King at the bottom of its column.",
        stock: "You may redeal (D) twice, at any time. The columns are gathered from left to right, each from its bottom card, and dealt out again without a shuffle, one card to each of the twelve columns in turn. Kings go to the bottom of their columns.",
        tip: "Kings go below their columns by themselves, so work on what lies on the Queens.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "suited runs", "two redeals"],
    navigation: Navigation::Piles,
});
