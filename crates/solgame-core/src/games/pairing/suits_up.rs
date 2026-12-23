use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameId, GameSpec, PairMatch, SingleRemoval};
use crate::games::removal::aces_up::aces_up;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("suits-up", "Suits Up", None);

pub fn suits_up() -> Arc<GameSpec> {
    let mut game = aces_up();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.rules.clear();
    let pair = spec.pair.as_mut().expect("Aces Up removes cards");
    pair.matching = PairMatch::SameSuit;
    pair.single = SingleRemoval::Never;
    spec.validate().expect("built-in Suits Up rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, suits_up, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::FourDiscard), ..DesktopProfile::DEFAULT },
    family: Family::Pairs,
    rules: RuleText {
        summary: "Remove pairs of the same suit until only four cards are left.",
        layout: "Four open cards start the columns. The other 48 are the stock.",
        tip: "When three top cards share a suit, take the two that uncover the most useful cards.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["same suit", "pairs", "stock rows"],
    navigation: Navigation::Piles,
});
