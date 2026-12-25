use super::builders::add_pyramid;
use crate::games::prelude::*;

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("giza", "Giza", None);
pub const GIZA: &str = IDENTITY.key;

pub fn giza() -> Arc<GameSpec> {
    let mut zones = vec![ZoneSpec::new("discard", Discard, Layout::Pile, (0, 0))];
    add_pyramid(&mut zones);
    zones.extend((0..8).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i % 4, i / 4),
        )
    }));
    let spec = GameSpec {
        zones,
        deal: vec![
            DealStep::one_each(Pyramid),
            DealStep::open(Tableau, vec![3; 8]),
        ],
        rules: vec![],
        pair: Some(PairRule {
            matching: PairMatch::Sum(13),
            reach: PairReach::Any,
            single: SingleRemoval::Rank(Rank::King),
            from: vec![Pyramid, Tableau],
            to: Discard,
        }),
        win: WinRule::AllCardsIn(Discard),
        ..GameSpec::named(IDENTITY)
    };
    spec.finish()
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, giza, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::PyramidWithSides),
        activation: Activation::Pair,
        focus: FocusPolicy::PairParticipants,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Find pairs totaling 13 in a pyramid and eight open side piles.",
        layout: "Twenty-eight cards form the overlapped pyramid, and eight piles of three sit at its side. All cards start face up.",
        tip: "Removing a covering card from the pyramid or a top card from a side pile can expose several new matches.",
        ..RuleText::FROM_SPEC
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 13", "open tableau", "pyramid", "no stock"],
});
