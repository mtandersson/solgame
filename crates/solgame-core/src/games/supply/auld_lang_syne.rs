use super::builders::{aces_home, builds, game, homes, piles, stock_rest, up, ANY};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("auld-lang-syne", "Auld Lang Syne", None);
pub const AULD_LANG_SYNE: &str = IDENTITY.key;

pub fn auld_lang_syne() -> Arc<GameSpec> {
    rows(IDENTITY, 4, true).finish()
}

/// Columns that get an open card each from the stock at a time, and give their
/// cards only to four foundations of any suits.
pub(super) fn rows(identity: BuiltinIdentity, columns: u8, aces: bool) -> GameSpec {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = game(identity, 1);
    spec.zones = vec![ZoneSpec::stock((1, 0))];
    // The foundations stand over the middle of the columns.
    let first = 3 + (columns - 4) / 2;
    spec.zones
        .extend(homes((first..first + 4).map(|column| (column, 0)), false));
    let columns = (3..3 + columns).map(|column| (column, 1));
    spec.zones.extend(piles(Tableau, "tableau", columns, None));
    if aces {
        spec.deal.push(aces_home(false));
    }
    spec.deal.extend([up(Tableau), stock_rest()]);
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
        redeals: 0,
    });
    spec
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
        tip: "Choose which available home gets the next rank. Suits do not matter there.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four rows", "rank-only homes", "no tableau building"],
    navigation: Navigation::Piles,
});
