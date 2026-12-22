use std::sync::Arc;

use super::builders::alternating_ten_columns;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{GameSpec, MaxRun, ZoneRole};
use crate::Suit;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("westcliff", "Westcliff", None);
pub const WESTCLIFF: &str = IDENTITY.key;

pub fn westcliff() -> Arc<GameSpec> {
    let mut game = alternating_ten_columns(IDENTITY, MaxRun::Unlimited, 3);
    let spec = Arc::make_mut(&mut game);
    spec.decks = 1;
    spec.zones
        .retain(|zone| zone.role != ZoneRole::Foundation || zone.grid.0 < 6);
    for (zone, suit) in spec
        .zones
        .iter_mut()
        .filter(|z| z.role == ZoneRole::Foundation)
        .zip(Suit::ALL)
    {
        zone.fixed_suit = Some(suit);
    }
    spec.validate().expect("built-in Westcliff rules are valid");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, westcliff, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TenSuited),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Build four suited foundations from ten short columns that accept any run in a gap.",
        layout: "Each column begins with two hidden cards and one open card. Turn a hidden card up as soon as its cover moves.",
        stock: "Draw one of the twenty-two stock cards to waste at a time. There is only one pass.",
        tip: "Save a gap for a move that uncovers a buried card or frees several cards at once.",
        objective: "Move all 52 cards to the four suited Ace-to-King foundations.",
        moves: &[
            "Build columns down one rank in alternating colors.",
            "Move any ordered exposed sequence, or use one card from the waste.",
            "A vacant column accepts any single or legal run, not only Kings.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["ten columns", "alternating colors", "draw one", "no redeal"],
    navigation: Navigation::Piles,
});
