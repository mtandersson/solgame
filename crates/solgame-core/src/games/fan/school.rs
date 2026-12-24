use super::same_rank::same_rank;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("school", "School", None);

pub fn school() -> Arc<GameSpec> {
    let deal = vec![
        DealStep::RankToSuitPiles {
            role: ZoneRole::Foundation,
            rank: Rank::Ace,
        },
        DealStep::ShuffledFans {
            batch: 3,
            redeals: 2,
            one_buried_draw: false,
        },
    ];
    let mut spec = same_rank(IDENTITY, 16, 2, None, EmptyAccepts::None, deal);
    // The place of the redeal button.
    spec.zones.push(ZoneSpec::stock((0, 0)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, school, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Fans,
    rules: RuleText {
        summary: "Trefoil with fans that take cards of the same rank.",
        layout: "The four Aces start the foundations. The other cards are dealt into sixteen open fans of three.",
        stock: "No cards are drawn. Twice in the game, whenever you like, use Redeal (D) to shuffle the cards in the fans and deal them again in threes.",
        tip: "Any card can go on another of its rank, so dig as deep as you can before you redeal.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "same rank", "two redeals"],
    navigation: Navigation::Piles,
});
