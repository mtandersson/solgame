use std::sync::Arc;

use super::two_way::{
    columns, finished, kind, onto_columns, reserves, table, whatever_the_suits, Supply,
};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, RankStep, Redeals, StockPolicy,
    ZoneRole::{Reserve, Tableau, Waste},
};
use crate::games::klondike::table::ALTERNATING;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("royal-aids", "Royal Aids", None);

pub fn royal_aids() -> Arc<GameSpec> {
    let kinds = [kind(2, Rank::Ace, RankStep::Ascending, 13).empty()];
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), kinds);
    whatever_the_suits(&mut spec, &[Rank::Ace; 8]);
    for home in &mut spec.zones {
        if let Some(onto) = &mut home.onto_override {
            onto.colour = ColourRule::Alternating;
        }
    }
    spec.stock = Some(StockPolicy {
        draw: 1,
        redeals: Redeals::Unlimited,
    });
    reserves(&mut spec, 4, 10, 10);
    columns(&mut spec, 2, 2, 0, 0);
    let kings = EmptyAccepts::Rank(Rank::King);
    for source in [Tableau, Reserve, Waste] {
        spec.rules.push(onto_columns(source, ALTERNATING, kings));
    }
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, royal_aids, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Alternating colours on the foundations too, and as many passes as you like.",
        layout: "The eight Aces start the foundations. Four reserves hold ten open cards each, and two columns start empty. The other 56 cards are the stock.",
        tip: "The two columns only start with Kings. Build them from the reserves, because the waste comes round again anyway.",
        objective: "Build all eight foundations up from Ace to King, in alternating colours.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "reserves", "unlimited redeals"],
    navigation: Navigation::Piles,
});
