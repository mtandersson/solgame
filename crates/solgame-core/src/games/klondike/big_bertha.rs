use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, ALTERNATE,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, RankStep, ZoneRole, ZoneSpec,
};
use crate::games::freecell::cell_builders::{finish, ANY};
use crate::games::freecell::table::Table;
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("big-bertha", "Big Bertha", None);

pub fn big_bertha() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Tableau};
    let mut spec = Table {
        reserves: 14,
        max_run: MaxRun::Unlimited,
        deal: vec![
            DealStep::Heights {
                role: Tableau,
                heights: vec![6; 15],
                face_up_tail: 9,
            },
            DealStep::OneEach {
                role: Reserve,
                face_up: true,
            },
        ],
        ..Table::new(2, 15, 0)
    }
    .spec(IDENTITY);
    for home in spec.zones.iter_mut().filter(|zone| zone.role == Foundation) {
        home.capacity = Some(12);
    }
    // All eight Kings go to a home of their own.
    let kings = ZoneSpec::new("kings", Foundation, Layout::Pile, (15, 0))
        .capacity(8)
        .empty_override(EmptyAccepts::Rank(Rank::King))
        .onto_override(Link {
            rank: RankStep::Equal,
            ..ANY
        });
    spec.zones.push(kings);
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, big_bertha, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "King Albert with two decks and a separate home for the Kings.",
        layout: "Fifteen columns hold six open cards each. The other 14 cards form the open reserve.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Send every King home as soon as it is free. Nothing else needs it.",
        objective: "Build eight suited foundations from Ace through Queen, and gather the eight Kings on the ninth.",
        moves: &[
            ALTERNATE,
            "Move an ordered run of alternating colours as one.",
            "An empty column takes any single card or run.",
            "Reserve cards go to a column or home. Nothing is placed in the reserve.",
            "The last foundation takes the Kings, in any order. Cards stay on the foundations.",
        ],
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "open reserve", "home for kings"],
    navigation: Navigation::Piles,
});
