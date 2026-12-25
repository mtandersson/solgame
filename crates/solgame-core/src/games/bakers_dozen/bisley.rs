use crate::games::freecell::table::{Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bisley", "Bisley", None);

pub fn bisley() -> Arc<GameSpec> {
    let mut spec = Table {
        build: SAME_SUIT.step(RankStep::Adjacent),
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
    spec.zones.extend(
        ZoneSpec::row("descending", Foundation, Layout::Pile, 4, (0, 0)).map(|pile| {
            pile.capacity(13)
                .empty_override(EmptyAccepts::Rank(Rank::King))
                .onto_override(SAME_SUIT.step(RankStep::Descending))
        }),
    );
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bisley, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::BakersDozen,
    rules: RuleText {
        summary: "Every suit is built from both ends at once.",
        layout: "Four Aces start the foundations. Four columns hold three open cards each and nine hold four. Four more foundations wait for the Kings.",
        tip: "Free the Kings early. Each one opens a second way home for its suit.",
        objective: "Build every suit up from its Ace and down from its King until they meet.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two way homes", "same suit", "thirteen columns"],
});
