use super::table::{Table, ANY_SUIT};
use crate::games::prelude::*;
use crate::games::shapes::builders::{lay_out, row};
use ZoneRole::{Cell, Foundation, Tableau};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("limpopo", "Limpopo", None);

pub fn limpopo() -> Arc<GameSpec> {
    let any = Link {
        rank: RankStep::Any,
        ..ANY_SUIT
    };
    let mut spec = Table {
        max_run: MaxRun::Unlimited,
        ..Table::new(2, 8, 2)
    }
    .spec(IDENTITY);
    for zone in &mut spec.zones {
        if zone.role == Cell {
            zone.capacity = Some(4);
            zone.layout = Layout::FanDown;
        }
    }
    spec.rules
        .retain(|rule| (rule.from, rule.to) != (Cell, Cell));
    for rule in spec.rules.iter_mut().filter(|rule| rule.to == Cell) {
        rule.onto = any;
    }
    lay_out(&mut spec, Cell, row(2, (0., 0.5)));
    lay_out(&mut spec, Foundation, row(8, (2.5, 0.)));
    lay_out(&mut spec, Tableau, row(8, (2.5, 1.)));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, limpopo, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::Placed),
        ..DesktopProfile::DEFAULT
    },
    family: Family::FreeCell,
    rules: RuleText {
        summary: "Deep with two stacks of four in place of the cells.",
        layout: "Eight open columns hold thirteen cards each. Two side stacks are empty and hold up to four cards each.",
        moves: &[
            "Build the columns down in alternating colours. Cards in sequence move together, however many.",
            "Any card or run can fill an empty column.",
            "Each side stack takes any card, one at a time, up to four. Only its top card can leave, to a column or a foundation.",
        ],
        tip: "Only the top card of a stack can leave. Put a card there on top of the ones you need later.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["two decks", "side stacks", "eight columns", "all cards open"],
    navigation: Navigation::Piles,
});
