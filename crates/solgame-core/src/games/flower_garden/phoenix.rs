use std::sync::Arc;

use super::builders::build_garden;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, ZoneRole};
use crate::games::klondike::table::ALTERNATING;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("phoenix", "Phoenix", None);

pub fn phoenix() -> Arc<GameSpec> {
    let mut game = build_garden(IDENTITY, true);
    for rule in &mut Arc::make_mut(&mut game).rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto = ALTERNATING;
            rule.run = ALTERNATING;
            if rule.from == ZoneRole::Tableau {
                rule.max_run = MaxRun::Unlimited;
            }
        }
    }
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, phoenix, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveRows), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Arizona with columns that build in alternating colours.",
        layout: "Six columns each start with six open cards. Sixteen more lie one by one in the bouquet.",
        tip: "A card from the bouquet never comes back, so play it where it lets a run move.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["bouquet", "open tableau", "runs", "no stock"],
    navigation: Navigation::Piles,
});
