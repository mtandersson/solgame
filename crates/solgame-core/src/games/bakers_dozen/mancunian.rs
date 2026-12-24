use super::realm::realm;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("mancunian", "Mancunian", None);

pub fn mancunian() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(realm());
    spec.rename(IDENTITY);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Tableau {
            rule.onto.colour = ColourRule::Any;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, mancunian, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 340 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Realm with columns that build whatever the suit.",
        layout: "Four open columns of seven cards followed by four open columns of six.",
        tip: "Nearly every card has a place in the columns, so think about which cards you cover.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["open tableau", "two foundation directions", "any suit"],
    navigation: Navigation::Piles,
});
