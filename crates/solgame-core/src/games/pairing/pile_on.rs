use super::fours::same_rank;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pile-on", "PileOn", None);

pub fn pile_on() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = GameSpec::named(IDENTITY);
    spec.zones = (0..15)
        .map(|i| {
            ZoneSpec::new(
                format!("tableau{}", i + 1),
                Tableau,
                Layout::FanDown,
                (i % 8, i / 8 * 2),
            )
            .capacity(4)
        })
        .collect();
    spec.deal = vec![DealStep::Heights {
        role: Tableau,
        heights: [vec![4; 13], vec![0; 2]].concat(),
        face_up_tail: 4,
    }];
    spec.rules = vec![same_rank(Tableau, MaxRun::Unlimited, EmptyAccepts::Any)];
    spec.win = WinRule::FoursInColumns;
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pile_on, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 200 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Other,
    rules: RuleText {
        summary: "Sort the deck so that every pile holds the four cards of one rank.",
        layout: "Thirteen piles of four open cards and two empty places.",
        objective: "Bring the four cards of each rank together in a pile of their own. Two places are empty in the end.",
        moves: &[
            "Put a card on another of the same rank, wherever it lies on top. Cards of one rank that lie together move together.",
            "A pile holds four cards at most.",
            "An empty place takes any card, or several of the same rank.",
        ],
        tip: "Keep one place empty as long as you can. Three cards of a rank on top of a stranger block that pile until the fourth is free.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["same rank", "all cards open", "sorting"],
    navigation: Navigation::Piles,
});
