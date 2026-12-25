use super::builders::{in_suit, row, Shape};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("backbone", "Backbone", None);

pub fn backbone() -> Arc<GameSpec> {
    with_bones(IDENTITY, 11)
}

/// Two rows of this many cards that one more card locks.
pub(super) fn with_bones(identity: BuiltinIdentity, bones_each: u8) -> Arc<GameSpec> {
    let mut shape = Shape::new(identity, 2);
    shape.waste(0, (4., 4.), (5., 4.));
    let homes = row(4, (0., 0.)).chain(row(4, (6., 0.)));
    shape.homes(Rank::Ace, RankStep::Ascending, 13, homes);
    let bones = shape.piles("backbone", Reserve, Layout::FanDown, row(2, (4., 0.)));
    let last = shape.piles(
        "last bone",
        Reserve,
        Layout::Pile,
        [(4.5, f32::from(bones_each) / 4.)],
    )[0];
    for bone in bones {
        shape.0.zones[bone.index()].blocked_by = vec![last];
    }
    let columns = row(4, (0., 1.)).chain(row(4, (6., 1.)));
    shape.piles("column", Tableau, Layout::FanDown, columns);
    shape.deal(Reserve, vec![bones_each, bones_each, 1], bones_each);
    shape.deal(Tableau, vec![1; 8], 1);
    let down = in_suit(RankStep::Descending);
    shape.singles(&[Tableau, Waste, Reserve], Tableau, down, EmptyAccepts::Any);
    shape.play_home(&[Tableau, Waste, Reserve]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, backbone, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "One card locks a backbone of twenty-two.",
        layout: "Two rows of eleven open cards form the backbone, and one more card lies across the end of both. Eight columns start with one open card each. The other 73 cards are the stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. There is no redeal.",
        moves: &[
            "Build the columns down in suit, one card at a time. An empty column takes any card.",
            "Play the card across the backbone first. After that the last card of each row can go to a column or a foundation.",
            "Nothing is put on the backbone.",
        ],
        tip: "Free the backbone early, and work both rows down evenly.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
});
