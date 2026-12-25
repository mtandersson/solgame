use crate::games::prelude::*;
use crate::games::shapes::builders::{in_suit, row, Shape};
use ZoneRole::{Discard, Foundation, Reserve, Stock, Tableau, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("double-fives", "Double Fives", None);

pub fn double_fives() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.piles("stock", Stock, Layout::Pile, [(0., 3.75)]);
    shape.piles("waste", Waste, Layout::Pile, row(5, (1., 3.75)));
    shape.piles("aside", Discard, Layout::Pile, [(7., 3.75)]);
    shape.piles("reserve", Reserve, Layout::Pile, row(2, (0., 0.)));
    let homes = shape.piles("foundation", Foundation, Layout::Pile, row(8, (2.5, 0.)));
    for (i, home) in homes.into_iter().enumerate() {
        let zone = &mut shape.0.zones[home.index()];
        zone.fixed_suit = Some(Suit::ALL[i / 2]);
        zone.capacity = Some(13);
    }
    shape.piles("column", Tableau, Layout::FanDown, row(10, (0.25, 1.)));
    shape.0.deal.push(DealStep::PackByPack);
    shape.deal(Tableau, vec![5; 10], 5);
    shape.deal(Reserve, vec![1; 2], 1);
    let from = [Tableau, Reserve, Waste];
    let down = in_suit(RankStep::DescendingWrap);
    shape.singles(&from, Tableau, down, EmptyAccepts::Any);
    let up = in_suit(RankStep::AscendingWrap);
    shape.singles(&from, Foundation, up, EmptyAccepts::SharedFoundationBase);
    shape.0.deal_row = Some(DealRowRule {
        to: Waste,
        require_no_empty: false,
        width: DealRowWidth::AllowFinalPartial,
        per_pile: 1,
        redeals: 1,
    });
    shape.0.course = Some(Course::SetsAside);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, double_fives, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Canfield,
    rules: RuleText {
        summary: "Play one deck on the table while the other comes five cards at a time.",
        layout: "The first deck lies open: ten columns of five cards and two single cards. The second deck is the stock. The two are not mixed.",
        objective: "Choose a card and put it on a foundation. Its rank starts all eight. Build them up in suit, two for each suit, until each holds thirteen cards. An Ace goes on a King.",
        stock: "You can deal once a foundation has been started. Five cards at a time go to the five wastes, open. Those you do not play are set aside before the next five. When the stock is empty, the cards that were set aside come back once, one at a time to the first waste.",
        moves: &[
            "Build the columns down in suit, one card at a time. A King goes on an Ace. Any card can fill an empty column.",
            "The two single cards and the cards on the wastes can go to a column or a foundation. Nothing is put on them.",
        ],
        tip: "All of the first deck is in sight. Start with a rank whose next cards lie free too, and clear a column before you deal.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "build in suit", "open", "one redeal"],
    navigation: Navigation::Piles,
});
