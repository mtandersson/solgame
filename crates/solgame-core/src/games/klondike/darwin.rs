use crate::games::klondike::table::{equal, Feed, Table, SAME_SUIT};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("darwin", "Darwin", None);

pub fn darwin() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(10, 8, 8),
        onto: SAME_SUIT,
        empty: EmptyAccepts::RankUntil(Rank::King, ZoneRole::Stock),
        takeback: true,
        ..Table::new(
            3,
            10,
            Feed::Waste {
                draw: 1,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    for rule in &mut spec.rules {
        if (rule.from, rule.to) == (ZoneRole::Tableau, ZoneRole::Tableau) {
            rule.run = Link::ANY;
            rule.max_run = MaxRun::Unlimited;
        }
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, darwin, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Yukon,
    rules: RuleText {
        summary: "Australian Patience with three decks.",
        layout: "Ten columns hold eight open cards each. The other 76 cards are the stock.",
        tip: "Any open card can move with everything on it. Bring out the Aces early, because the waste comes only once.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "unordered groups", "same suit", "one pass"],
    navigation: Navigation::Piles,
});
