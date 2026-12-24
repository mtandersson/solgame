use crate::games::klondike::table::{homes_from, with_reserves, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("dutchess", "Dutchess", None);

pub fn dutchess() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..Link::DOWN_ALTERNATING
    };
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(1),
    };
    let mut spec = Table {
        opening: vec![DealStep::OneEach {
            role: ZoneRole::Tableau,
            face_up: true,
        }],
        onto: down,
        run: down,
        max_run: MaxRun::OneOrWholeRun,
        empty: EmptyAccepts::AnyAfter(ZoneRole::Reserve),
        ..Table::new(1, 4, feed)
    }
    .spec(IDENTITY);
    with_reserves(&mut spec, 4, 3);
    for zone in &mut spec.zones {
        if zone.role == ZoneRole::Tableau {
            zone.grid.0 += 5;
        }
    }
    // The player chooses the first card.
    homes_from(&mut spec, EmptyAccepts::SharedFoundationBase);
    for rule in &mut spec.rules {
        if (rule.from, rule.to) == (ZoneRole::Reserve, ZoneRole::Tableau) {
            rule.empty = EmptyAccepts::Any;
        }
    }
    spec.opens_from = Some(ZoneRole::Reserve);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, dutchess, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Canfield with four open reserves, where you choose the rank that starts the foundations.",
        layout: "Four reserves hold three open cards each and four columns start with one open card. The other 36 cards are the stock.",
        moves: &[
            "Start by moving the top card of a reserve to a foundation. Its rank starts all four foundations, and nothing else can be done before that.",
            "Build the foundations up in suit. An Ace goes on a King.",
            "Build the columns down in alternating colours. A King goes on an Ace. Move the last card of a column or the whole column.",
            "Fill an empty column from a reserve. Once the reserves are empty, any card that can move may go there.",
            "The top card of each reserve and of the waste can be played. Nothing can be put on a reserve.",
        ],
        tip: "Choose a first card whose rank and next ranks lie free, not just the one that opens the best reserve.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["chosen base rank", "four reserves", "one redeal"],
    navigation: Navigation::Piles,
})
.also_called(&["Glenwood"]);
