use crate::games::klondike::table::{dealt_base, Feed, Table, ALTERNATING};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("simplicity", "Simplicity", None);

pub fn simplicity() -> Arc<GameSpec> {
    let down = ALTERNATING.step(RankStep::DescendingWrap);
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(0),
    };
    let mut spec = Table {
        opening: vec![DealStep::one_each(Tableau)],
        onto: down,
        run: down,
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(1, 12, feed)
    }
    .spec(IDENTITY);
    dealt_base(&mut spec);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, simplicity, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Four Seasons with twelve columns in alternating colours.",
        layout: "One card starts its foundation and sets the starting rank for all four. Twelve columns start with one open card, and the other 39 cards are the stock.",
        tip: "Join the twelve cards into a few columns at once, and keep the gaps for cards that fit nowhere.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["dealt base rank", "twelve columns", "single cards"],
});
