use super::builders::{gap_rows, DESKTOP, WITHOUT_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pretzel", "Pretzel", None);

pub fn pretzel() -> Arc<GameSpec> {
    let grid = GapGrid {
        columns: 5,
        ranks: (Rank::Two, Rank::Five),
        redeals: 0,
        ..WITHOUT_ACES
    };
    let mut spec = Arc::unwrap_or_clone(gap_rows(IDENTITY, grid, None));
    spec.left_out = vec![
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pretzel, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Even), ..DESKTOP },
    family: Family::Gaps,
    rules: RuleText {
        summary: "A Gaps puzzle with only sixteen cards.",
        layout: "Four rows of five places hold the cards from Ace to Five. The Aces are set aside, leaving four gaps.",
        objective: "Build each row from Two through Five in one suit, with its gap at the right.",
        stock: "There is no stock and no redeal.",
        moves: &[
            "Put any Two in a gap at the start of a row.",
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a Five.",
        ],
        tip: "The board is small enough to think it through to the end. A Five closes the gap behind it.",
    },
    difficulty: Difficulty::Hard,
    tags: &["montana", "grid", "twenty cards", "no redeal", "quick"],
});
