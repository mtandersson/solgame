use super::there_and_back::{one_way, UP_AND_DOWN};
use crate::games::prelude::*;
use crate::games::shapes::builders::{in_suit, row, Shape};
use ZoneRole::{Foundation, Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("frames", "Frames", None);

pub fn frames() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 0.), (0., 1.25));
    let corners = [(2., 0.), (7., 0.), (2., 5.), (7., 5.)];
    for (home, suit) in shape
        .piles("foundation", Foundation, Layout::Pile, corners)
        .into_iter()
        .zip(Suit::ALL)
    {
        let home = &mut shape.0.zones[home.index()];
        *home = home.clone().fixed_suit(suit).in_order(&UP_AND_DOWN);
    }
    let sides = row(4, (3., 0.)).chain(row(4, (3., 5.)));
    let beside = |x| (1..4_u8).map(move |line| (x, 1.25 * f32::from(line)));
    let sides = sides.chain(beside(2.)).chain(beside(7.));
    let frame = shape.piles("frame", Tableau, Layout::Pile, sides);
    let lines = (0..3_u8).flat_map(|line| row(4, (3., 1.25 * f32::from(line + 1))));
    let picture = shape.piles("picture", Reserve, Layout::Pile, lines);
    for (at, &pile) in frame.iter().enumerate() {
        // The first eight stand over and under the columns, the others beside the rows.
        let in_line = |card: usize| match at {
            0..8 => card % 4 == at % 4,
            _ => card / 4 == (at - 8) % 3,
        };
        let others = (0..picture.len()).filter(|&card| !in_line(card));
        shape.0.zones[pile.index()].closed_to = Some(ClosedTo {
            piles: others.map(|card| picture[card]).collect(),
            until: ClosedUntil::Never,
        });
    }
    let (stock, waste) = (ZoneId(0), ZoneId(1));
    for &card in &picture {
        shape.refilled_by(card, vec![waste, stock]);
    }
    shape.deal(Reserve, vec![1; 12], 1);
    shape.deal(Tableau, vec![1; 14], 1);
    let either = in_suit(RankStep::Adjacent);
    shape.singles(&[Tableau, Reserve], Tableau, either, EmptyAccepts::Any);
    shape.play_home(&[Tableau]);
    one_way(&mut shape.0);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, frames, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "A picture of twelve cards in a frame of fourteen piles. Only the frame plays to the foundations.",
        layout: "Three rows of four open cards make the picture. Fourteen piles around it, with one open card each, make the frame. The foundations stand in the corners. The other 78 cards are the stock.",
        objective: "Build four foundations, one for each suit, up from Ace to King and then down again from King to Ace, 26 cards in all.",
        stock: "Turn up one card at a time. The cards on the waste cannot be played, they only fill the picture. There is no redeal.",
        moves: &[
            "Build the piles of the frame up or down in suit, one card at a time. A pile that goes up keeps going up, and one that goes down keeps going down.",
            "A card in the picture can go to the frame, but only to a pile at the end of its own row or column. It cannot go to a foundation.",
            "An empty pile in the frame takes any card from the frame, or one from the picture in its own row or column.",
            "A gap in the picture is filled at once with the top card of the waste, or the next card of the stock if the waste is empty.",
        ],
        tip: "The card on the waste goes to the next gap in the picture. Turn cards up until a useful one lies there before you make a gap.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "picture and frame", "up or down", "foundations up and down"],
    navigation: Navigation::Piles,
});
