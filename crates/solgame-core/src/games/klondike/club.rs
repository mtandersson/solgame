use super::table::{Feed, Table};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("club", "Club", None);

pub fn club() -> Arc<GameSpec> {
    let cards = |face_up| DealStep::OneEach {
        role: Tableau,
        face_up,
    };
    let feed = Feed::Waste {
        draw: 1,
        redeals: Redeals::Limited(0),
    };
    let mut spec = Table {
        opening: vec![cards(false), cards(true), cards(true)],
        max_run: MaxRun::One,
        empty: EmptyAccepts::Any,
        ..Table::new(2, 11, feed)
    }
    .spec(IDENTITY);
    let columns = spec.zones_of(Tableau);
    let (members, others) = columns.split_at(3);
    for other in others {
        spec.zones[other.index()].closed_to = Some(ClosedTo {
            piles: members.to_vec(),
            until: ClosedUntil::Never,
        });
    }
    lay_out(&mut spec, Stock, row(1, (0., 0.)));
    lay_out(&mut spec, Waste, row(1, (1., 0.)));
    lay_out(&mut spec, Foundation, row(8, (3.5, 0.)));
    // The club stands a little apart.
    let columns = row(3, (0., 1.25)).chain(row(8, (3.5, 1.25)));
    lay_out(&mut spec, Tableau, columns);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, club, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::FortyThieves,
    rules: RuleText {
        summary: "Cards that join the three members of the club never go back.",
        layout: "Eleven columns have three cards each, with the first one hidden. The three columns on the left are the club. The other 71 cards are the stock.",
        objective: "Build the eight foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time. Any card can fill an empty column.",
            "A card in one of the three columns on the left can go to another of those three or to a foundation, but never to the eight others.",
            "A hidden card is turned up when it comes to the end of its column.",
        ],
        tip: "The club is a one-way street. Send only cards there that can wait for their foundation.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "alternating colours", "single cards", "no redeal"],
});
