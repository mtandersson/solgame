use super::table::{open_staircase, play_from_reserves, Feed, Table};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row, Shape};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("willow", "Willow", None);

pub fn willow() -> Arc<GameSpec> {
    let mut spec = Table {
        opening: open_staircase(),
        empty: EmptyAccepts::Any,
        ..Table::new(1, 7, Feed::Nothing)
    }
    .spec(IDENTITY);
    let fans = row(4, (7.5, 1.25));
    let mut shape = Shape(spec);
    shape.piles("fan", Reserve, Layout::FanDown, fans);
    spec = shape.0;
    spec.deal.push(DealStep::BatchEach {
        role: Reserve,
        count: 6,
        face_up: true,
    });
    play_from_reserves(&mut spec);
    let equal = Link::ANY.step(RankStep::Equal);
    for from in [Tableau, Reserve] {
        spec.rules
            .push(MoveRule::single(from, Reserve, equal, EmptyAccepts::None));
    }
    lay_out(&mut spec, Foundation, row(4, (3.75, 0.)));
    lay_out(&mut spec, Tableau, row(7, (0., 1.25)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, willow, CatalogDetails {
    desktop: DesktopProfile::grid(Grid::Placed),
    family: Family::Klondike,
    rules: RuleText {
        summary: "Seven open columns, and four fans that build by rank.",
        layout: "Seven columns hold one to seven open cards. Beside them lie four open fans of six cards each.",
        moves: &[
            "Build the columns down in alternating colours. Such a run moves as one.",
            "Put any card or run in an empty column.",
            "Put a single card on a fan whose last card has the same rank. An empty fan is not used again.",
            "The last card of a fan can go to a column or a foundation.",
        ],
        tip: "A card of the same rank can wait on a fan. That uncovers a column, but it also buries the fan.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open tableau", "fans", "equal ranks", "no stock"],
});
