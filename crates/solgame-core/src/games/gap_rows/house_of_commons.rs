use super::builders::{gap_rows, DESKTOP, WITHOUT_ACES};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("house-of-commons", "House of Commons", None);

pub fn house_of_commons() -> Arc<GameSpec> {
    let grid = GapGrid {
        columns: 10,
        ranks: (Rank::Two, Rank::Ten),
        redeals: 1,
        ..WITHOUT_ACES
    };
    let mut spec = Arc::unwrap_or_clone(gap_rows(IDENTITY, grid, None));
    spec.left_out = vec![Rank::Jack, Rank::Queen, Rank::King];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, house_of_commons, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Even), ..DESKTOP },
    family: Family::Gaps,
    rules: RuleText {
        summary: "Gaps without court cards, and with only one redeal.",
        layout: "Four rows of ten places hold the cards from Ace to Ten. The Aces are set aside, leaving four gaps.",
        objective: "Build each row from Two through Ten in one suit, with its gap at the right.",
        stock: "When no move remains, use Redeal (D). You can do this once. The cards that are not in order yet are mixed and dealt again, with one gap in each row right after the cards that stay.",
        moves: &[
            "Put any Two in a gap at the start of a row.",
            "Put a card in a gap if the card on the left of it is the next lower one of the same suit.",
            "Nothing goes to the right of a Ten.",
        ],
        tip: "Rows are short, so a gap behind a Ten comes early. Count which Tens you can keep at the right.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["montana", "grid", "forty cards", "one redeal"],
});
