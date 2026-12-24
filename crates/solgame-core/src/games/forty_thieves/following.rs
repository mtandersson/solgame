use crate::games::klondike::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("following", "Following", None);

/// The columns go down and the foundations up, both from suit to suit in turn.
const DOWN: Link = Link {
    rank: RankStep::Descending,
    suit: SuitRule::Next,
    ..Link::ANY
};

pub fn following() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(6, 1, 1),
        onto: DOWN,
        run: DOWN,
        empty: EmptyAccepts::Any,
        ..Table::new(
            1,
            6,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(1),
            },
        )
    }
    .spec(IDENTITY);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Foundation {
            zone.fixed_suit = None;
        }
    }
    for rule in &mut spec.rules {
        if rule.to == ZoneRole::Foundation {
            rule.onto = Link {
                rank: RankStep::Ascending,
                ..DOWN
            };
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, following, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Hearts, clubs, diamonds, spades: the suits follow each other everywhere.",
        layout: "Six columns start with one open card each. The other 46 cards are the stock.",
        tip: "Only one card in the deck fits on any other. Look for it before you bury it in the waste.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["suits in order", "six columns", "one redeal"],
    navigation: Navigation::Piles,
});
