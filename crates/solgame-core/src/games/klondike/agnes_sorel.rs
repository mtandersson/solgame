use std::sync::Arc;

use super::builders::validated;
use super::table::{Feed, Table, SAME_COLOUR, SAME_SUIT};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Link, RankStep, ZoneRole};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("agnes-sorel", "Agnes Sorel", None);
pub const AGNES_SOREL: &str = IDENTITY.key;

pub fn agnes_sorel() -> Arc<GameSpec> {
    let table = Table {
        opening: vec![
            DealStep::FirstCardToSuitPile {
                role: ZoneRole::Foundation,
            },
            DealStep::OpenStaircase(ZoneRole::Tableau),
        ],
        onto: Link {
            rank: RankStep::DescendingWrap,
            ..SAME_COLOUR
        },
        run: Link {
            rank: RankStep::DescendingWrap,
            ..SAME_SUIT
        },
        empty: EmptyAccepts::Any,
        ..Table::new(1, 7, Feed::Rows)
    };
    let mut spec = table.spec(IDENTITY);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = EmptyAccepts::InitialFoundationBase;
        }
    }
    validated(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, agnes_sorel, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Columns(Strip::SevenSuited), ..DesktopProfile::DEFAULT },
    family: Family::Klondike,
    rules: RuleText {
        summary: "The first card sets the starting rank, and columns pack red on red and black on black.",
        layout: "One card starts its foundation and sets the starting rank for all four. Seven columns hold one to seven open cards, and the other 23 cards are the stock.",
        stock: "Deal one open card onto every column, vacant ones too: three full rows and a last row of two. No redeal.",
        tip: "Hold on to a gap until just before you deal. A few wins are all you should expect.",
        objective: "Build four suited foundations up from the dealt rank, going from King to Ace, until each holds 13 cards.",
        moves: &[
            "Build down one rank at a time on a card of the same colour. A King goes on an Ace.",
            "Move several cards together only if they are an ordered run of one suit.",
            "An empty column takes any single card or movable run.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Hard,
    tags: &["dealt base rank", "same colour", "stock rows"],
    navigation: Navigation::Piles,
});
