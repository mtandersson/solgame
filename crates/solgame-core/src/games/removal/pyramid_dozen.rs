use std::sync::Arc;

use super::builders::{add_pyramid, finish, pairing, Supply};
use crate::engine::registry::{
    Activation, BoardProfile, BuiltinIdentity, CatalogDetails, Definition, DesktopProfile,
    Difficulty, Family, FocusPolicy, Grid, Navigation, RuleText,
};
use crate::engine::{DealStep, GameSpec, Layout, PairMatch, ZoneRole, ZoneSpec};

const IDENTITY: BuiltinIdentity = BuiltinIdentity::new("pyramid-dozen", "Pyramid Dozen", None);

pub fn pyramid_dozen() -> Arc<GameSpec> {
    use ZoneRole::Tableau;
    let mut spec = pairing(
        IDENTITY,
        1,
        PairMatch::EitherSum(12, 25),
        Supply::Nothing,
        add_pyramid,
    );
    spec.zones.extend((0..6).map(|i| {
        ZoneSpec::new(
            format!("tableau{}", i + 1),
            Tableau,
            Layout::FanDown,
            (i % 3, i / 3),
        )
    }));
    spec.deal.push(DealStep::Heights {
        role: Tableau,
        heights: vec![4; 6],
        face_up_tail: 4,
    });
    if let Some(pair) = &mut spec.pair {
        pair.from.push(Tableau);
    }
    finish(spec)
}

pub(crate) const DEFINITION: Definition = Definition::from_identity(IDENTITY, pyramid_dozen, CatalogDetails {
    desktop: DesktopProfile {
        board: BoardProfile::Grid(Grid::PyramidWithSides),
        activation: Activation::Pair,
        focus: FocusPolicy::PairParticipants,
        ..DesktopProfile::DEFAULT
    },
    family: Family::Pyramid,
    rules: RuleText {
        summary: "Giza with pairs that add up to twelve.",
        layout: "Twenty-eight open cards form a pyramid. Six piles of four open cards stand beside it.",
        stock: "All cards are dealt; there is no stock.",
        tip: "Kings and Queens only match each other. Do not let one King cover the last Queen.",
        objective: "Remove all 52 cards.",
        moves: &[
            "Remove two uncovered cards whose ranks add up to 12. Jack is 11.",
            "Remove a King together with a Queen.",
            "The top cards of the side piles can be paired, also with each other.",
        ],
    },
    difficulty: Difficulty::Moderate,
    tags: &["sum 12", "no stock", "side piles"],
    navigation: Navigation::Piles,
});
