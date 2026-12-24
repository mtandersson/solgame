use super::builders::{link, one, stock_game};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dimensions", "Dimensions", None);

pub fn dimensions() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Waste};
    let mut spec = stock_game(IDENTITY, 1, 0);
    spec.zones.extend((0..3).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            Foundation,
            Layout::Pile,
            (3 + i, 0),
        )
        .capacity(52)
    }));
    spec.deal = vec![
        DealStep::OneEach {
            role: Waste,
            face_up: true,
        },
        DealStep::REST,
    ];
    let onto = link(RankStep::SameRankOrSuit, SuitRule::Any);
    spec.rules = vec![one(Waste, Foundation, onto)];
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dimensions, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Three piles that take any card of the same rank or suit.",
        layout: "One open card lies on the waste and the other 51 are the stock. Three foundations start empty.",
        objective: "Bring all cards onto the three foundations. Any card starts one, and each next card has the same rank or the same suit as the one before.",
        tip: "Keep three different suits on top. A card that fits nowhere can wait on the waste, but every card on it has to go first.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["three foundations", "rank or suit", "one pass"],
    navigation: Navigation::Piles,
});
