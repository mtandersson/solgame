use super::builders::build;
use crate::freecell::Profile;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("forecell", "ForeCell", None);
pub const FORECELL: &str = IDENTITY.key;

pub fn forecell() -> Arc<GameSpec> {
    build(Profile::Classic, IDENTITY)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    forecell,
    CatalogDetails {
        desktop: DesktopProfile {
            board: BoardProfile::Columns(Strip::Cells),
            ..DesktopProfile::DEFAULT
        },
        family: Family::FreeCell,
        rules: RuleText {
            summary: "Build four foundations with all four holding cells occupied at the start.",
            layout: "Eight columns hold six open cards each, and every cell starts with one card.",
            tip: "Free a cell early to make moving ordered runs possible.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &[
            "filled cells",
            "king vacancies",
            "alternating colors",
            "no stock",
        ],
        navigation: Navigation::Piles,
    },
);
