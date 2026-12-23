use std::sync::Arc;

use super::builders::{aces_home, builds, checked, game, homes, piles, stock_rest, up, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealRowRule, DealRowWidth, EmptyAccepts, GameSpec, Layout, Link, RankStep, ZoneRole, ZoneSpec,
};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("auld-lang-syne", "Auld Lang Syne", None);
pub const AULD_LANG_SYNE: &str = IDENTITY.key;

pub fn auld_lang_syne() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Stock, Tableau};
    let mut spec = game(IDENTITY, 1);
    spec.zones = vec![ZoneSpec::new("stock", Stock, Layout::Pile, (1, 0))];
    spec.zones
        .extend(homes([(3, 0), (4, 0), (5, 0), (6, 0)], false));
    spec.zones.extend(piles(
        Tableau,
        "tableau",
        [(3, 1), (4, 1), (5, 1), (6, 1)],
        None,
    ));
    spec.deal = vec![aces_home(false), up(Tableau), stock_rest()];
    spec.rules = builds(
        [Tableau],
        Foundation,
        Link {
            rank: RankStep::Ascending,
            ..ANY
        },
        EmptyAccepts::Rank(Rank::Ace),
    );
    spec.stock = None;
    spec.deal_row = Some(DealRowRule {
        to: Tableau,
        require_no_empty: false,
        width: DealRowWidth::Full,
        per_pile: 1,
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, auld_lang_syne, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Choose homes for top cards before each new row covers them.",
        layout: "Four Aces start in the foundations. Each of four tableau piles starts with one open card.",
        stock: "Deal four more cards at a time, one to each tableau including gaps. There are eleven rows and no redeal.",
        tip: "Choose which available home gets the next rank. Suits do not matter there.",
        objective: "Reach King in all four foundations.",
        moves: &[
            "Only the top card of a tableau pile can move to a foundation.",
            "Foundations build up by rank even when suits differ. Cards cannot move between, or back to, tableau piles.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four rows", "rank-only homes", "no tableau building"],
    navigation: Navigation::Piles,
});
