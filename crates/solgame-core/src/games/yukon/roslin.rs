use super::builders::renamed;
use crate::engine::klondike;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("roslin", "Roslin", None);

pub fn roslin() -> Arc<GameSpec> {
    let mut spec = renamed(klondike::yukon(), IDENTITY);
    for rule in &mut spec.rules {
        if (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau) {
            rule.onto.rank = RankStep::Adjacent;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, roslin, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::SevenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Yukon where columns build up as well as down.",
        layout: "Seven columns start with 1, 6, 7, 8, 9, 10 and 11 cards. The first is open; the other columns show five cards each.",
        tip: "Every card has twice as many places as in Yukon. Turn a column around by building up before you build down again.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["yukon family", "up or down", "mixed exposed tails"],
    navigation: Navigation::Piles,
})
.also_called(&["Roslyn"]);
