use std::sync::Arc;

use super::table::{checked, Finish, Table, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Layout, RefillRule, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("chelicera", "Chelicera", None);

pub fn chelicera() -> Arc<GameSpec> {
    use ZoneRole::{Stock, Tableau};
    let mut spec = Table {
        finish: Finish::Columns(SAME_SUIT),
        ..Table::scorpion(1, [4, 4, 4, 4, 7, 7, 7].map(|n| (n, n)).into())
    }
    .spec(IDENTITY);
    spec.zones
        .push(ZoneSpec::new("stock", Stock, Layout::Pile, (0, 0)));
    spec.deal.push(DealStep::Rest {
        role: Stock,
        face_up: false,
    });
    spec.refill = Some(RefillRule {
        count: 3,
        from: Stock,
        to: Tableau,
        fallback: None,
    });
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, chelicera, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Scorpion where the stock only comes to columns that you empty.",
        layout: "Seven open columns: four of four cards and three of seven. The other 15 cards are the stock.",
        stock: "The stock cannot be dealt by hand. Each column that you empty gets its next three cards, face up, until it runs out after five times.",
        tip: "Empty the short columns early to bring out the stock, since a card in it may be the one that you are waiting for.",
        objective: "Sort the cards into four columns, each from King down to Ace in one suit.",
        moves: &[
            "Build columns down one rank at a time in the same suit.",
            "Move any card together with everything on top of it, in order or not.",
            "Once the stock is empty, only a King, with whatever lies on it, can go to an empty column.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["no foundations", "loose groups", "stock fills gaps"],
    navigation: Navigation::Piles,
});
