use super::builders::all_dealt;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("xerxes", "Xerxes", None);

pub fn xerxes() -> Arc<GameSpec> {
    let mut spec = all_dealt(
        IDENTITY,
        DealStep::PilesByRank {
            role: ZoneRole::Tableau,
            rank: Rank::Nine,
            homes: Some(Rank::Nine),
        },
        None,
        6,
    );
    spec.left_out = vec![
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
    ];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, xerxes, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "Forty-eight cards, all in sight. Each Nine begins a new column.",
        layout: "The cards from Two to Eight are left out. Each Nine that is dealt goes to a foundation, and the cards after it lie open in the column below. Two Nines in a row leave a column empty.",
        objective: "Build eight foundations up from Nine to King and end each with an Ace. Suits do not matter.",
        moves: &[
            "Only the last card of a column can be played. Nothing is built on the columns.",
            "An empty column takes any one card.",
        ],
        tip: "Suits do not matter, so look which copy of a card frees more before you play it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "short deck", "any suit", "open", "no stock"],
    navigation: Navigation::Piles,
});
