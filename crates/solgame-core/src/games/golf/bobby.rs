use super::robert::robert;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bobby", "Bobby", None);

pub fn bobby() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    let mut game = robert();
    let spec = Arc::make_mut(&mut game);
    spec.rename(IDENTITY);
    spec.zones
        .push(ZoneSpec::new("second", Foundation, Layout::Pile, (3, 0)));
    spec.deal[0] = DealStep::Heights {
        role: Foundation,
        heights: vec![1, 0],
        face_up_tail: 1,
    };
    for rule in &mut spec.rules {
        rule.empty = EmptyAccepts::Any;
    }
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bobby, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Robert with a second foundation that you start yourself.",
        layout: "One random card starts the first foundation. The second one is empty, and the other 51 cards are the stock.",
        tip: "Do not start the second foundation with the first card that comes. Wait for a rank far from the first foundation.",
        moves: &[
            "Play the top card of the waste on either foundation if it is one rank higher or lower, whatever the suit. King and Ace are neighbours.",
            "Any card can start the second foundation.",
        ],
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two foundations", "two redeals", "no tableau"],
    navigation: Navigation::Piles,
});
