use crate::games::klondike::table::{equal, homes_from, Feed, Table, ANY_SUIT};
use crate::games::prelude::*;
use ZoneRole::Foundation;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("glacier", "Glacier", None);

pub fn glacier() -> Arc<GameSpec> {
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..ANY_SUIT
    };
    let mut spec = Table {
        opening: equal(12, 1, 1),
        onto: down,
        run: down,
        empty: EmptyAccepts::Any,
        ..Table::new(
            2,
            12,
            Feed::Waste {
                draw: 2,
                redeals: Redeals::Limited(0),
            },
        )
    }
    .spec(IDENTITY);
    let mut homes = 0;
    spec.zones.retain(|zone| {
        homes += usize::from(zone.role == Foundation);
        zone.role != Foundation || homes <= 4
    });
    for (home, suit) in spec.zones_of(Foundation).into_iter().zip(Suit::ALL) {
        let home = &mut spec.zones[home.index()];
        home.fixed_suit = Some(suit);
        home.capacity = Some(26);
        home.grid.0 += 2;
    }
    homes_from(&mut spec, EmptyAccepts::Rank(Rank::Ace));
    for waste in spec.zones_of(ZoneRole::Waste) {
        spec.zones[waste.index()].capacity = Some(2);
    }
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, glacier, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::ShortPiles,
    rules: RuleText {
        summary: "The stock comes in pairs, and both cards must be played before the next pair.",
        layout: "Twelve columns hold one open card each. The other 92 cards are the stock.",
        objective: "Build four foundations, one for each suit, twice up from Ace to King. The second Ace goes on the first King.",
        stock: "Turn up two cards. Both have to be played before the next two can be turned up. There is no redeal.",
        tip: "Count two moves ahead: the card below must fit somewhere too. An empty column always takes one of them.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "any suit", "pairs from the stock", "long foundations"],
    navigation: Navigation::Piles,
});
