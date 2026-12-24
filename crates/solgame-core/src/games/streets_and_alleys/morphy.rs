use super::chessboard::chessboard;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("morphy", "Morphy", None);

pub fn morphy() -> Arc<GameSpec> {
    let mut spec = Arc::unwrap_or_clone(chessboard());
    spec.rename(IDENTITY);
    let between = &mut spec.rules[0].onto;
    between.suit = SuitRule::Any;
    between.colour = ColourRule::Alternating;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, morphy, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::CastleHomes(10)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Castles,
    rules: RuleText {
        summary: "Chessboard with columns in alternating colours.",
        layout: "Ten fully exposed columns start with six cards in each of the first two and five in each of the others. All four foundations are empty.",
        tip: "A column can turn from down to up at any card. Lay a run so that it comes off in the order the foundations need.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["foundations", "open tableau", "up or down"],
    navigation: Navigation::Piles,
});
