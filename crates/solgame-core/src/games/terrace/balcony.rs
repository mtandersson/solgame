use std::sync::Arc;

use super::builders::{fill_from_stock, Terrace};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, Link, MoveRule, RankStep, ZoneRole};
use crate::games::klondike::table::validated;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("balcony", "Balcony", None);

pub fn balcony() -> Arc<GameSpec> {
    let mut spec = Terrace {
        decks: 1,
        columns: 7,
        reserve: 7,
        dealt_base: true,
        ..Terrace::SIGNORA
    }
    .spec(IDENTITY);
    fill_from_stock(&mut spec);
    let build = *spec
        .rules
        .iter()
        .find(|rule| (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau))
        .expect("columns are built");
    // Gaps stay open only when the stock and the waste have run out.
    spec.rules.push(MoveRule {
        from: ZoneRole::Reserve,
        onto: Link {
            rank: RankStep::Never,
            ..build.onto
        },
        ..build
    });
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, balcony, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "A small one-deck game where the reserve waits for the foundations.",
        layout: "One card starts the foundations. Seven columns have one open card each, seven open cards form the reserve, and the other 37 are the stock.",
        tip: "Save an empty column for the end, when the reserve may use it too.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["one deck", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
