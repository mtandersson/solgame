use crate::games::klondike::table::{with_reserves, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("bastille-day", "Bastille Day", None);

pub fn bastille_day() -> Arc<GameSpec> {
    use ZoneRole::{Reserve, Tableau};
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(0),
    };
    let mut spec = Table {
        opening: vec![DealStep::Heights {
            role: Tableau,
            heights: vec![4; 8],
            face_up_tail: 1,
        }],
        empty: EmptyAccepts::Any,
        ..Table::new(2, 8, feed)
    }
    .spec(IDENTITY);
    with_reserves(&mut spec, 1, 9);
    let reserve = spec.zones_of(Reserve)[0];
    let mut bastille = ZoneSpec::new("bastille", Reserve, Layout::Pile, (2, 0))
        .capacity(12)
        .empty_override(EmptyAccepts::None)
        .onto_override(Link {
            rank: RankStep::Never,
            ..Link::ANY
        })
        .blocked_by(vec![reserve]);
    bastille.stays_open = true;
    spec.zones.push(bastille);
    spec.rules.push(MoveRule {
        from: Reserve,
        to: Reserve,
        max_run: MaxRun::One,
        run: Link::ANY,
        onto: Link::ANY,
        empty: EmptyAccepts::Any,
    });
    // The Bastille gets its cards from a step of its own.
    spec.deal[0] = DealStep::Heights {
        role: Reserve,
        heights: vec![9, 0],
        face_up_tail: 9,
    };
    let kings = DealStep::RankOverOthers {
        role: Reserve,
        rank: Rank::King,
        others: 4,
    };
    spec.deal.insert(0, kings);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, bastille_day, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Large),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "All Kings sit in the Bastille until you have cleared the reserve.",
        layout: "The Bastille holds four hidden cards under all eight Kings. Nine open cards form the reserve. Eight columns hold four cards each, with only the last one open. The other 51 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours. Runs move together, and an empty column takes any card or run.",
            "The top card of the reserve can go to a column or a foundation.",
            "The Bastille opens when the reserve is empty and stays open after that. Its top card can be played, or put on the reserve to get at the card below it.",
            "No other card goes to the reserve.",
        ],
        tip: "Clear the reserve early. An Ace or a Two may lie under the Kings.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "hidden cards", "no redeal"],
    navigation: Navigation::Piles,
});
