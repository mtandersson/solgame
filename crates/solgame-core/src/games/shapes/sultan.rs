use super::builders::{column, Shape, NEVER};
use crate::games::prelude::*;
use ZoneRole::{Cell, Foundation, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sultan", "Sultan", None);

pub fn sultan() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(2, (2., 3.25), (3., 3.25));
    // Clubs, diamonds and spades at the sides, and hearts in the middle.
    let homes = shape.homes(
        Rank::King,
        RankStep::AscendingWrap,
        13,
        [
            (1.5, 0.),
            (1.5, 1.),
            (2.5, 2.),
            (1.5, 2.),
            (3.5, 0.),
            (3.5, 1.),
            (2.5, 1.),
            (3.5, 2.),
        ],
    );
    let sultan = &mut shape.0.zones[homes[6].index()];
    sultan.capacity = Some(1);
    let ace = shape.homes(Rank::Ace, RankStep::Ascending, 12, [(2.5, 0.)]);
    shape.0.zones[ace[0].index()].fixed_suit = Some(Suit::Hearts);
    shape.start_homes(&homes, Rank::King);
    shape.start_homes(&ace, Rank::Ace);
    let divan = column(3, (0., 0.)).chain(column(3, (5., 0.)));
    for seat in shape.piles("divan", Cell, Layout::Pile, divan) {
        shape.0.zones[seat.index()].capacity = Some(1);
    }
    shape.deal(Cell, vec![1; 6], 1);
    shape.singles(&[Waste], Cell, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Waste, Cell]);
    debug_assert_eq!(shape.0.zones_of(Foundation).len(), 9);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sultan, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "In the end eight Queens stand around the Sultan.",
        layout: "Seven Kings and the Ace of Hearts start eight foundations around the Sultan, the King of Hearts in the middle. One open card lies on each of the six places of the divan. The other 89 cards are the stock.",
        objective: "Build on each King up in suit from Ace to Queen, and on the Ace of Hearts up to the Queen. The Sultan takes no cards.",
        stock: "Turn one card at a time to the waste. The waste can be turned over twice.",
        moves: &[
            "The cards on the divan and the top card of the waste can go to a foundation.",
            "An empty place on the divan takes the top card of the waste.",
        ],
        tip: "Do not fill the divan with high cards in the first pass. They block it until late.",
    },
    difficulty: Difficulty::Easy,
    tags: &["two decks", "reserve", "two redeals"],
    navigation: Navigation::Piles,
})
.also_called(&["Sultan of Turkey", "Emperor of Germany"]);
