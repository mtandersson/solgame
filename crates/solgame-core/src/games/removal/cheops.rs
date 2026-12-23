use std::sync::Arc;

use super::builders::{add_pyramid, finish, pairing, Supply};
use crate::engine::registry::{
    BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family, Navigation,
    RuleText,
};
use crate::engine::{GameSpec, PairMatch, Redeals};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cheops", "Cheops", None);

pub fn cheops() -> Arc<GameSpec> {
    finish(pairing(
        IDENTITY,
        1,
        PairMatch::Near,
        Supply::Waste {
            draw: 1,
            redeals: Redeals::Limited(0),
            open: true,
        },
        add_pyramid,
    ))
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    cheops,
    CatalogDetails {
        desktop: DesktopProfile::DEFAULT,
        family: Family::Pyramid,
        rules: RuleText {
            summary: "Pair equal ranks or neighbours in a pyramid.",
            layout:
                "Twenty-eight cards form a pyramid of seven rows. The other 24 cards are the stock.",
            tip: "Most cards fit twelve others. Choose the pair that frees more of the pyramid.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["equal or next rank", "single pass", "pyramid"],
        navigation: Navigation::ExposedCards,
    },
);
