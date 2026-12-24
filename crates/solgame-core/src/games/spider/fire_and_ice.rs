use crate::games::klondike::table::{Feed, Table};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("fire-and-ice", "Fire and Ice", None);

pub fn fire_and_ice() -> Arc<GameSpec> {
    let table = Table {
        opening: vec![DealStep::Heights {
            role: ZoneRole::Tableau,
            heights: vec![6, 5, 5, 5, 5, 5, 5, 5, 5, 6],
            face_up_tail: 6,
        }],
        onto: Link {
            colour: ColourRule::Any,
            ..Link::DOWN_ALTERNATING
        },
        run: Link {
            colour: ColourRule::Any,
            ..Link::DOWN_ALTERNATING
        },
        empty: EmptyAccepts::Any,
        ..Table::new(1, 10, Feed::Nothing)
    };
    let mut spec = table.spec(IDENTITY);
    spec.zones.retain(|zone| zone.role == ZoneRole::Tableau);
    spec.rules.retain(|rule| rule.to == ZoneRole::Tableau);
    for (zone, i) in spec.zones.iter_mut().zip(0..) {
        // A gap between the two sides.
        zone.grid = (i + i / 5, 0);
    }
    spec.win = WinRule::ColoursApart(ZoneRole::Tableau);
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, fire_and_ice, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 400 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Spider,
    rules: RuleText {
        summary: "Part fire from ice: the red cards to the left, the black ones to the right.",
        layout: "All cards lie open in ten columns, five on each side. The first and the last hold six cards and the others five.",
        objective: "Bring all red cards to the five columns on the left and all black cards to the five on the right. Their order does not matter.",
        stock: "All cards are dealt. There is no stock and no redeal.",
        moves: &[
            "Build the columns down, whatever the suits.",
            "Cards that follow each other downwards can move together.",
            "Any card or run can go to an empty column.",
        ],
        tip: "Runs of one colour are the ones to build. A run of mixed colours has to be taken apart again before the end.",
    },
    difficulty: Difficulty::Moderate,
    tags: &["red and black", "two sides", "all cards open"],
    navigation: Navigation::Piles,
});
