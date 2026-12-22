use std::{num::NonZeroU8, sync::Arc};

use super::cell_builders::{cell, common, finish, routes, ANY};
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::*;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("footling", "Footling", None);
pub const FOOTLING: &str = IDENTITY.key;

pub fn footling() -> Arc<GameSpec> {
    let mut spec = common(IDENTITY, 1, 8);
    spec.zones.extend((0..4).map(|i| cell(i, false)));
    spec.zones.push(
        ZoneSpec::new("foundation", ZoneRole::Foundation, Layout::Pile, (5, 0))
            .capacity(52)
            .rank_groups(NonZeroU8::new(4).unwrap()),
    );
    spec.deal = vec![DealStep::RoundRobin {
        role: ZoneRole::Tableau,
        face_up: true,
    }];
    spec.rules = routes(EmptyAccepts::Any, false, ANY, EmptyAccepts::Rank(Rank::Ace));
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, footling, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Send all four cards of a rank home before advancing to the next rank.",
        layout: "Eight open columns receive seven or six cards each. Four cells and one home begin empty.",
        stock: "There is no stock or redeal.",
        tip: "Free the missing card of the current rank before you send home a higher one.",
        objective: "Move all 52 cards into one home, four of each rank from Ace through King.",
        moves: &[
            "Build down in alternating colours; any correctly ordered tail may fill a gap.",
            "A cell holds one card, and only a top card can go home.",
            "Suit does not matter at home. The current rank remains required until all four copies arrive.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["four of each rank", "one foundation", "four cells"],
    navigation: Navigation::Piles,
});
