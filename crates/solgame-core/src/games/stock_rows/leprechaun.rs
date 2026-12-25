use crate::games::klondike::table::{equal, play_from_reserves, Feed, Table};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("leprechaun", "Leprechaun", None);

pub fn leprechaun() -> Arc<GameSpec> {
    let mut spec = Table {
        empty: EmptyAccepts::Any,
        opening: equal(8, 3, 1),
        takeback: true,
        ..Table::new(2, 8, Feed::Rows)
    }
    .spec(IDENTITY);
    let homes = spec.zones_of(Foundation);
    for (i, home) in homes.into_iter().enumerate() {
        spec.zones[home.index()].fixed_suit = Some(Suit::ALL[i / 2]);
        let name = format!("reserve{}", i + 1);
        let mut pot = ZoneSpec::new(name, Reserve, Layout::Pile, (i as u8, 2));
        pot.sleeps_until = Some(home);
        spec.zones.push(pot);
    }
    spec.deal.insert(
        0,
        DealStep::BatchEach {
            role: Reserve,
            count: 4,
            face_up: false,
        },
    );
    play_from_reserves(&mut spec);
    lay_out(&mut spec, Foundation, row(8, (1., 0.)));
    lay_out(&mut spec, Reserve, row(8, (1., 1.)));
    lay_out(&mut spec, Tableau, row(8, (1., 2.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, leprechaun, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Gypsy with eight hidden pots, one for each foundation.",
        layout: "Eight reserves hold four hidden cards each. Eight columns hold two hidden cards and one open card. The other 48 cards are the stock.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Any card or run can fill an empty column.",
            "Each reserve belongs to the foundation with the same number. Once an Ace lies there, the top card of the reserve turns up and can be played, and so does the next one after it. Nothing is put on a reserve.",
            "The top card of a foundation can go back to a column where it fits.",
            "A hidden card in a column turns up as soon as nothing lies on it.",
        ],
        tip: "Every Ace opens a pot of four cards. Look for the Aces before anything else.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "reserves", "hidden cards", "stock rows"],
    navigation: Navigation::Piles,
});
