use std::sync::Arc;

use super::table::{Finish, Table, ALTERNATING, ROWS};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("trillium", "Trillium", None);

pub fn trillium() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(
        Table {
            onto: ALTERNATING,
            run: ALTERNATING,
            finish: Finish::Runs(ALTERNATING),
            rows: Some(ROWS),
            ..Table::spider(2, vec![(4, 1); 13])
        }
        .build(IDENTITY),
    );
    let rest = spec.deal.pop().expect("stock");
    spec.deal = [false, true, false, true]
        .map(|face_up| DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up,
        })
        .into();
    spec.deal.push(rest);
    Arc::new(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, trillium, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Thirteen wide columns, built down in alternating colours.",
        layout: "Thirteen columns of four cards: hidden, open, hidden, open. The other 52 cards are the stock.",
        stock: "Deal one card onto every column, vacant ones too, four times in all. No redeal.",
        tip: "You can see every second card. Dig where two useful cards lie close together.",
        objective: "Complete eight runs from King down to Ace, each in alternating colours.",
        moves: &[
            "Build columns down in alternating colours.",
            "Move one card, or an open descending group of alternating colours.",
            "Any card or movable group may start an empty column.",
            "A hidden card turns up as soon as it is uncovered.",
            "A full run from King to Ace in alternating colours goes home by itself.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["alternating colours", "two decks", "thirteen columns"],
    navigation: Navigation::Piles,
});
