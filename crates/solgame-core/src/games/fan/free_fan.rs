use std::sync::Arc;

use super::builders::playable_fan;
use crate::engine::registry::{
    BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile, Difficulty, Family,
    Grid, Navigation, RuleText, FOUNDATIONS,
};
use crate::engine::{
    ColourRule, EmptyAccepts, GameSpec, Layout, Link, MaxRun, MoveRule, RankStep, SuitRule,
    ZoneRole, ZoneSpec,
};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("free-fan", "Free Fan", None);
pub const FREE_FAN: &str = IDENTITY.key;

pub fn free_fan() -> Arc<GameSpec> {
    use ZoneRole::{Cell, Foundation, Tableau};
    let mut game = playable_fan(IDENTITY, true);
    let spec = Arc::make_mut(&mut game);
    for zone in &mut spec.zones {
        match zone.role {
            Tableau => zone.grid.1 += 1,
            Foundation => zone.grid.0 += 3,
            _ => {}
        }
    }
    spec.zones.extend((0..2).map(|i| {
        ZoneSpec::new(format!("cell{}", i + 1), Cell, Layout::Pile, (i + 1, 0)).capacity(1)
    }));
    let departures = [Tableau, Foundation, Cell].map(|from| MoveRule {
        from,
        to: Cell,
        max_run: MaxRun::One,
        run: Link {
            rank: RankStep::Any,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        onto: Link {
            rank: RankStep::Never,
            colour: ColourRule::Any,
            suit: SuitRule::Any,
        },
        empty: EmptyAccepts::Any,
    });
    let arrivals = [Tableau, Foundation].map(|to| {
        let template = spec
            .rules
            .iter()
            .find(|r| r.from == Tableau && r.to == to)
            .expect("fan route");
        MoveRule {
            from: Cell,
            max_run: MaxRun::One,
            ..*template
        }
    });
    spec.rules.extend(departures.into_iter().chain(arrivals));
    spec.validate().expect("valid Free Fan");
    game
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, free_fan, CatalogDetails {
    desktop: DesktopProfile { board: BoardProfile::Grid(Grid::StockLattice { fan_height: 155 }), ..DesktopProfile::DEFAULT },
    family: Family::Other,
    rules: RuleText {
        summary: "Build four suited foundations from the exposed fans.",
        layout: "Seventeen open fans of three cards, one final single card, and two empty cells.",
        stock: "All cards start on the board; there is no stock or redeal.",
        tip: "Save a vacant fan for a King.",
        objective: FOUNDATIONS,
        moves: &[
            "Build down in suit. Move one card plus one per empty cell as a suited run; vacant fans do not add capacity.",
            "Only a King or a legal King-led run may fill a vacant fan.",
            "Build up in suit from Ace. A foundation top can return to a legal fan.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["fans", "foundation building"],
    navigation: Navigation::Piles,
});
