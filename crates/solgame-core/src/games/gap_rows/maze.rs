use super::builders::{gap_rows, DESKTOP};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("maze", "Maze", None);

pub fn maze() -> Arc<GameSpec> {
    let grid = GapGrid {
        columns: 9,
        rows: 6,
        ranks: (Rank::Ace, Rank::Queen),
        aside: Some(Rank::King),
        firsts_left: false,
        fit: GapFit::AfterOrBefore,
        ring: true,
        redeals: 0,
    };
    gap_rows(IDENTITY, grid, None)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, maze, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Even), ..DESKTOP },
    family: Family::Gaps,
    rules: RuleText {
        summary: "Bring four suits in order on a grid without a beginning or an end.",
        layout: "All 52 cards lie face up in six rows of nine places, with two places left over. The Kings are then set aside, which makes six gaps.",
        objective: "Bring each suit in order from Ace to Queen without a gap in between. A suit may start anywhere, and gaps may lie between the suits.",
        stock: "There is no stock and no redeal.",
        moves: &[
            "The rows follow each other: the end of a row leads on to the start of the next, and the last place leads back to the first.",
            "Put a card in a gap if the card before it is the next lower one of the same suit.",
            "Or put a card there if the card after the gap is the next higher one of the same suit.",
            "An Ace of any suit may also go behind a Queen.",
        ],
        tip: "Six gaps look like plenty, but each fills up fast. Grow long runs from both ends and leave their middle alone.",
    },
    difficulty: Difficulty::Hard,
    tags: &["montana", "spaces", "grid", "ring", "no redeal"],
    navigation: Navigation::Piles,
});
