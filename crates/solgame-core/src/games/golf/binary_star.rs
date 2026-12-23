use std::sync::Arc;

use super::table::{finish, Table, Target};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, ZoneRole};
use crate::{Card, Rank, Suit};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("binary-star", "Binary Star", None);

pub fn binary_star() -> Arc<GameSpec> {
    let mut spec = Table {
        decks: 2,
        columns: 17,
        height: 6,
        target: Target::Piles(2),
        wraps: true,
    }
    .spec(IDENTITY);
    for (i, zone) in (0..).zip(&mut spec.zones) {
        zone.grid = match zone.role {
            ZoneRole::Tableau => ((i - 2) % 9, (i - 2) / 9),
            _ => (i, 0),
        };
    }
    let start = |rank, suit| DealStep::SpecificCard {
        role: ZoneRole::Foundation,
        card: Card { rank, suit },
        face_up: true,
    };
    spec.deal.splice(
        0..0,
        [
            start(Rank::Ace, Suit::Spades),
            start(Rank::King, Suit::Hearts),
        ],
    );
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, binary_star, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Fans(9)),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Black Hole with two decks and two targets.",
        layout: "The Ace of Spades and the King of Hearts start the two foundations. The other 102 cards form 17 fans of six, all open.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Two targets, two chains. Keep them on different ranks, so that more cards fit.",
        objective: "Play all 104 cards to the two foundations.",
        moves: &[
            "Play the top card of a fan on either foundation if it is one rank higher or lower, whatever the suit.",
            "King and Ace are neighbours.",
            "Cards never move between fans, and empty fans stay empty.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "two targets", "wrapping"],
    navigation: Navigation::Piles,
});
