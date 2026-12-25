use crate::games::prelude::*;
use crate::games::shapes::builders::{row, Shape, NEVER};

const IDENTITY: BuiltinIdentity =
    BuiltinIdentity::new("boxing-the-compass", "Boxing the Compass", None);

pub fn boxing_the_compass() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(1, (5.5, 1.5), (6.5, 1.5));
    // One suit in each corner, with its foundations at the outer edge.
    let corners = [(0., 0.), (6.5, 0.), (0., 3.), (6.5, 3.)];
    let homes = (0..8).map(|i| {
        let (x, y) = corners[i % 4];
        let outer = if i % 2 == 0 { 0. } else { 4. };
        (x + outer + f32::from(u8::from(i > 3)), y)
    });
    let homes = shape.homes(Rank::Ace, RankStep::Ascending, 13, homes);
    shape.start_homes(&homes, Rank::Ace);
    let places = (0..4).flat_map(|i| {
        let (x, y) = corners[i];
        row(4, (if i % 2 == 0 { x + 2. } else { x }, y))
    });
    let places = shape.piles("reserve", Reserve, Layout::Pile, places);
    for (i, place) in places.iter().enumerate() {
        let place = &mut shape.0.zones[place.index()];
        place.capacity = Some(1);
        place.fixed_suit = Some(Suit::ALL[i / 4]);
    }
    shape.deal(Reserve, vec![1; 16], 1);
    shape.singles(&[Waste, Reserve], Reserve, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Waste, Reserve]);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, boxing_the_compass, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Reserves,
    rules: RuleText {
        summary: "Four Winds with two decks and still four places for each suit.",
        layout: "The eight Aces start the foundations. Four places beside those of each suit get one open card each, whatever its suit. The other 80 cards are the stock.",
        objective: "Build the eight foundations up in suit from Ace to King.",
        stock: "Turn one card at a time to the waste. The waste can be turned over once.",
        moves: &[
            "The top card of the waste and any card beside the foundations can go to a foundation of its suit.",
            "An empty place takes only a card of the suit of its corner, from the waste or from another place.",
        ],
        tip: "Four places have to serve 26 cards of a suit. Use them only for cards that go home soon.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "four corners", "one redeal", "waiting places"],
});
