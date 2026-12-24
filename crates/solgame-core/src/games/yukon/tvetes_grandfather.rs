use super::builders::{opening, renamed};
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("tvetes-grandfather", "Tvete’s Grandfather", None);

pub fn tvetes_grandfather() -> Arc<GameSpec> {
    let columns = [(1, 1), (7, 5), (9, 5), (11, 5), (10, 5), (8, 5), (6, 5)];
    let mut spec = renamed(klondike::russian(), IDENTITY);
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.deal = vec![opening(columns)];
    spec.gather = Some(GatherRule {
        redeals: 2,
        heights: columns.map(|(all, _)| all).into(),
        order: GatherOrder::Rows,
        cells: false,
        shuffled: true,
        with_stock: false,
        faces: GatherFaces::Under(columns.map(|(all, open)| all - open).into()),
        first: None,
    });
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tvetes_grandfather, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Russian Solitaire in a hill, with two redeals.",
        layout: "Seven columns hold 1, 7, 9, 11, 10, 8 and 6 cards. The first is one open card, and each of the others shows its last five.",
        stock: "You may redeal (D) twice, at any time. The cards in the columns are gathered, shuffled and dealt out in the same way as at the start, first the hidden cards and then the open ones, for as long as they last.",
        tip: "Bring home what you can before you redeal. The fewer cards are left, the fewer are hidden in the new deal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["yukon family", "same suit", "two redeals"],
    navigation: Navigation::Piles,
});
