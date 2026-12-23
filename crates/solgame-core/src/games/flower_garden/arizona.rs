use std::sync::Arc;

use super::builders::build_garden;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{GameSpec, MaxRun, ZoneRole};
use crate::games::klondike::table::ANY_SUIT;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("arizona", "Arizona", None);

pub fn arizona() -> Arc<GameSpec> {
    let mut game = build_garden(IDENTITY, true);
    for rule in &mut Arc::make_mut(&mut game).rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto = ANY_SUIT;
            rule.run = ANY_SUIT;
            if rule.from == ZoneRole::Tableau {
                rule.max_run = MaxRun::Unlimited;
            }
        }
    }
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, arizona, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::ReserveRows), ..DesktopProfile::DEFAULT },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Wildflower where any ordered run moves, whatever the suits.",
        layout: "Six columns each start with six open cards. Sixteen more lie one by one in the bouquet.",
        tip: "Runs move freely here. Use that to dig out the Aces, and keep the bouquet for later.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["bouquet", "open tableau", "runs", "no stock"],
    navigation: Navigation::Piles,
});
