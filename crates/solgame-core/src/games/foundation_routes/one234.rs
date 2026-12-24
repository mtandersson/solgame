use super::builders::{link, one};
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("one234", "One234", None);

pub fn one234() -> Arc<GameSpec> {
    by_steps(IDENTITY).finish()
}

/// Four foundations that go up by one to four ranks from whatever card they were
/// dealt, and eight open columns.
pub(super) fn by_steps(identity: BuiltinIdentity) -> GameSpec {
    use ZoneRole::{Foundation, Tableau};
    let mut spec = GameSpec::named(identity);
    let steps = [
        RankAdvance::One,
        RankAdvance::Two,
        RankAdvance::Three,
        RankAdvance::Four,
    ];
    spec.zones.extend((0..).zip(steps).map(|(i, step)| {
        ZoneSpec::new(
            format!("foundation{}", i + 1),
            Foundation,
            Layout::Pile,
            (2 + i, 0),
        )
        .capacity(13)
        .onto_override(link(RankStep::Advance(step), SuitRule::Any))
    }));
    spec.zones.extend(ZoneSpec::columns(8));
    spec.deal = vec![
        DealStep::Heights {
            role: Tableau,
            heights: vec![6; 8],
            face_up_tail: 6,
        },
        DealStep::OneEach {
            role: Foundation,
            face_up: true,
        },
    ];
    let never = link(RankStep::Never, SuitRule::Any);
    spec.rules = vec![one(Tableau, Foundation, never)];
    spec.rules[0].empty = EmptyAccepts::None;
    spec
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, one234, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::StockLattice { fan_height: 390 }),
        ..DesktopProfile::DEFAULT
    },
    family: Family::Calculation,
    rules: RuleText {
        summary: "Calculation with all cards open in eight columns.",
        layout: "Eight columns have six open cards each. The last four cards of the deck start the foundations.",
        objective: "Build the four foundations to thirteen cards each.",
        moves: &[
            "From left to right, the foundations add 1, 2, 3 or 4 to the top rank. Subtract 13 if the sum passes King. Suits do not matter.",
            "Only the last card of a column can move, and only to a foundation. Empty columns stay empty.",
        ],
        tip: "There is only one way to move: home. When two foundations want the same card, look at what each of them needs after it.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Hard,
    tags: &["arithmetic", "open cards", "eight columns"],
    navigation: Navigation::Piles,
});
