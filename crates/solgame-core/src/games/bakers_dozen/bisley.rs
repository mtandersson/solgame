use std::sync::Arc;

use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText,
};
use crate::engine::{
    DealStep, EmptyAccepts, GameSpec, Layout, Link, MaxRun, RankStep, ZoneRole, ZoneSpec,
};
use crate::games::freecell::cell_builders::finish;
use crate::games::freecell::table::{Table, SAME_SUIT};
use crate::Rank;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bisley", "Bisley", None);

pub fn bisley() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = Table {
        build: Link {
            rank: RankStep::Adjacent,
            ..SAME_SUIT
        },
        max_run: MaxRun::One,
        empty: EmptyAccepts::None,
        deal: vec![
            DealStep::RanksToPiles {
                role: Foundation,
                ranks: vec![Rank::Ace; 4],
            },
            DealStep::Heights {
                role: Tableau,
                heights: [[3; 4].as_slice(), &[4; 9]].concat(),
                face_up_tail: 4,
            },
        ],
        ..Table::new(1, 13, 0)
    }
    .spec(IDENTITY);
    // The Aces are dealt as they come, so no home has a suit of its own.
    for zone in &mut spec.zones {
        zone.fixed_suit = None;
    }
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("descending{}", i + 1),
            Foundation,
            Layout::Pile,
            (i, 0),
        )
        .capacity(13)
        .empty_override(EmptyAccepts::Rank(Rank::King))
        .onto_override(Link {
            rank: RankStep::Descending,
            ..SAME_SUIT
        })
    }));
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bisley, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Every suit is built from both ends at once.",
        layout: "Four Aces start the foundations. Four columns hold three open cards each and nine hold four. Four more foundations wait for the Kings.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Free the Kings early. Each one opens a second way home for its suit.",
        objective: "Build every suit up from its Ace and down from its King until they meet.",
        moves: &[
            "Build columns up or down one rank at a time in the same suit.",
            "Move single cards only, never a run.",
            "Empty columns are not filled.",
            "A King that comes free starts a foundation of its own, built down in suit. The two foundations of a suit meet at any rank.",
            "Cards stay on the foundations once played there.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["two way homes", "same suit", "thirteen columns"],
    navigation: Navigation::Piles,
});
