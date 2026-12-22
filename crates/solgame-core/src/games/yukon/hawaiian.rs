use std::sync::Arc;

use super::builders::{checked, opening, single_card_feed, wide_yukon};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Navigation, RuleText, Strip,
};
use crate::engine::{DealStep, EmptyAccepts, GameSpec, Layout, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("hawaiian", "Hawaiian", None);
pub const HAWAIIAN: &str = IDENTITY.key;

pub fn hawaiian() -> Arc<GameSpec> {
    let mut spec = wide_yukon(IDENTITY);
    spec.zones.push(ZoneSpec::new(
        "reserve",
        ZoneRole::Reserve,
        Layout::Pile,
        (0, 0),
    ));
    spec.deal = vec![
        DealStep::BatchEach {
            role: ZoneRole::Reserve,
            count: 54,
            face_up: true,
        },
        opening([(5, 5); 10]),
    ];
    spec.flip_exposed = false;
    spec.rules
        .iter_mut()
        .filter(|rule| rule.to == ZoneRole::Tableau)
        .for_each(|rule| rule.empty = EmptyAccepts::Any);
    let feed = single_card_feed(&spec, ZoneRole::Reserve, EmptyAccepts::Any);
    spec.rules.extend(feed);
    checked(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, hawaiian, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Columns(Strip::TenReserve),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Work through an open reserve while building ten columns from two decks.",
        layout: "Ten columns receive five open cards each. A single open reserve holds the other 54 cards, with eight empty foundations.",
        stock: "There is no stock or redeal. Play the reserve's top card rather than drawing from it.",
        tip: "An open column is a useful parking place for the next reserve card.",
        objective: "Move all 104 cards home in eight suited Ace-to-King piles, two per suit.",
        moves: &[
            "Carry any face-up tail onto a card one rank higher of the opposite colour, even when the tail is out of order.",
            "Any tail or reserve top card can fill an empty column. Nothing can be placed back in the reserve.",
            "Only one exposed top card travels to a foundation. Home cards stay there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["Yukon", "two decks", "reserve"],
    navigation: Navigation::Piles,
});
