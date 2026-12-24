use super::table::{columns_then_cells, Table, UP_SUITED_WRAP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("petal", "Petal", None);

pub fn petal() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    let homes = vec![
        DealStep::MatesOfNextCardToSuitPiles { role: Foundation },
        DealStep::FirstCardToSuitPile { role: Foundation },
    ];
    Table {
        deal: [homes, columns_then_cells(vec![6, 6, 6, 6, 5, 5, 5, 5])].concat(),
        home_link: UP_SUITED_WRAP,
        home_empty: EmptyAccepts::SharedFoundationBase,
        ..Table::new(1, 8, 4)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, petal, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::Cells),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "FreeCell with full cells and foundations that start on any rank.",
        layout: "Four cards of one rank start the foundations. Four open columns of six and four of five are dealt, and each of the four cells holds a card.",
        tip: "The cells start full. Find a place for at least one of their cards before you dig.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["dealt base rank", "full cells", "open tableau"],
    navigation: Navigation::Piles,
});
