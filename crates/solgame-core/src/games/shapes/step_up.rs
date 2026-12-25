use super::builders::{row, Shape, NEVER};
use crate::games::prelude::*;
use ZoneRole::{Cell, Foundation, Tableau, Waste};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("step-up", "Step-Up", None);

pub fn step_up() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    shape.waste(0, (0., 2.), (0., 3.25));
    for home in shape.homes(Rank::Ace, RankStep::AscendingWrap, 13, row(8, (2.5, 0.))) {
        shape.0.zones[home.index()].empty_override = Some(EmptyAccepts::InitialFoundationBase);
    }
    for step in shape.piles("step", Cell, Layout::Pile, row(13, (0., 1.))) {
        shape.0.zones[step.index()].capacity = Some(1);
    }
    shape.piles("column", Tableau, Layout::FanDown, row(9, (2., 2.)));
    shape
        .0
        .deal
        .push(DealStep::FirstCardToSuitPile { role: Foundation });
    shape.deal(Cell, vec![1; 13], 1);
    shape.deal(Tableau, vec![1; 9], 1);
    let down = Link {
        rank: RankStep::DescendingWrap,
        ..Link::DOWN_ALTERNATING
    };
    shape.singles(&[Tableau, Waste], Tableau, down, EmptyAccepts::Any);
    shape.singles(&[Tableau, Waste], Cell, NEVER, EmptyAccepts::Any);
    shape.play_home(&[Cell, Waste, Tableau]);
    shape.0.course = Some(Course::StepsUp);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, step_up, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Cards climb from the lower step over the middle step to the foundations.",
        layout: "The first card starts a foundation. Thirteen open cards lie on the middle step and nine on the lower step. The other 81 are the stock.",
        objective: "Build the foundations up in suit, all from the rank of the first one, with the Ace after the King.",
        stock: "Turn one card at a time to the waste. After three turns with an empty place on the middle step you have to fill it before the next one. There is no redeal.",
        moves: &[
            "Build the columns on the lower step down in alternating colours, one card at a time. A King goes on an Ace, and an empty column takes any card.",
            "An empty place on the middle step takes a card from the lower step or the waste. A card on it can only go to a foundation.",
            "The top card of the waste can go to every step. A card from the lower step can go to a foundation only while there is an empty place on the middle step.",
        ],
        tip: "Leave one place on the middle step empty as long as you can. It opens the way for the whole lower step.",
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "reserve", "no redeal"],
    navigation: Navigation::Piles,
});
