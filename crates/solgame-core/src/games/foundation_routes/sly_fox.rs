use super::builders::link;
use super::two_way::{filled_from, finished, onto_columns, piles_at, table, up_and_down, Supply};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("sly-fox", "Sly Fox", None);

pub fn sly_fox() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Waste};
    let mut spec = table(IDENTITY, 2, Supply::Waste(0), up_and_down());
    // The drawn card has to find its place before the next one.
    spec.zones[1].grid = (0, 1);
    spec.zones[1].capacity = Some(1);
    piles_at(&mut spec, (0..20).map(|i| (1 + i % 5, i / 5)), 1);
    for (at, home) in spec.zones_of(Foundation).into_iter().enumerate() {
        spec.zones[home.index()].grid = (7 + at as u8 / 4, at as u8 % 4);
    }
    spec.rules.push(onto_columns(
        Waste,
        link(RankStep::Any, SuitRule::Any),
        EmptyAccepts::Any,
    ));
    spec.refill = filled_from(Waste, Some(ZoneRole::Stock));
    spec.course = Some(Course::Twenties);
    finished(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, sly_fox, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 110 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Spread twenty cards over the piles as you like, before you may touch the piles again.",
        layout: "One Ace and one King of each suit start the foundations. Twenty piles hold one open card each. The other 76 cards are the stock.",
        objective: "Bring all cards to the foundations: half of them up in suit from the Ace, the others down in suit from the King.",
        stock: "Press the stock to draw one card. It has to be placed before you draw the next one. There is no redeal.",
        moves: &[
            "At first play from the piles to the foundations. Each gap is filled at once from the stock.",
            "Then draw cards. Each one goes to a foundation or on any pile you like. When you have put the first one on a pile, gaps are no longer filled, and the piles are locked until twenty drawn cards lie on them. Cards that go straight to a foundation do not count.",
            "After every twenty cards you can play from the piles again. Once the stock has run out, the piles stay open.",
            "Cards never move from pile to pile.",
        ],
        tip: "Put cards on a pile in the reverse of the order in which they will leave it, and keep a few piles for cards that will be wanted late.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "free placing", "no redeal"],
    navigation: Navigation::Piles,
});
