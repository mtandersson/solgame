use super::builders::{column, row, Shape};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("shady-lanes", "Shady Lanes", None);

pub fn shady_lanes() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 1.25), (0., 2.5));
    let homes = shape.homes(Rank::Ace, RankStep::Ascending, 13, row(8, (0., 0.)));
    let alike = Link {
        colour: ColourRule::Same,
        ..Link::ANY.step(RankStep::Ascending)
    };
    for home in homes {
        let home = &mut shape.0.zones[home.index()];
        home.fixed_suit = None;
        home.onto_override = Some(alike);
    }
    shape.piles("tableau", Tableau, Layout::FanDown, row(4, (1.5, 1.25)));
    for card in shape.piles("reserve", Reserve, Layout::Pile, column(4, (7., 1.25))) {
        shape.refilled_by(card, vec![ZoneId(1), ZoneId(0)]);
    }
    shape.deal(Reserve, vec![1; 4], 1);
    shape.deal(Tableau, vec![1; 4], 1);
    let down = Link {
        colour: ColourRule::Alternating,
        ..Link::ANY.step(RankStep::Descending)
    };
    shape.singles(&[Tableau, Waste], Tableau, down, EmptyAccepts::None);
    shape.singles(&[Reserve], Tableau, down, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste, Reserve]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, shady_lanes, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Four short lanes, and foundations that care only for red and black.",
        layout: "Four open cards start the columns and four more lie in the reserve. The foundations start empty, and the other 96 cards are the stock.",
        objective: "Build the eight foundations up from Ace to King in one colour each. The suits do not matter.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns down in alternating colours, one card at a time.",
            "A card of the reserve can go to a foundation, to a column or to an empty column. Nothing else goes to an empty column.",
            "An empty reserve takes the top card of the waste at once, or the next card of the stock if the waste is empty.",
        ],
        tip: "Only the reserve can fill an empty column. Empty one when a King or a Queen waits there.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "foundations by colour", "reserve", "no redeal"],
});
