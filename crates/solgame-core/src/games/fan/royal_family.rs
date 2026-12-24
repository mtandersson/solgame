use std::sync::Arc;

use super::redealt::Redealt;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    EmptyAccepts, GameSpec, GatherOrder, GatherRule, Link, MaxRun, RankStep, ZoneRole,
};
use crate::games::klondike::table::{equal, homes_first, validated, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-family", "Royal Family", None);

/// Twelve open columns of four that build both ways in suit, on foundations that
/// start with `base`, and redeals by rows without a shuffle.
pub(super) fn family(
    identity: BuiltinIdentity,
    base: Rank,
    up: RankStep,
    redeals: u8,
) -> Arc<GameSpec> {
    let mut spec = Redealt {
        onto: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        max_run: MaxRun::OneWithEmptyBuffers,
        aces_home: false,
        ..Redealt::new(1, 12, 2, homes_first(base, 1, equal(12, 4, 4)))
    }
    .spec(identity);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = up;
            rule.empty = EmptyAccepts::Rank(base);
        } else {
            rule.empty = EmptyAccepts::Any;
        }
    }
    spec.gather = Some(GatherRule {
        redeals,
        heights: vec![4; 12],
        order: GatherOrder::Rows,
        cells: false,
        shuffled: false,
        with_stock: false,
        hidden: false,
        first: None,
    });
    validated(spec)
}

pub fn royal_family() -> Arc<GameSpec> {
    family(IDENTITY, Rank::King, RankStep::Descending, 1)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_family, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Fans,
    rules: RuleText {
        summary: "Build down from the Kings, with open columns that go both up and down.",
        layout: "The four Kings start the foundations. The other 48 cards form twelve open columns of four.",
        stock: "Once, at any time, you may redeal (D). The columns are gathered from left to right, each from its bottom card, and dealt out again without a shuffle, one card to each of the twelve columns in turn.",
        tip: "An empty column takes any card, so you can turn a run round there. Most deals need no redeal at all.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open tableau", "in suit", "one redeal"],
    navigation: Navigation::Piles,
});
