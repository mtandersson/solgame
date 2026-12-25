use crate::games::prelude::*;
use crate::games::shapes::builders::{column, row, Shape};
use ZoneRole::{Reserve, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("barrier", "Barrier", None);

pub fn barrier() -> Arc<GameSpec> {
    let mut shape = Shape::new(IDENTITY, 2);
    let barriers = shape.piles(
        "barrier",
        Reserve,
        Layout::Pile,
        (0..4u8).map(|i| (1.5 + 2. * f32::from(i), 0.)),
    );
    let gates = shape.piles("gate", Reserve, Layout::Pile, row(8, (1., 1.)));
    for (i, gate) in gates.into_iter().enumerate() {
        shape.refilled_by(gate, vec![barriers[i / 2]]);
    }
    let homes = [10.25, 11.25].into_iter().flat_map(|x| column(4, (x, 0.)));
    shape.homes(Rank::Ace, RankStep::Ascending, 13, homes);
    shape.piles("column", Tableau, Layout::FanDown, row(10, (0., 2.)));
    shape.0.deal.push(DealStep::OpenTails {
        role: Reserve,
        columns: [(19, 0); 4].into_iter().chain([(1, 1); 8]).collect(),
    });
    shape.deal(Tableau, vec![2; 10], 2);
    let from = [Tableau, Reserve];
    shape.singles(&from, Tableau, Link::DOWN_ALTERNATING, EmptyAccepts::Any);
    shape.runs_between_columns();
    shape.play_home(&from);
    shape.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, barrier, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Reserves,
    rules: RuleText {
        summary: "Four hidden packets hand out their cards through eight gates.",
        layout: "Four barriers hold nineteen hidden cards each. Under each of them lie two gates with one open card. Ten columns hold two open cards each. There is no stock.",
        objective: "Build the foundations up in suit from Ace to King.",
        stock: "There is no stock.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together. Any card or run can fill an empty column.",
            "The card in a gate can go to a column or a foundation. Nothing can be put in a gate.",
            "An empty gate takes the next card of the barrier above it.",
        ],
        tip: "Each barrier feeds only its own two gates. Play from the fullest barrier, and keep an empty column for a card that fits nowhere.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["two decks", "alternating colours", "reserves", "no stock"],
    navigation: Navigation::Piles,
});
