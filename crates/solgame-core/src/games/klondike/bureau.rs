use std::sync::Arc;

use super::builders::validated;
use super::table::{Feed, Table, ALTERNATING};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, Redeals, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bureau", "Bureau", None);

pub fn bureau() -> Arc<GameSpec> {
    let twice = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(1),
    };
    let row = |face_up| DealStep::OneEach {
        role: ZoneRole::Tableau,
        face_up,
    };
    let mut spec = Table {
        opening: vec![row(false), row(true), row(false), row(true)],
        empty: EmptyAccepts::None,
        ..Table::new(2, 13, twice)
    }
    .spec(IDENTITY);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto = Link {
                rank: RankStep::Ascending,
                ..ALTERNATING
            };
        }
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bureau, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::Large), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Two decks whose foundations also alternate in colour, and no gap is ever filled.",
        layout: "Thirteen columns hold four cards each; the first and third are face down, the second and fourth open. The other 52 cards form the stock.",
        stock: "Turn one card at a time onto the waste. The waste can be turned over once.",
        tip: "Any red Two goes on any black Ace, so a card nearly always has more than one way home. Clearing a column gains no space, only its cards.",
        objective: "Build eight foundations from Ace to King in alternating colours.",
        moves: &[
            "Build columns down one rank at a time in alternating colours.",
            "Move any ordered run from one column to another.",
            "Empty columns stay empty.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating foundations", "draw one", "one redeal"],
    navigation: Navigation::Piles,
});
