use super::lucky_thirteen::lucky;
use crate::games::klondike::table::{KINGS_ONLY, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("lucky-piles", "Lucky Piles", None);

pub fn lucky_piles() -> Arc<GameSpec> {
    let either_way = Link {
        rank: RankStep::Adjacent,
        ..SAME_SUIT
    };
    lucky(IDENTITY, either_way, KINGS_ONLY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    lucky_piles,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Grid(Grid::Large),
            ..DesktopProfile::DEFAULT
        },
        family: Family::Fans,
        rules: RuleText {
            summary: "Thirteen columns of four, built up or down in suit.",
            layout: "All 52 cards form thirteen open columns of four.",
            tip: "You can turn a run over by moving it card by card to its neighbour in rank.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["columns of four", "open tableau", "up or down"],
        navigation: Navigation::Piles,
    },
);
