use super::builders::folded;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("twenty-three-skidoo", "23 Skidoo", None);

pub fn twenty_three_skidoo() -> Arc<GameSpec> {
    folded(IDENTITY, |spec| {
        spec.reach = Some(Reach {
            role: ZoneRole::Tableau,
            offsets: vec![2, 3],
        });
        spec.win = WinRule::PilesLeft {
            role: ZoneRole::Tableau,
            count: 2,
        };
    })
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, twenty_three_skidoo, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::PackedRows), ..DesktopProfile::DEFAULT },
    family: Family::Row,
    rules: RuleText {
        summary: "Accordion without the neighbours: fold the row two or three places at a time.",
        layout: "All 52 cards lie face up in a row, one per pile. There is no stock.",
        objective: "Bring all cards together in two piles.",
        moves: &[
            "Move a pile onto the pile two or three places to its left.",
            "The top cards must match in rank or suit.",
            "Gaps close up, so the piles after them come nearer.",
        ],
        tip: "The second pile can never move, and the first two never meet. Plan so that every other pile finds its way to one of them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["matching", "two piles", "no stock"],
    navigation: Navigation::Piles,
});
