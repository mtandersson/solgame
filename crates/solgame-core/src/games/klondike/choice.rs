use super::table::{equal, Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("choice", "Choice", None);

pub fn choice() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: equal(12, 8, 8),
        empty: EmptyAccepts::Any,
        ..Table::new(3, 12, Feed::Nothing)
    }
    .spec(IDENTITY);
    spec.left_out = Rank::ALL[..5].to_vec();
    // One foundation for each rank from Six to King, with three cards of every suit.
    let columns = spec.zones.split_off(12);
    spec.zones.truncate(8);
    spec.zones.extend(columns);
    let homes = spec.zones.iter_mut().zip(&Rank::ALL[5..]);
    for (home, &rank) in homes {
        home.capacity = Some(12);
        home.empty_override = Some(EmptyAccepts::Rank(rank));
    }
    for rule in &mut spec.rules {
        if rule.to == Foundation {
            rule.onto = Link::ANY.step(RankStep::Equal);
        }
    }
    spec.home_order = Some(HomeOrder::SuitsAlike);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, choice, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Large),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Each foundation takes one rank, and all get the suits in the same order.",
        layout: "Three decks without Aces to Fives lie open in twelve columns of eight cards.",
        objective: "Bring the twelve cards of each rank from Six to King to a foundation of their own. The suits have to come in the same order on all eight.",
        stock: "There is no stock. All cards are on the table.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together, and any card or run can fill an empty column.",
            "The first foundation to get its first, second or third card decides the suit of that card for all the others, and so on.",
        ],
        tip: "The first cards you play home bind all eight foundations. See which suit is free in most ranks.",
    },
    difficulty: Difficulty::Hard,
    tags: &["three decks", "short deck", "equal ranks", "open information"],
});
