use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, RankStep, RefillRule, SuitRule, ZoneRole};
use crate::games::spider::table::{checked, Finish, Table, ANY_SUIT, KINGS_ONLY, SAME_SUIT};

/// Down in rank, and a King lies on an Ace.
const ROUND: Link = Link {
    rank: RankStep::DescendingWrap,
    ..ANY_SUIT
};
const ROUND_IN_SUIT: Link = Link {
    suit: SuitRule::Same,
    ..ROUND
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("brown-recluse", "Brown Recluse", None);

pub fn brown_recluse() -> Arc<GameSpec> {
    let mut spec = Table {
        waste: true,
        onto: ROUND,
        run: ROUND_IN_SUIT,
        empty: KINGS_ONLY,
        finish: Finish::Columns(SAME_SUIT),
        ..Table::spider(2, vec![(1, 1); 10])
    }
    .spec(IDENTITY);
    spec.refill = Some(RefillRule {
        count: 1,
        from: ZoneRole::Waste,
        to: ZoneRole::Tableau,
        fallback: Some(ZoneRole::Stock),
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, brown_recluse, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }), ..DesktopProfile::DEFAULT },
    family: Family::Spider,
    rules: RuleText {
        summary: "Ten single cards, and gaps that fill themselves.",
        layout: "Ten columns of one open card. The other 94 cards are the stock.",
        tip: "Clear short columns while the stock lasts, for each one brings in a card. Afterwards only Kings fill a gap.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "waste pile", "automatic refill", "sorted columns"],
    navigation: Navigation::Piles,
});
