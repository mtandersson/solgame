use super::same_rank::same_rank;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("quads-plus", "Quads +", None);

pub fn quads_plus() -> Arc<GameSpec> {
    let heights = [vec![4; 12], vec![0]].concat();
    let deal = vec![
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        },
        DealStep::Heights {
            role: ZoneRole::Tableau,
            heights,
            face_up_tail: 4,
        },
    ];
    same_rank(IDENTITY, 13, 1, Some(4), EmptyAccepts::Any, deal).finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, quads_plus, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Quads with all Aces home and one empty column from the start.",
        layout: "The four Aces start the foundations. Twelve columns hold four open cards each, and the thirteenth is empty.",
        tip: "All other columns are full, so the first move goes to the empty one. Choose a card that others can join.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["same rank", "columns of four", "aces home"],
    navigation: Navigation::Piles,
});
