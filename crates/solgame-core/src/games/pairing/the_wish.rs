use std::sync::Arc;

use super::top_pairs::{top_pairs, Supply};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameSpec, SHORT_DECK};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("the-wish", "The Wish", None);

pub fn the_wish() -> Arc<GameSpec> {
    let mut game = top_pairs(IDENTITY, &[4; 8], 4, Supply::None);
    let spec = Arc::make_mut(&mut game);
    spec.left_out = SHORT_DECK.to_vec();
    spec.validate().expect("built-in The Wish rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, the_wish, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::PairingColumns { columns: 8, refill: false }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Clear eight short columns by removing equal ranks in pairs.",
        layout: "The deck has no Twos to Sixes. All 32 cards lie open in eight columns of four.",
        tip: "Make a wish before the first move. Three cards of a rank on top leave you a choice: take the two that uncover what you need.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["short deck", "equal-rank pairs", "all cards open"],
    navigation: Navigation::Piles,
});
