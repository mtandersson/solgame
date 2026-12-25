use crate::games::freecell::table::{Table, ANY_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("bakers-dozen-two-decks", "Baker’s Dozen (2 Decks)", None);

pub fn bakers_dozen_two_decks() -> Arc<GameSpec> {
    let mut spec = Table {
        build: ANY_SUIT,
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        ..Table::new(2, 26, 0)
    }
    .spec(IDENTITY);
    spec.deal.push(DealStep::StableRankFirst {
        role: Tableau,
        rank: Rank::King,
    });
    let rows = row(13, (0., 1.25)).chain(row(13, (0., 3.5)));
    lay_out(&mut spec, Tableau, rows);
    lay_out(&mut spec, Foundation, row(8, (2.5, 0.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bakers_dozen_two_decks, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Baker’s Dozen with two decks in 26 columns.",
        layout: "26 open columns of four cards in two rows. The Kings of each column lie at its bottom.",
        tip: "There are two of every card. Look for the Aces and Twos that have the fewest cards on them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "singles", "no stock"],
});
