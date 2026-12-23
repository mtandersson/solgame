use std::sync::Arc;

use super::cell_builders::{finish, ANY};
use super::table::{Table, ALL_TO_COLUMNS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, MaxRun, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("stalactites", "Stalactites", None);

pub fn stalactites() -> Arc<GameSpec> {
    build(IDENTITY, RankStep::AscendingWrap)
}

/// Four cards of any rank start the homes, which build by `step` whatever the suit.
pub(super) fn build(identity: BuiltinIdentity, step: RankStep) -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let first_homes = DealStep::OneEach {
        role: Foundation,
        face_up: true,
    };
    let mut spec = Table {
        deal: vec![first_homes, ALL_TO_COLUMNS],
        max_run: MaxRun::One,
        home_link: Link { rank: step, ..ANY },
        home_empty: EmptyAccepts::None,
        ..Table::new(1, 8, 2)
    }
    .spec(identity);
    for home in spec.zones.iter_mut().filter(|zone| zone.role == Foundation) {
        home.fixed_suit = None;
        home.grid.0 += 2;
    }
    // Nothing is built on the columns, and a card in a cell can only go home.
    spec.rules
        .retain(|rule| rule.to == Foundation || (rule.from, rule.to) == (Tableau, Cell));
    finish(spec)
}

pub(super) const LAYOUT: &str = "Four cards of any rank start the four foundations. The other 48 cards lie open in eight columns of six, and the two cells start empty.";
pub(super) const STOCK: &str = "All cards are dealt; there is no stock.";

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, stalactites, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Four foundations in any suit, two cells, and nothing else to help you.",
        layout: LAYOUT,
        stock: STOCK,
        tip: "Suits do not matter, so follow the ranks: look for columns where the cards already lie in the order that a foundation needs.",
        objective: "Build each foundation up to 13 cards from the rank it starts on, whatever the suits.",
        moves: &[
            "Foundations go up one rank at a time, from King on to Ace.",
            "Only the last card of a column can be played, to a foundation or an empty cell. Nothing can be put on the columns.",
            "Each cell holds one card, and a card in a cell can only go to a foundation.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["any suit", "two cells", "no building"],
    navigation: Navigation::Piles,
}).also_called(&["Old Mole", "Grampus"]);
