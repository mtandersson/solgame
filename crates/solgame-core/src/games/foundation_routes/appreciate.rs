use super::builders::{link, one};
use super::one234::by_steps;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("appreciate", "Appreciate", None);

pub fn appreciate() -> Arc<GameSpec> {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = by_steps(IDENTITY);
    let homes = spec.zones_of(Foundation);
    let steps = [
        RankAdvance::One,
        RankAdvance::Two,
        RankAdvance::Three,
        RankAdvance::Four,
    ];
    let columns = spec.zones.iter_mut().filter(|zone| zone.role == Tableau);
    for (i, column) in columns.enumerate() {
        column.onto_override = Some(link(RankStep::Retreat(steps[i / 2]), SuitRule::Any));
        column.empty_override = Some(EmptyAccepts::LastRankOf(homes[i / 2]));
    }
    let never = link(RankStep::Never, SuitRule::Any);
    spec.rules.push(one(Tableau, Tableau, never));
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, appreciate, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "One234 where two columns build down for each foundation.",
        layout: "Eight columns have six open cards each. The last four cards of the deck start the foundations.",
        objective: "Build the four foundations to thirteen cards each.",
        moves: &[
            "From left to right, the foundations add 1, 2, 3 or 4 to the top rank. Subtract 13 if the sum passes King. Suits do not matter.",
            "The first two columns build down by 1, the next two by 2, then by 3, and the last two by 4. Add 13 if the result falls below Ace. Move one card at a time.",
            "An empty column takes only the rank that will be the last one on the foundation with the same step.",
        ],
        tip: "Build a column in the steps of its foundation, and it goes home from the last card up without a stop.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["arithmetic", "open cards", "columns in steps"],
    navigation: Navigation::Piles,
});
