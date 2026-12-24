use super::robert::robert;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("uintah", "Uintah", None);

pub fn uintah() -> Arc<GameSpec> {
    use ZoneRole::Foundation;
    let mut game = robert();
    let spec = Arc::make_mut(&mut game);
    spec.rename(IDENTITY);
    if let Some(stock) = &mut spec.stock {
        *stock = StockPolicy {
            draw: 3,
            redeals: Redeals::Unlimited,
        };
    }
    spec.zones.retain(|zone| zone.role != Foundation);
    spec.zones.extend((0..4).map(|i| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            Foundation,
            Layout::Pile,
            (3 + i, 0),
        )
    }));
    spec.deal[0] = DealStep::FirstOfEachSuit { role: Foundation };
    for rule in &mut spec.rules {
        rule.onto.colour = ColourRule::Same;
    }
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, uintah, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Golf,
    rules: RuleText {
        summary: "Four foundations up and down in one colour, with three cards at a time.",
        layout: "A random card of each suit starts one of the four foundations. The other 48 cards are the stock.",
        objective: "Bring all cards onto the four foundations. Two are red and two are black.",
        moves: &[
            "The top card of the waste goes on a foundation of its colour if it is one rank higher or lower. King and Ace are neighbours.",
            "Cards stay on the foundations.",
        ],
        tip: "Two foundations share a colour. Keep them on ranks far from each other, so that more cards fit.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["four foundations", "draw three", "same colour"],
    navigation: Navigation::Piles,
});
