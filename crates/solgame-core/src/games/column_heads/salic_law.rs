use super::builders::{Heads, Homes};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("salic-law", "Salic Law", None);

pub fn salic_law() -> Arc<GameSpec> {
    Heads {
        homes: vec![Homes::up(Rank::Ace, 11).over_columns(false)],
        court: Some(Rank::Queen),
        ..Heads::of(Rank::King)
    }
    .build(IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, salic_law, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Every King starts a column, and the Queens stand aside.",
        layout: "The eight Queens lie in a row of their own and stay there. One King starts the first of eight columns. The other 95 cards are the stock.",
        objective: "Build eight foundations up from Ace to Jack. Suits do not matter. The Kings stay in their columns.",
        stock: "Deal one card at a time onto the last column. A King starts the next column. There is no redeal.",
        moves: &[
            "At any time, even between two deals, the last card of every column can go to a foundation.",
            "A foundation can be started once there is a King in the column below it.",
            "A column with only its King takes any one card. Nothing else is built on the columns.",
            "Move one card at a time. The Kings never move.",
        ],
        tip: "Play low cards while you deal. Whatever you leave gets buried until the next King turns up.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "any suit", "no redeal"],
    navigation: Navigation::Piles,
});
