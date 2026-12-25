use crate::games::prelude::*;
const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("black-hole", "Black Hole", None);
pub const BLACK_HOLE: &str = IDENTITY.key;

pub fn black_hole() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new("target", Foundation, Layout::Pile, (0, 0))];
    zones.extend((0..17).map(|fan| {
        ZoneSpec::new(
            format!("fan{}", fan + 1),
            Tableau,
            Layout::FanDown,
            (fan % 9, 1 + fan / 9),
        )
    }));
    let adjacent = Link::ANY.step(RankStep::AdjacentWrap);
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::SpecificCard {
                role: Foundation,
                card: Card {
                    rank: Rank::Ace,
                    suit: Suit::Spades,
                },
                face_up: true,
            },
            DealStep::RoundRobin {
                role: Tableau,
                face_up: true,
            },
        ],
        rules: vec![MoveRule {
            from: Tableau,
            to: Foundation,
            max_run: MaxRun::One,
            run: adjacent,
            onto: adjacent,
            empty: EmptyAccepts::None,
        }],
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, black_hole, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::CentralTarget),
    family: Family::Golf,
    rules: RuleText {
        summary: "Send each fan's exposed card into a single target pile.",
        layout: "The Ace of Spades begins in the middle. Seventeen fans of three open cards surround it.",
        tip: "When two exposed cards have the same rank, consider what each one reveals before choosing.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["adjacent ranks", "wrapping", "all visible", "no stock"],
});
