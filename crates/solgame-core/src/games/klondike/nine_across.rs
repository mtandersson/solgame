use super::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("nine-across", "Nine Across", None);

pub fn nine_across() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..Link::DOWN_ALTERNATING
    };
    let mut spec = Table {
        onto: down,
        run: down,
        empty: EmptyAccepts::BelowFoundationBase,
        takeback: true,
        ..Table::new(
            1,
            9,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Unlimited,
            },
        )
    }
    .spec(IDENTITY);
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto.rank = RankStep::AscendingWrap;
            rule.empty = EmptyAccepts::SharedFoundationBase;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, nine_across, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "You choose the rank that starts the foundations.",
        layout: "Nine columns hold one to nine cards, each with only its last card open. The other seven cards are the stock.",
        tip: "Before you send the first card home, see which rank lies open more than once.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Easy,
    tags: &["nine columns", "your choice of rank", "alternating colours"],
    navigation: Navigation::Piles,
});
