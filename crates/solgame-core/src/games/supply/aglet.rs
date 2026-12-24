use super::builders::{aces_home, builds, game, homes, piles, ANY};
use super::waste_heaps::UP;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("aglet", "Aglet", None);

pub fn aglet() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut spec = game(IDENTITY, 1);
    spec.stock = None;
    spec.zones
        .extend(homes((2..6).map(|column| (column, 0)), false));
    let columns = (0..8).map(|column| (column, 1));
    spec.zones.extend(piles(Tableau, "tableau", columns, None));
    spec.zones
        .push(ZoneSpec::new("cell1", Cell, Layout::FanDown, (8, 1)).capacity(48));
    spec.deal = vec![
        aces_home(false),
        DealStep::Heights {
            role: Tableau,
            heights: vec![6; 8],
            face_up_tail: 6,
        },
    ];
    spec.rules = builds([Tableau], Cell, ANY, EmptyAccepts::Any);
    spec.rules.extend(builds(
        [Cell, Tableau],
        Foundation,
        UP,
        EmptyAccepts::Rank(Rank::Ace),
    ));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, aglet, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Eight open columns and one deep pile for everything in the way.",
        layout: "The four Aces start the foundations. Eight columns have six open cards each, and one pile beside them starts empty.",
        tip: "Put cards on the side pile from high to low, so that they go home in order when their turn comes.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["open cards", "one deep pile", "any suit"],
    navigation: Navigation::Piles,
});
