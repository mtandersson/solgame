use super::flake::up_and_down;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("four-leaf-clovers", "Four Leaf Clovers", None);

pub fn four_leaf_clovers() -> Arc<GameSpec> {
    let mut spec = up_and_down(IDENTITY, vec![4; 13], EmptyAccepts::None);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = EmptyAccepts::Rank(Rank::Ace);
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, four_leaf_clovers, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Thirteen short columns, and one foundation that goes from Ace to King four times.",
        layout: "Thirteen columns hold four open cards each. The only foundation starts empty.",
        objective: "Bring all cards onto one foundation, up from Ace to King four times in a row, whatever the suits.",
        tip: "Four cards of every rank are needed, one in each round. Keep one of each within reach.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["one foundation", "up or down", "thirteen columns"],
    navigation: Navigation::Piles,
});
