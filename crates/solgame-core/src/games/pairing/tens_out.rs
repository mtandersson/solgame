use std::sync::Arc;

use super::fourteen_out::fourteen_out;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameId, GameSpec, PairMatch};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("tens-out", "Tens Out", None);

pub fn tens_out() -> Arc<GameSpec> {
    let mut game = fourteen_out();
    let spec = Arc::make_mut(&mut game);
    spec.id = GameId::new(IDENTITY.key);
    spec.title = IDENTITY.title.into();
    spec.pair.as_mut().expect("pairs of fourteen").matching = PairMatch::SumOrHighPair {
        sum: 10,
        from: Rank::Ten,
    };
    spec.validate().expect("built-in Tens Out rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, tens_out, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::TwelveDiscard), ..DesktopProfile::DEFAULT },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Clear an open deck in pairs that add up to ten, or in equal high cards.",
        layout: "Twelve open piles hold the whole deck. The four leftmost piles have five cards each and the others four.",
        tip: "Tens and court cards only leave with a twin. See first how deep the four cards of each of those ranks lie.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["pairs", "sum 10", "no stock", "all visible"],
    navigation: Navigation::Piles,
});
