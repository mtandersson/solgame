use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape};
use ZoneRole::{Foundation, Tableau, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("cringle", "Cringle", None);

const UP: Link = Link {
    rank: RankStep::Ascending,
    ..Link::DOWN_ALTERNATING
};

pub fn cringle() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (9., 0.), (9., 1.));
    let halves = |y| [(0., y), (4.5, y)];
    let [left, right] = halves(0.);
    shape.homes(Rank::Ace, RankStep::Ascending, 13, row(4, left));
    shape.homes(Rank::King, RankStep::Descending, 13, row(4, right));
    let ways = [Link::DOWN_ALTERNATING, UP].into_iter().zip(halves(1.));
    for (number, (link, place)) in ways.enumerate() {
        let name = ["left", "right"][number];
        for column in shape.piles(name, Tableau, Layout::FanDown, row(4, place)) {
            let zone = &mut shape.0.zones[column.index()];
            zone.onto_override = Some(link);
            zone.run_override = Some(link);
        }
    }
    shape.deal(Tableau, vec![5; 8], 5);
    let from = [Tableau, Waste, Foundation];
    shape.singles(&from, Tableau, Link::DOWN_ALTERNATING, EmptyAccepts::Any);
    shape.runs_between_columns();
    shape.play_home(&[Tableau, Waste]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, cringle, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Klondike,
    rules: RuleText {
        summary: "Half of the columns are built down and the other half up.",
        layout: "Eight columns hold five open cards each, four on the left and four on the right. The other 64 cards are the stock.",
        objective: "Build the four foundations on the left up in suit from Ace to King, and the four on the right down in suit from King to Ace.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the four columns on the left down in alternating colours, and the four on the right up. Cards in sequence move together within their half. Only single cards change sides.",
            "Any card can fill an empty column. A run can fill an empty column in its own half.",
            "The top card of a foundation can go back to a column where it fits.",
        ],
        tip: "A run on the wrong side turns round when you move it card by card. That helps when a foundation needs its cards in the other order.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "open tableau", "both ways", "one pass"],
    navigation: Navigation::Piles,
});
