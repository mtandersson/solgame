use super::builders::playable_fan;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("free-fan", "Free Fan", None);

pub fn free_fan() -> Arc<GameSpec> {
    let mut game = playable_fan(IDENTITY, true);
    let spec = Arc::make_mut(&mut game);
    for zone in &mut spec.zones {
        match zone.role {
            Tableau => zone.grid.1 += 1,
            Foundation => zone.grid.0 += 3,
            _ => {}
        }
    }
    spec.zones
        .extend(ZoneSpec::row("cell", Cell, Layout::Pile, 2, (1, 0)).map(|cell| cell.capacity(1)));
    let departures = [Tableau, Foundation, Cell].map(|from| {
        MoveRule::single(
            from,
            Cell,
            Link::ANY.step(RankStep::Never),
            EmptyAccepts::Any,
        )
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

pub(crate) const DEFINITION: Definition = Definition::from_identity(
    IDENTITY,
    free_fan,
    CatalogDetails {
        desktop: DesktopProfile::grid(Grid::StockLattice { fan_height: 155 }),
        family: Family::Fans,
        rules: RuleText {
            summary: "Build four suited foundations from the exposed fans.",
            layout:
                "Seventeen open fans of three cards, one final single card, and two empty cells.",
            tip: "Save a vacant fan for a King.",
            ..RuleText::FROM_SPEC
        },
        difficulty: Difficulty::Moderate,
        tags: &["fans", "foundation building"],
    },
);
