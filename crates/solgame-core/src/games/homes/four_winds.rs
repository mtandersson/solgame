use crate::games::klondike::table::{homes_first, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("four-winds", "Four Winds", None);

pub fn four_winds() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Reserve, Waste};
    let single = DealStep::OneEach {
        role: Reserve,
        face_up: true,
    };
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(1),
    };
    let table = Table {
        opening: homes_first(Rank::Ace, 1, vec![single]),
        ..Table::new(1, 0, feed)
    };
    let mut spec = table.spec(IDENTITY);
    spec.rules
        .retain(|rule| (rule.from, rule.to) == (Waste, Foundation));
    let home = spec.rules[0];
    spec.rules.push(MoveRule {
        from: Reserve,
        ..home
    });
    spec.rules.extend([Waste, Reserve].map(|from| MoveRule {
        from,
        to: Reserve,
        max_run: MaxRun::One,
        run: home.run,
        onto: Link {
            rank: RankStep::Never,
            ..home.onto
        },
        empty: EmptyAccepts::Any,
    }));
    // One suit in each corner of the table, with the stock in the middle.
    let corner = |suit: u8| (suit % 2 * 5, suit / 2 * 2);
    for (home, suit) in spec.zones_of(Foundation).into_iter().zip(0..) {
        let (x, y) = corner(suit);
        spec.zones[home.index()].grid = (x + suit % 2 * 4, y);
    }
    spec.zones.extend((0..16).map(|i| {
        let (suit, place) = (i / 4, i % 4);
        let (x, y) = corner(suit);
        let name = format!("reserve{}", i + 1);
        ZoneSpec::new(name, Reserve, Layout::Pile, (x + 1 - suit % 2 + place, y))
            .capacity(1)
            .fixed_suit(Suit::ALL[usize::from(suit)])
    }));
    for (zone, x) in spec.zones.iter_mut().take(2).zip([4, 5]) {
        zone.grid = (x, 1);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, four_winds, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Each suit has four places beside its foundation for cards that must wait.",
        layout: "The Aces start the foundations. Four places beside each of them get one open card each, whatever its suit. The other 32 cards are the stock.",
        moves: &[
            "The top card of the waste and any card beside a foundation can go to the foundation of its suit.",
            "An empty place takes only a card of the suit of its own foundation, from the waste or from another place.",
        ],
        tip: "Low cards first: a high card in one of the four places can block it for the rest of the game.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["four corners", "one redeal", "waiting places"],
    navigation: Navigation::Piles,
});
